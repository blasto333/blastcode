//! Small, immutable records declared in the program. A field can hold another
//! record, an array, a map or a set.
use super::enums::{after_brackets, after_space};
use super::types::{is_open, map_names, type_arguments};
use super::{
    doc_directive, ident_start, rust_type, scalar_type, Hint, Parsed, Parser, Place, Translation,
};

const MAX_RECORDS: usize = 32;
const MAX_FIELDS: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub exported: bool,
    pub name: String,
    pub line: usize,
    pub fields: Vec<(String, String)>,
    /// Names of its type parameters, as in `Box<T>`.
    pub params: Vec<String>,
}

// Field names are ASCII. Check one extra, missing, changed or swapped
// letter without building an edit-distance table for long identifiers.
fn close_spelling(a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let common = short
        .bytes()
        .zip(long.bytes())
        .take_while(|(x, y)| x == y)
        .count();
    let a = &short.as_bytes()[common..];
    let b = &long.as_bytes()[common..];
    if a.len() != b.len() {
        return a == &b[1..];
    }
    a[1..] == b[1..] || (a.len() >= 2 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..])
}

// Rust expects other names for type parameters. Only a program with some
// needs to say that these are fine.
fn start_impl(parameters: &str) -> &'static str {
    if parameters.is_empty() {
        "impl"
    } else {
        "#[allow(non_camel_case_types)] impl"
    }
}

impl Record {
    /// Both parts of `impl<...> Trait for Record_Box<...>`.
    fn generics(&self, bound: &str) -> (String, String) {
        if self.params.is_empty() {
            return Default::default();
        }
        let list = |bound: &str| {
            let names: Vec<_> = self
                .params
                .iter()
                .map(|name| format!("Param_{name}{bound}"))
                .collect();
            format!("<{}>", names.join(", "))
        };
        (list(bound), list(""))
    }

    /// The name with its type parameters, for docs.
    pub fn title(&self) -> String {
        if self.params.is_empty() {
            return self.name.clone();
        }
        format!("{}<{}>", self.name, self.params.join(", "))
    }

    fn unknown_field(&self, field: &str, seen: &[&str]) -> String {
        let mut matches = self
            .fields
            .iter()
            .filter(|(key, _)| !seen.contains(&key.as_str()) && close_spelling(field, key));
        let problem = format!("unknown field `{field}` in `{}`.", self.name);
        if let (Some((key, _)), None) = (matches.next(), matches.next()) {
            return format!("{problem} Did you mean `{key}`?");
        }
        let names = self
            .fields
            .iter()
            .map(|(key, _)| format!("`{key}`"))
            .collect::<Vec<_>>();
        format!(
            "{problem} Choose from {}. Use each field once.",
            names.join(", ")
        )
    }

    fn missing_fields(&self, seen: &[&str]) -> Option<String> {
        let missing: Vec<_> = self
            .fields
            .iter()
            .filter(|(key, _)| !seen.contains(&key.as_str()))
            .collect();
        let problem = match missing.as_slice() {
            [] => return None,
            [(field, _)] => format!("missing field `{field}`"),
            _ => "missing fields".to_owned(),
        };
        let mut example = String::new();
        for (field, ty) in missing {
            let value = match ty.as_str() {
                "string" => "\"\"",
                "boolean" => "false",
                "float" => "0.0",
                "bytes" => "Bytes.fromString(\"\")",
                _ if ty.ends_with("[]") => "[]",
                _ if ty.starts_with("Map<") => "new Map()",
                _ if ty.starts_with("Set<") => "new Set()",
                _ if !scalar_type(ty) => "value",
                _ => "0",
            };
            example.push_str(&format!(", {field}: {value}"));
        }
        Some(format!(
            "{problem} in `{}`. For example, add `{example}` before `}}`.",
            self.name
        ))
    }

