//! Enums and match. A match has to handle every variant, and the parser checks
//! that before Rust sees the program.
use super::statements::Block;
use super::types::{count, public_type, rust_type, Place};
use super::{doc_directive, ident_start, Parsed, Parser, Translation, MAX_BLOCK_DEPTH};

const MAX_ENUMS: usize = 32;
const MAX_VARIANTS: usize = 32;
const MAX_PAYLOAD: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub name: String,
    /// Names and types of the values it holds. Empty for a plain variant.
    pub fields: Vec<(String, String)>,
}

impl Variant {
    pub fn label(&self) -> String {
        if self.fields.is_empty() {
            return self.name.clone();
        }
        let fields = self.fields.iter().map(|(name, ty)| format!("{name}: {ty}"));
        format!("{}({})", self.name, fields.collect::<Vec<_>>().join(", "))
    }

    fn names(&self) -> String {
        let names: Vec<_> = self.fields.iter().map(|(name, _)| name.as_str()).collect();
        names.join(", ")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Enum {
    pub exported: bool,
    pub name: String,
    pub line: usize,
    pub variants: Vec<Variant>,
}

impl Enum {
    /// The declaration on one line, for docs and lookups.
    pub fn source(&self) -> String {
        let prefix = if self.exported { "export " } else { "" };
        let variants: Vec<_> = self.variants.iter().map(Variant::label).collect();
        format!("{prefix}enum {} {{ {} }}", self.name, variants.join(", "))
    }

    fn choices(&self) -> String {
        let names: Vec<_> = self
            .variants
            .iter()
            .map(|v| format!("`{}.{}`", self.name, v.name))
            .collect();
        names.join(", ")
    }

    // A plain variant is JSON text. One with values is an object with a single
    // field, as in {"Circle":{"radius":2.5}}.
    pub(super) fn emit_json(&self, output: &mut Translation) {
        let mut emit = |code: &str| output.emit(self.line, code);
        emit(&format!("impl BlastoJson for Record_{} {{", self.name));
        emit("    fn append_json(&self, out: &mut String) {");
        emit("        match self {");
        for variant in &self.variants {
            let name = &variant.name;
            if variant.fields.is_empty() {
                let text = format!("\"{name}\"");
                emit(&format!(
                    "            Self::{name} => blasto_template_add(out, {text:?}),"
                ));
                continue;
            }
            let binds: Vec<_> = (0..variant.fields.len()).map(|i| format!("a{i}")).collect();
            emit(&format!(
                "            Self::{name}({}) => {{",
                binds.join(", ")
            ));
            for (index, (field, _)) in variant.fields.iter().enumerate() {
                let start = if index == 0 {
                    format!("{{\"{name}\":{{")
                } else {
                    ",".to_owned()
                };
                let key = format!("{start}\"{field}\":");
                emit(&format!(
                    "                blasto_template_add(out, {key:?});"
                ));
                emit(&format!("                a{index}.append_json(out);"));
            }
            emit(r#"                blasto_template_add(out, "}}");"#);
            emit("            }");
        }
        emit("        }");
        emit("    }");
        emit("}");
    }

    pub(super) fn emit_decoder(&self, output: &mut Translation) {
        let mut emit = |code: &str| output.emit(self.line, code);
        emit(&format!("impl BlastoDecode for Record_{} {{", self.name));
        emit("    fn decode(r: &mut BlastoReader<'_>) -> BlastoDecoded<Self> {");
        emit("        r.space();");
        emit("        if r.rest.starts_with('\"') {");
        emit("            return match r.string().as_deref() {");
        for variant in self.variants.iter().filter(|v| v.fields.is_empty()) {
            let name = &variant.name;
            emit(&format!(
                "                Some({name:?}) => Ok(Self::{name}),"
            ));
        }
        emit(r#"                _ => Err("unknown variant"),"#);
        emit("            };");
        emit("        }");
        emit("        let mut value = None;");
        emit("        r.object(|key, r| {");
        emit(r#"            if value.is_some() { return Err("expected one variant"); }"#);
        emit("            value = Some(match key {");
        for variant in self.variants.iter().filter(|v| !v.fields.is_empty()) {
            let name = &variant.name;
            emit(&format!("                {name:?} => {{"));
            for (field, _) in &variant.fields {
                emit(&format!(
                    "                    let mut field_{field} = None;"
                ));
            }
            emit("                    r.object(|key, r| {");
            emit("                        match key {");
            for (field, _) in &variant.fields {
                emit(&format!(
                    r#"                            {field:?} if field_{field}.is_some() => return Err("duplicate field '{field}'"),"#
                ));
                emit(&format!(
                    "                            {field:?} => field_{field} = Some(r.field({field:?})?),"
                ));
            }
            emit(r#"                            _ => return Err("unknown field"),"#);
            emit("                        }");
            emit("                        Ok(())");
            emit("                    })?;");
            emit(&format!("                    Self::{name}("));
            for (field, _) in &variant.fields {
                emit(&format!(
                    r#"                        field_{field}.ok_or("missing field '{field}'")?,"#
                ));
            }
            emit("                    )");
            emit("                }");
        }
        emit(r#"                _ => return Err("unknown variant"),"#);
        emit("            });");
        emit("            Ok(())");
        emit("        })?;");
        emit(r#"        value.ok_or("expected a variant")"#);
        emit("    }");
        emit("}");
    }
}

/// What the arms of one match have handled so far.
#[derive(Default)]
struct Coverage<'a> {
    /// The enum named by the first pattern.
    name: Option<&'a str>,
    seen: Vec<String>,
    literal: bool,
    other: bool,
}

struct Arm<'a> {
    line: usize,
    rust: String,
    names: Vec<&'a str>,
}

impl<'a> Parser<'a> {
    /// `enum` is an ordinary name anywhere except at the top level.
    pub(super) fn starts_enum(&self) -> bool {
        let mut probe = self.look_ahead();
        probe.take("export");
        probe.at_word("enum")
    }

    pub(super) fn enumeration(&mut self, output: &mut Translation, doc_tests: bool) -> Parsed<()> {
        if output.enums.len() >= MAX_ENUMS {
            return self.error("a program supports at most 32 enums");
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
        self.uses.matching = true;
        self.needs_text = true;
        self.expect("enum")?;
        let start = self.rest;
        let name = self.name()?;
        if !name.as_bytes()[0].is_ascii_uppercase() {
            return self.error("start the enum name with an uppercase letter, as in `Shape`");
        }
        if output.records.iter().any(|r| r.name == name)
            || output.enums.iter().any(|e| e.name == name)
        {
            self.rest = start;
            return self.error(format!("duplicate type name `{name}`"));
        }
        if self.rest.starts_with('<') {
            return self.error("an enum cannot take type parameters. Write the types it holds");
        }
        if self.owned {
            self.check_finite_type(name)?;
        }
        self.expect("{")?;
        if self.rest.starts_with('}') {
            return self.error("an enum needs at least one variant");
        }
        // Types used by a public enum have to be public too.
        self.export_types = exported.then(Vec::new);
        self.type_params.clear();
        output.emit(line, "#[allow(non_camel_case_types)]");
        output.emit(line, "#[derive(Clone, Debug, PartialEq)]");
        output.emit(line, &format!("enum Record_{name} {{"));
        let mut variants: Vec<Variant> = Vec::new();
        loop {
            if variants.len() == MAX_VARIANTS {
                return self.error("an enum supports at most 32 variants");
            }
            let line = self.line();
            let start = self.rest;
            let variant = self.name()?;
            // Rust reserves this one word that starts with a capital letter.
            if !variant.as_bytes()[0].is_ascii_uppercase() || variant == "Self" {
                self.rest = start;
                return self
                    .error("start each variant with an uppercase letter, as in `Circle`, and do not use `Self`");
            }
            if variants.iter().any(|v| v.name == variant) {
                self.rest = start;
                return self.error(format!("duplicate variant `{variant}` in `{name}`"));
            }
            let fields = self.payload(variant)?;
            let types: Vec<_> = fields.iter().map(|(_, ty)| rust_type(ty, true)).collect();
            let types = if types.is_empty() {
                String::new()
            } else {
                format!("({})", types.join(", "))
            };
            output.emit(line, &format!("    {variant}{types},"));
            variants.push(Variant {
                name: variant.to_owned(),
                fields,
            });
            if self.take("}") {
                break;
            }
            if self.rest.starts_with('=') {
                return self.error(
                    "a variant has a name, not a number. Use a helper with match to give each one a value",
                );
            }
            self.expect(",")?;
            if self.take("}") {
                break;
            }
        }
        output.emit(line, "}");
        output.emit(line, &format!("impl BlastoItem for Record_{name} {{"));
        output.emit(line, "    fn blasto_bytes(&self) -> usize {");
        output.emit(line, "        match self {");
        for variant in &variants {
            let binds: Vec<_> = (0..variant.fields.len()).map(|i| format!("a{i}")).collect();
            let size: String = binds
                .iter()
                .map(|bind| format!(".saturating_add({bind}.blasto_bytes())"))
                .collect();
            let binds = if binds.is_empty() {
                String::new()
            } else {
                format!("({})", binds.join(", "))
            };
            output.emit(
                line,
                &format!("            Self::{}{binds} => 0usize{size},", variant.name),
            );
        }
        output.emit(line, "        }");
        output.emit(line, "    }");
        output.emit(line, "}");
        if let Some(dependencies) = self.export_types.take() {
            output.export(name, first_line, dependencies);
        }
        output.enums.push(Enum {
            exported,
            name: name.to_owned(),
            line,
            variants,
        });
        Ok(())
    }

    fn payload(&mut self, variant: &str) -> Parsed<Vec<(String, String)>> {
        let mut fields: Vec<(String, String)> = Vec::new();
        if !self.take("(") {
            return Ok(fields);
        }
        if self.rest.starts_with(')') {
            return self.error(format!("write `{variant}` without parentheses"));
        }
        loop {
            if fields.len() == MAX_PAYLOAD {
                return self.error("a variant supports at most 16 values");
            }
            let start = self.rest;
            let Ok(field) = self.name() else {
                self.rest = start;
                return self.error(payload_usage(variant));
            };
            if fields.iter().any(|(name, _)| name == field) {
                self.rest = start;
                return self.error(format!("duplicate value `{field}` in `{variant}`"));
            }
            if !self.take(":") {
                return self.error(payload_usage(variant));
            }
            let ty = self.ty(Place::Item)?;
            fields.push((field.to_owned(), public_type(&ty).into_owned()));
            if self.take(")") {
                return Ok(fields);
            }
            self.expect(",")?;
            if self.take(")") {
                return Ok(fields);
            }
        }
    }

    pub(super) fn known_enum(&self, name: &str) -> Option<&'a Enum> {
        self.enum_types.iter().find(|e| e.name == name)
    }

    /// The caller consumed the enum's name. A helper such as `Shape.area` can
    /// share the prefix, so give up on names that are not variants.
    pub(super) fn variant_value(
        &mut self,
        choice: &'a Enum,
        start: &'a str,
        depth: usize,
    ) -> Parsed<Option<String>> {
        let mut probe = self.look_ahead();
        if !probe.take(".") {
            return Ok(None);
        }
        let member = probe.ident().unwrap_or_default();
        let name = &choice.name;
        let Some(variant) = choice.variants.iter().find(|v| v.name == member) else {
            if self.helper_exists(&format!("{name}.{member}")) {
                return Ok(None);
            }
            self.expect(".")?;
            return self.error(format!(
                "`{name}` has no variant `{member}`. Choose from {}",
                choice.choices()
            ));
        };
        self.use_type(name, self.source.len() - start.len());
        self.expect(".")?;
        self.ident()?;
        let rust = format!("Record_{name}::{member}");
        let wanted = variant.fields.len();
        if wanted == 0 {
            if self.rest.starts_with('(') {
                return self.error(format!(
                    "`{name}.{member}` holds no values. Remove the parentheses"
                ));
            }
            return Ok(Some(rust));
        }
        let usage = format!(
            "`{name}.{member}` needs {}, as in `{name}.{member}({})`",
            count(wanted, "value"),
            variant.names()
        );
        if !self.take("(") {
            return self.error(usage);
        }
        let mut values = Vec::new();
        for (index, (_, ty)) in variant.fields.iter().enumerate() {
            if (index > 0 && !self.take(",")) || self.rest.starts_with([',', ')']) {
                return self.error(usage);
            }
            // The declared type picks the interface for an object here.
            values.push(self.item(depth + 1, Some(ty))?);
        }
        self.take(",");
        if !self.take(")") {
            return self.error(usage);
        }
        Ok(Some(format!("{rust}({})", values.join(", "))))
    }

    /// `match (value) {`. A call to a helper named match has no brace after it.
    pub(super) fn at_match(&self) -> bool {
        if !self.at_word("match") {
            return false;
        }
        let mut probe = self.look_ahead();
        probe.take("match") && after_parentheses(probe.rest).is_some_and(|s| s.starts_with('{'))
    }

    // Read up to the opening brace. Text patterns compare with a borrowed view.
    fn match_value(&mut self, depth: usize) -> Parsed<String> {
        self.uses.matching = true;
        self.needs_text = true;
        self.expect("match")?;
        self.expect("(")?;
        let value = self.expression(depth)?;
        self.expect(")")?;
        self.expect("{")?;
        if self.rest.starts_with('}') {
            return self.error("a match needs at least one arm, as in `_ => 0`");
        }
        Ok(if self.rest.starts_with(['"', '\'']) {
            format!("({value}).as_str()")
        } else {
            value
        })
    }

    fn match_arm(&mut self, coverage: &mut Coverage<'a>) -> Parsed<Arm<'a>> {
        let line = self.line();
        if coverage.other {
            return self.error("this arm can never run, since `_` above it matches everything");
        }
        let mut names = Vec::new();
        let mut patterns = Vec::new();
        loop {
            let start = self.rest;
            let pattern = self.match_pattern(coverage, &mut names)?;
            patterns.push(pattern);
            if !names.is_empty() && (patterns.len() > 1 || self.rest.starts_with('|')) {
                self.rest = start;
                return self.error("use `_` instead of names when an arm has several patterns");
            }
            if !self.take("|") {
                break;
            }
        }
        if !self.take("=>") {
            return self.error("expected `=>` after the pattern, as in `_ => 0`");
        }
        Ok(Arm {
            line,
            rust: patterns.join(" | "),
            names,
        })
    }

    fn match_pattern(
        &mut self,
        coverage: &mut Coverage<'a>,
        names: &mut Vec<&'a str>,
    ) -> Parsed<String> {
        let start = self.rest;
        if self.take("_") {
            if self.rest.starts_with(super::ident_char) {
                self.rest = start;
                return self.error(PATTERN);
            }
            coverage.other = true;
            return Ok("_".into());
        }
        if !self.rest.starts_with(ident_start) || self.at_word("true") || self.at_word("false") {
            let rust = self.literal_pattern()?;
            if coverage.name.is_some() {
                self.rest = start;
                return self.error("use variants of the same enum in every arm");
            }
            coverage.literal = true;
            self.note_pattern(coverage, start, rust.clone(), &rust)?;
            return Ok(rust);
        }
        let name = self.ident()?;
        if !self.take(".") {
            self.rest = start;
            return self.error(PATTERN);
        }
        let member = self.ident()?;
        let public = format!("{name}.{member}");
        let mut binds = Vec::new();
        let parentheses = self.take("(");
        if parentheses {
            loop {
                let start = self.rest;
                // `_` skips a value.
                let bind = self.name()?;
                if bind == "_" {
                    binds.push("_".to_owned());
                } else {
                    if names.contains(&bind) {
                        self.rest = start;
                        return self.error("give each value in a pattern a different name");
                    }
                    names.push(bind);
                    binds.push(format!("v_{bind}"));
                }
                if self.take(")") {
                    break;
                }
                if !self.take(",") {
                    return self.error("write one name or `_` for each value");
                }
                if self.take(")") {
                    break;
                }
            }
        }
        if self.owned {
            let problem = self.check_variant(coverage, name, member, parentheses, binds.len());
            if let Some(problem) = problem {
                self.rest = start;
                return self.error(problem);
            }
            self.use_type(name, self.source.len() - start.len());
        }
        coverage.name = Some(name);
        self.note_pattern(coverage, start, member.to_owned(), &public)?;
        let binds = if binds.is_empty() {
            String::new()
        } else {
            format!("({})", binds.join(", "))
        };
        Ok(format!("Record_{name}::{member}{binds}"))
    }

    fn check_variant(
        &self,
        coverage: &Coverage<'_>,
        name: &str,
        member: &str,
        parentheses: bool,
        binds: usize,
    ) -> Option<String> {
        let Some(choice) = self.known_enum(name) else {
            return Some(format!("unknown enum `{name}`"));
        };
        if coverage.literal || coverage.name.is_some_and(|first| first != name) {
            return Some("use variants of the same enum in every arm".into());
        }
        let Some(variant) = choice.variants.iter().find(|v| v.name == member) else {
            return Some(format!(
                "`{name}` has no variant `{member}`. Choose from {}",
                choice.choices()
            ));
        };
        let wanted = variant.fields.len();
        if wanted == 0 && parentheses {
            return Some(format!(
                "`{name}.{member}` holds no values. Remove the parentheses"
            ));
        }
        (wanted != binds).then(|| {
            format!(
                "`{name}.{member}` holds {}. Name each one, as in `{name}.{member}({})`, or use `_`",
                count(wanted, "value"),
                variant.names()
            )
        })
    }

    fn note_pattern(
        &mut self,
        coverage: &mut Coverage<'a>,
        start: &'a str,
        key: String,
        shown: &str,
    ) -> Parsed<()> {
        if coverage.seen.contains(&key) {
            self.rest = start;
            return self.error(format!("another arm already handles `{shown}`"));
        }
        coverage.seen.push(key);
        Ok(())
    }

    fn literal_pattern(&mut self) -> Parsed<String> {
        if self.rest.starts_with(['"', '\'']) {
            return self.string();
        }
        for word in ["true", "false"] {
            if self.take(word) {
                return Ok(word.into());
            }
        }
        let start = self.rest;
        let minus = if self.take("-") { "-" } else { "" };
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            if self.float_literal()?.is_some() {
                self.rest = start;
                return self.error("a pattern cannot be a float. Compare floats with `<` or `>`");
            }
            let digits = self.consume_while(|c| c.is_ascii_digit());
            // Leading zeros do not make a different number.
            let digits = digits.trim_start_matches('0');
            let digits = if digits.is_empty() { "0" } else { digits };
            let minus = if digits == "0" { "" } else { minus };
            return Ok(format!("{minus}{digits}"));
        }
        self.rest = start;
        self.error(PATTERN)
    }

    // Point at the match itself. The missing arm has no position of its own.
    fn check_coverage(&mut self, coverage: &Coverage<'_>, start: &'a str) -> Parsed<()> {
        if coverage.other || !self.owned {
            return Ok(());
        }
        let missing: Vec<_> = if let Some(choice) = coverage.name.and_then(|n| self.known_enum(n)) {
            choice
                .variants
                .iter()
                .filter(|v| !coverage.seen.contains(&v.name))
                .map(|v| format!("`{}.{}`", choice.name, v.name))
                .collect()
        } else if coverage.seen.iter().any(|s| s == "true" || s == "false") {
            ["true", "false"]
                .iter()
                .filter(|word| !coverage.seen.iter().any(|s| s == *word))
                .map(|word| format!("`{word}`"))
                .collect()
        } else {
            self.rest = start;
            return self
                .error("a match on numbers or text needs a final `_` arm for every other value");
        };
        if missing.is_empty() {
            return Ok(());
        }
        self.rest = start;
        self.error(format!(
            "this match does not handle {}. Add the missing arm or a final `_` arm",
            missing.join(", ")
        ))
    }

    /// A match that gives a value. Each arm is one expression.
    pub(super) fn match_expression(&mut self, depth: usize) -> Parsed<String> {
        let start = self.rest;
        let mut line = self.line();
        let value = self.match_value(depth + 1)?;
        let mut coverage = Coverage::default();
        let mut rust = format!("(match {value} {{");
        loop {
            let arm = self.match_arm(&mut coverage)?;
            let outer = self.bindings.len();
            self.bindings.extend(&arm.names);
            let from = self.offset();
            let result = self.initializer(depth + 1)?;
            let list = self
                .temporary_list
                .as_ref()
                .is_some_and(|(span, _)| *span == (from..self.token_end));
            if list {
                self.rest = &self.source[from..];
                return self.error("a match arm gives one value, not an array");
            }
            let result = self.read_slice(result);
            self.bindings.truncate(outer);
            // Give each arm its own generated line, so an error in it points
            // to the right place in the source.
            if arm.line > line {
                line = arm.line;
                rust.push_str(&format!("\0;{line}\0"));
            }
            rust.push_str(&format!(" {} => {{ {result} }}", arm.rust));
            if self.take("}") {
                break;
            }
            if !self.take(",") {
                return self.error("separate the arms of a match with commas");
            }
            if self.take("}") {
                break;
            }
        }
        self.check_coverage(&coverage, start)?;
        rust.push_str(" })");
        // An array from inside an arm never names the whole match.
        self.temporary_list = None;
        Ok(rust)
    }

    /// A match that runs statements. It returns when every arm returns.
    pub(super) fn match_statement(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
    ) -> Parsed<bool> {
        if block.depth + 1 >= MAX_BLOCK_DEPTH {
            return self.error("control flow may nest at most 32 levels");
        }
        let start = self.rest;
        let line = self.line();
        let indent = "    ".repeat(block.depth + 1);
        let value = self.match_value(0)?;
        output.emit(line, &format!("{indent}match {value} {{"));
        let mut coverage = Coverage::default();
        let mut all_return = true;
        while !self.rest.starts_with('}') {
            let arm = self.match_arm(&mut coverage)?;
            let outer = self.bindings.len();
            self.bindings.extend(&arm.names);
            output.emit(arm.line, &format!("{indent}{} => {{", arm.rust));
            let inner = Block {
                depth: block.depth + 1,
                ..block
            };
            if !self.rest.starts_with('{') {
                return self
                    .error("put the steps of an arm in braces, as in `_ => { count += 1; }`");
            }
            all_return &= self.statement_body(output, inner)?;
            self.bindings.truncate(outer);
            let end = self.newlines.partition_point(|&n| n < self.token_end) + 1;
            output.emit(end, &format!("{indent}}}"));
            self.take(",");
        }
        self.check_coverage(&coverage, start)?;
        let end = self.line();
        self.expect("}")?;
        output.emit(end, &format!("{indent}}}"));
        Ok(all_return)
    }
}

fn payload_usage(variant: &str) -> String {
    format!("name each value and give it a type, as in `{variant}(size: float)`")
}

const PATTERN: &str =
    "expected a pattern: a variant such as `Shape.Circle(radius)`, a number, text, true, false or `_`";

/// Text after a balanced `(...)`, skipping quoted text and comments.
pub(super) fn after_parentheses(text: &str) -> Option<&str> {
    text.starts_with('(').then(|| after_brackets(text))?
}

/// The same for any bracket or quoted text at the start.
pub(super) fn after_brackets(text: &str) -> Option<&str> {
    let mut depth = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(after_space(&text[at + 1..]));
                }
            }
            '/' if chars.peek().is_some_and(|(_, next)| *next == '/') => {
                while chars.next_if(|(_, next)| *next != '\n').is_some() {}
            }
            '"' | '\'' | '`' => loop {
                match chars.next()?.1 {
                    '\\' => {
                        chars.next();
                    }
                    end if end == c => break,
                    _ => {}
                }
            },
            _ => {}
        }
        if depth == 0 {
            // The text starts with a quote. Continue right after it.
            let rest = chars.peek().map_or("", |&(at, _)| &text[at..]);
            return Some(after_space(rest));
        }
    }
    None
}

pub(super) fn after_space(text: &str) -> &str {
    let mut rest = text.trim_start();
    while rest.starts_with("//") {
        rest = rest.trim_start_matches(|c| c != '\n').trim_start();
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::after_parentheses;
    use crate::frontend::{translate, translate_docs};

    #[test]
    fn a_match_needs_a_brace_after_its_value() {
        for (text, rest) in [
            ("(a) { b }", Some("{ b }")),
            ("(a(\")\", ')')) // note )\n {", Some("{")),
            ("(`(${a}`) ;", Some(";")),
            ("(a", None),
            ("a) {", None),
        ] {
            assert_eq!(after_parentheses(text), rest, "{text}");
        }
    }

    #[test]
    fn variants_payloads_and_calls_are_recorded_once() {
        let code = translate_docs(
            r#"export enum Shape { Circle(radius: float), Point }
export function area(shape: Shape): float {
    return match (shape) {
        Shape.Circle(radius) => square(radius),
        Shape.Point => 0.0,
    };
}
export function square(n: float): float { return n * n; }
function Shape.name(): string { return "shape"; }
function main(): void { console.log(area(Shape.Point), Shape.name()); }"#,
        )
        .unwrap();
        assert_eq!(code.enums[0].variants[0].label(), "Circle(radius: float)");
        assert!(code.enums[0].exported);
        assert_eq!(code.declarations[0].calls, ["square"]);
        assert_eq!(code.declarations[3].calls, ["area", "Shape.name"]);
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn a_missing_case_points_to_the_match() {
        let error = translate(
            "enum Light { Red, Green }
function main(): void {
    const light = Light.Red;
    console.log(1, match (light) { Light.Red => 1 });
}",
        )
        .unwrap_err();
        assert_eq!((error.line, error.column), (4, 20));
        assert!(error.message.contains("`Light.Green`"));
    }

    #[test]
    fn deeply_nested_matches_stop_with_an_error() {
        let mut value = "1".to_owned();
        for _ in 0..70 {
            value = format!("match (1) {{ _ => {value} }}");
        }
        let error = translate(&format!(
            "function main(): void {{ console.log({value}); }}"
        ))
        .unwrap_err();
        assert!(error.message.contains("too complex"));
    }
}