    // Each field needs one value of its declared type. Only checked field
    // names from the source program enter Rust code. JSON stays runtime data.
    pub(super) fn emit_decoder(&self, output: &mut Translation) {
        let mut emit = |code: &str| output.emit(self.line, code);
        let (parameters, arguments) = self.generics(": BlastoValue + BlastoDecode");
        emit(&format!(
            "{}{parameters} BlastoDecode for Record_{}{arguments} {{",
            start_impl(&parameters),
            self.name
        ));
        emit("    fn decode(r: &mut BlastoReader<'_>) -> BlastoDecoded<Self> {");
        for (field, _) in &self.fields {
            emit(&format!("        let mut field_{field} = None;"));
        }
        emit("        r.object(|key, r| {");
        emit("            match key {");
        for (field, _) in &self.fields {
            emit(&format!(
                r#"                {field:?} if field_{field}.is_some() => return Err("duplicate field '{field}'"),"#
            ));
            emit(&format!(
                "                {field:?} => field_{field} = Some(r.field({field:?})?),"
            ));
        }
        emit(r#"                _ => return Err("unknown field"),"#);
        emit("            }");
        emit("            Ok(())");
        emit("        })?;");
        emit("        Ok(Self {");
        for (field, _) in &self.fields {
            emit(&format!(
                r#"            field_{field}: field_{field}.ok_or("missing field '{field}'")?,"#
            ));
        }
        emit("        })");
        emit("    }");
        emit("}");
    }

    // Field names are checked ASCII identifiers, so object keys can be
    // prepared at compile time. Values use the same encoder as scalar calls.
    pub(super) fn emit_json(&self, output: &mut Translation) {
        let line = self.line;
        let (parameters, arguments) = self.generics(": BlastoValue");
        output.emit(
            line,
            &format!(
                "{}{parameters} BlastoJson for Record_{}{arguments} {{",
                start_impl(&parameters),
                self.name
            ),
        );
        output.emit(line, "    fn append_json(&self, out: &mut String) {");
        for (index, (field, _)) in self.fields.iter().enumerate() {
            let separator = if index == 0 { "{" } else { "," };
            let key = format!("{separator}\"{field}\":");
            output.emit(line, &format!("        blasto_template_add(out, {key:?});"));
            output.emit(
                line,
                &format!("        self.field_{field}.append_json(out);"),
            );
        }
        output.emit(line, r#"        blasto_template_add(out, "}");"#);
        output.emit(line, "    }");
        output.emit(line, "}");
    }
}

/// Keys of an object, after its opening brace. An unfinished one has fewer.
fn object_keys(text: &str) -> Vec<&str> {
    let mut keys = Vec::new();
    let mut rest = after_space(text);
    while rest.starts_with(ident_start) {
        let after = rest.trim_start_matches(super::ident_char);
        keys.push(&rest[..rest.len() - after.len()]);
        // Skip the value up to the comma that belongs to this object.
        rest = after;
        loop {
            match rest.chars().next() {
                None | Some('}') => return keys,
                Some(',') => {
                    rest = after_space(&rest[1..]);
                    break;
                }
                Some('(' | '[' | '{' | '"' | '\'' | '`') => match after_brackets(rest) {
                    Some(after) => rest = after,
                    None => return keys,
                },
                Some(_) if rest.starts_with("//") => rest = after_space(rest),
                Some(c) => rest = &rest[c.len_utf8()..],
            }
        }
    }
    keys
}

impl<'a> Parser<'a> {
    pub(super) fn starts_exported_interface(&self) -> bool {
        if !self.at_word("export") {
            return false;
        }
        let mut probe = self.look_ahead();
        probe.take("export") && probe.at_word("interface")
    }

    pub(super) fn record(&mut self, output: &mut Translation, doc_tests: bool) -> Parsed<()> {
        if output.records.len() >= MAX_RECORDS {
            return self.error("a program supports at most 32 interfaces");
        }
        let line = self.line();
        if doc_tests
            && self
                .doc_lines(self.offset(), line)
                .into_iter()
                .any(|comment| doc_directive(comment).is_some())
        {
            return self.error("put `/// test` directly above a helper function");
        }
        let exported = self.take("export");
        let first_line = output.lines.len();
        self.expect("interface")?;
        let name = self.name()?;
        if !name.as_bytes()[0].is_ascii_uppercase() {
            return self
                .error("start the interface name with an uppercase letter, as in `Product`");
        }
        if output.records.iter().any(|record| record.name == name) {
            return self.error(format!("duplicate interface `{name}`"));
        }
        if output.enums.iter().any(|choice| choice.name == name) {
            return self.error(format!("duplicate type name `{name}`"));
        }
        let generic = self.rest;
        self.type_parameters()?;
        if !self.type_params.is_empty() && matches!(name, "Map" | "Set") {
            self.rest = generic;
            return self.error(format!("`{name}` is a built-in type. Choose another name"));
        }
        if self.owned {
            self.check_finite_type(name)?;
        }
        // An enum used by a public interface has to be public too.
        self.export_types = exported.then(Vec::new);
        self.expect("{")?;
        if self.rest.starts_with('}') {
            return self.error("an interface needs at least one field");
        }
        output.emit(line, "#[allow(non_camel_case_types)]");
        // A float has no total equality in Rust. Other fields keep it.
        let total = self.record_types.iter().any(|record| {
            record.name == name
                && (record.fields.iter()).all(|(_, ty)| ty != "float" && scalar_type(ty))
        });
        let equality = if total { "PartialEq, Eq" } else { "PartialEq" };
        output.emit(line, &format!("#[derive(Clone, Debug, {equality})]"));
        let parameters = self.rust_parameters(true);
        let arguments = self.rust_parameters(false);
        // A list inside the record needs to know what it can hold.
        let declared = if self.uses.nested {
            &parameters
        } else {
            &arguments
        };
        output.emit(line, &format!("struct Record_{name}{declared} {{"));
        let mut length_type = None;
        let mut size_type = None;
        let mut fields: Vec<(String, String)> = Vec::new();
        loop {
            if fields.len() == MAX_FIELDS {
                return self.error("an interface supports at most 16 fields");
            }
            let field_line = self.line();
            let field = self.ident()?;
            if fields.iter().any(|(key, _)| key == field) {
                return self.error(format!("duplicate field `{field}` in `{name}`"));
            }
            self.expect(":")?;
            self.in_interface = true;
            let ty = self.ty(Place::Field)?;
            self.in_interface = false;
            if field == "length" {
                length_type = Some(ty.clone());
            }
            if field == "size" && self.uses.collections {
                size_type = Some(ty.clone());
            }
            output.emit(
                field_line,
                &format!("    field_{field}: {},", rust_type(&ty, true)),
            );
            fields.push((field.to_owned(), super::public_type(&ty).into_owned()));
            if self.take("}") {
                break;
            }
            if !self.take(",") {
                self.expect(";")?;
            }
            if self.take("}") {
                break;
            }
        }
        output.emit(line, "}");
        // The expression parser emits the same property access for a string,
        // an array or an object. An object field keeps its own declared type.
        for (property, ty) in [("length", length_type), ("size", size_type)] {
            let Some(ty) = ty else { continue };
            output.emit(
                line,
                &format!(
                    "{}{parameters} Record_{name}{arguments} {{",
                    start_impl(&parameters)
                ),
            );
            output.emit(
                line,
                &format!(
                    "    fn blasto_{property}(&self) -> {} {{ self.field_{property}.clone() }}",
                    rust_type(&ty, true)
                ),
            );
            output.emit(line, "}");
        }
        output.emit(
            line,
            &format!(
                "{}{parameters} BlastoItem for Record_{name}{arguments} {{",
                start_impl(&parameters)
            ),
        );
        let mut size = "0usize".to_string();
        for (field, ty) in &fields {
            if ty == "string" {
                size.push_str(&format!(".saturating_add(self.field_{field}.len())"));
            } else if !scalar_type(ty) {
                size.push_str(&format!(
                    ".saturating_add(self.field_{field}.blasto_bytes())"
                ));
            }
        }
        output.emit(
            line,
            &format!("    fn blasto_bytes(&self) -> usize {{ {size} }}"),
        );
        output.emit(line, "}");
        if let Some(unused) = self.type_params.iter().find(|param| {
            !fields.iter().any(|(_, ty)| {
                ty.split(|c| !super::ident_char(c))
                    .any(|word| word == **param)
            })
        }) {
            let message = format!("use type parameter `{unused}` in a field of `{name}`");
            self.rest = generic;
            return self.error(message);
        }
        if let Some(dependencies) = self.export_types.take() {
            output.export(name, first_line, dependencies);
        }
        let params = self.type_params.iter().map(|p| (*p).to_owned()).collect();
        self.type_params.clear();
        output.records.push(Record {
            exported,
            name: name.to_owned(),
            line,
            fields,
            params,
        });
        Ok(())
    }

    // These probes each consume at most punctuation and one identifier.
    // Parentheses distinguish local fields like text.name from text.trim(...).
    pub(super) fn is_dotted_call(&self) -> bool {
        let mut next = self.look_ahead();
        next.take(".")
            && next.ident().is_ok()
            && (next.rest.starts_with('(') || next.at_type_arguments())
    }

    pub(super) fn is_field_assignment(&self) -> bool {
        if !self.rest.starts_with('.') {
            return false;
        }
        let mut next = self.look_ahead();
        next.take(".")
            && next.ident().is_ok()
            && next.rest.starts_with('=')
            && !next.rest.starts_with("==")
    }

    // Parse and check the entire expression before choosing how to pass it.
    // A bare variable already lives through the call. For anything else the
    // generated expression owns a temporary until the end of the statement.
    pub(super) fn record_argument(arg: String, source: &str) -> String {
        if source.starts_with(ident_start)
            && source.chars().all(super::ident_char)
            && !super::reserved(source)
        {
            format!("&v_{source}")
        } else {
            format!("&({arg})")
        }
    }

    // The declared types of the fields, so a value inside this object knows its
    // own interface. The checks below still report any mistake.
    fn literal_fields(&self, expected: Option<&str>) -> Vec<(&'a str, String)> {
        let records = self.visible_records.as_slice();
        let record = if let Some(ty) = expected {
            let name = ty.split('<').next().unwrap_or(ty);
            records.iter().copied().find(|r| r.name == name)
        } else if let [only] = records {
            Some(*only)
        } else {
            let keys = object_keys(self.rest);
            let mut matches = records.iter().copied().filter(|r| {
                r.fields.len() == keys.len()
                    && r.fields.iter().all(|(key, _)| keys.contains(&key.as_str()))
            });
            matches.next().filter(|_| matches.next().is_none())
        };
        let Some(record) = record else {
            return Vec::new();
        };
        // `Box<string>` says what `T` is. Without that, leave the field open.
        let arguments = expected.map(type_arguments).unwrap_or_default();
        let known = |ty: &str| {
            let fill = |word: &str| {
                let index = record.params.iter().position(|name| name == word)?;
                Some(arguments.get(index).copied().unwrap_or("$"))
            };
            let ty = map_names(ty, |word| fill(word).unwrap_or(word).to_owned());
            (!is_open(&ty)).then_some(ty)
        };
        let fields = record.fields.iter();
        fields
            .filter_map(|(name, ty)| Some((name.as_str(), known(ty)?)))
            .collect()
    }

    // The first pass discovers all interfaces, including later declarations.
    // The second resolves context-free literals by their exact set of keys.
    pub(super) fn object_literal(
        &mut self,
        depth: usize,
        expected: Option<&str>,
    ) -> Parsed<String> {
        if self.numeric_only {
            return self.error("object literals are not allowed in a replacement");
        }
        self.needs_text = true;
        let mut seen: Vec<&str> = Vec::new();
        let mut values = Vec::new();
        let mut starts = Vec::new();
        let start = self.rest;
        let fields = self.literal_fields(expected);
        while !self.rest.starts_with('}') {
            if seen.len() == MAX_FIELDS {
                return self.error("an interface supports at most 16 fields");
            }
            let field_start = self.rest;
            let field = self.ident()?;
            if seen.contains(&field) {
                self.rest = field_start;
                return self.error(format!(
                    "duplicate field `{field}`. Remove the repeated field and its value."
                ));
            }
            starts.push(field_start);
            seen.push(field);
            let value = if self.take(":") {
                let ty = fields.iter().find(|(key, _)| *key == field);
                self.item(depth + 1, ty.map(|(_, ty)| ty.as_str()))?
            } else if !super::reserved(field) {
                if self.list_names.contains(field) {
                    self.nest();
                }
                self.stored(self.variable(field))
            } else {
                return self.error("give this field an explicit value after `:`");
            };
            values.push(format!("field_{field}: {value}"));
            if !self.take(",") {
                break;
            }
        }
        if !self.owned {
            self.expect("}")?;
            return Ok(String::new());
        }
        // `Box<string>` uses the fields of `Box`.
        let expected = expected.map(|ty| ty.split('<').next().unwrap_or(ty));
        let records = self.visible_records.as_slice();
        let record = if let Some(name) = expected {
            let Some(record) = records.iter().copied().find(|r| r.name == name) else {
                self.rest = start;
                if self.record_types.iter().any(|r| r.name == name) {
                    return self.error_with_hint(
                        format!("interface `{name}` is not in scope in this file"),
                        Hint::MissingImport,
                    );
                }
                return self.error(format!("expected `{name}`, found an object"));
            };
            record
        } else if let [only] = records {
            *only
        } else {
            let mut matches = records.iter().copied().filter(|r| {
                r.fields.len() == seen.len()
                    && r.fields.iter().all(|(key, _)| seen.contains(&key.as_str()))
            });
            let Some(record) = matches.next().filter(|_| matches.next().is_none()) else {
                self.rest = start;
                return self.error(
                    "give this object an interface, as in `const item: Item = { price: 4 };`",
                );
            };
            record
        };
        self.use_type(&record.name, self.source.len() - start.len());
        for (field, start) in seen.iter().zip(starts) {
            if !record.fields.iter().any(|(key, _)| key == field) {
                self.rest = start;
                return self.error_with_hint(record.unknown_field(field, &seen), Hint::Field);
            }
        }
        if let Some(message) = record.missing_fields(&seen) {
            return self.error(message);
        }
        self.expect("}")?;
        Ok(format!(
            "(Record_{} {{ {} }})",
            record.name,
            values.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_doc_tests, translate_docs, validate_replacement};

    #[test]
    fn record_json_uses_declaration_order_and_shared_scalar_encoders() {
        let code = translate(
            r#"function main(): void{ const tea: Item = { price: 4, Label: "Tea" }; console.log(JSON.stringify([tea])); }
interface Item { Label: string; price: u32; }"#,
        )
        .unwrap();
        let start = code.rust.find("impl BlastoJson for Record_Item").unwrap();
        let line = code.rust[..start].lines().count();
        assert_eq!(code.lines[line], 2);
        let implementation = &code.rust[start..];
        let label = implementation
            .find("self.field_Label.append_json(out)")
            .unwrap();
        let price = implementation
            .find("self.field_price.append_json(out)")
            .unwrap();
        assert!(label < price);
        assert!(implementation.contains(r#"{\"Label\":"#));
        assert!(implementation.contains(r#",\"price\":"#));
        assert_eq!(code.lines.len(), code.rust.lines().count());
        for body in ["", "console.log(Math.abs(1));"] {
            let plain = translate(&format!(
                "interface Item {{ price: u32; }} function main(): void{{{body}}}"
            ))
            .unwrap();
            assert!(!plain.rust.contains("impl BlastoJson for Record_Item"));
        }
    }

    #[test]
    fn record_values_keep_field_order_and_actual_calls() {
        let source = r#"function label(): string {
    const text: Item = { end: Units(3), name: "Tea", start: 1 };
    for (let i = text.start; i < text.end; i++) {}
    return text.name.trim();
}
function Units(record: u32): u32 { return record; }
interface Item { name: string; start: u32; end: u32; }
function main(): void { console.log(label()); }"#;
        let code = translate_docs(source).unwrap();
        assert!(code.owned_text && code.has_loops);
        assert_eq!(code.declarations[0].calls, ["Units"]);
        assert_eq!(code.records[0].name, "Item");
        assert_eq!(code.records[0].line, 7);
        assert_eq!(
            code.records[0].fields[0],
            ("name".to_owned(), "string".to_owned())
        );
        assert!(code.rust.contains("field_end: f_Units(3), field_name:"));
        assert!(code.rust.contains("field_name: String,"));
        assert_eq!(code.rust.lines().count(), code.lines.len());
    }

    #[test]
    fn calls_borrow_named_records_without_cloning_their_strings() {
        let code = translate(
            r#"function main(): void {
    const tea: Product = { name: "Tea", price: 4 };
    console.log(cost(tea, 2));
    console.log(cost({ name: "Milk", price: 3 }, 2));
}
function cost(item: Product, count: u32): u32 { return item.price * count; }
interface Product { name: string; price: u32; }"#,
        )
        .unwrap();
        assert!(code
            .rust
            .contains("fn f_cost(v_item: &Record_Product, v_count: u32) -> u32"));
        assert!(code.rust.contains("f_cost(&v_tea, 2)"));
        assert!(!code.rust.contains("Clone::clone(&v_tea)"));
        assert_eq!(code.rust.lines().count(), code.lines.len());
    }

    #[test]
    fn named_fields_are_checked_even_before_a_declaration() {
        for (value, message) in [
            ("{ price: 1 }", "missing field `name`"),
            ("{ cents: 1 }", "unknown field `cents`"),
            ("{ price: 1, price: 2 }", "duplicate field `price`"),
            ("{}", "missing fields"),
            ("Item()", "give each field"),
            ("Item(1)", "give each field"),
        ] {
            let source = format!(
                "function main(): void {{ const item = {value}; }}\ninterface Item {{ price: u8; name: string; }}"
            );
            let error = translate(&source).unwrap_err();
            assert_eq!(error.line, 1);
            assert!(error.message.contains(message), "{error:?}");
        }
        let duplicate = "function Item(): u8 { return 1; } interface Item { price: u8; } function main(): void{}";
        assert!(translate(duplicate).is_err());
    }

    #[test]
    fn declarations_are_separate_from_test_directives_and_replacements() {
        let source =
            "/// test(price() === 1);\ninterface Item { price: u8; } function main(): void{}";
        assert!(translate(source).unwrap().owned_text);
        assert!(translate_doc_tests(source, false).is_err());
        for edit in ["item.price", "{ price: 1 }", "u32(item.price)"] {
            assert!(validate_replacement(edit).is_err());
        }
    }
}
