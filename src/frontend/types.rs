//! Names of types. The parser keeps one short spelling for each type and turns
//! it into Rust or back into Blasto. rustc still checks every value.
use super::{ident_char, scalar_type, Parsed, Parser, Translation, INTEGERS};
use std::borrow::Cow;
use std::collections::HashSet;

const MAX_TYPE_PARAMETERS: usize = 8;
/// Levels of types inside a written type, such as `Map<string, u32[]>`.
const MAX_TYPE_DEPTH: usize = 16;

const MAX_ARRAY_LEVELS: usize = 8;

/// Optional parts of the language. The first pass finds the ones a program
/// uses, so every other program keeps the same generated code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Features {
    pub float: bool,
    pub bytes: bool,
    pub collections: bool,
    pub generics: bool,
    /// An enum declaration or a match.
    pub matching: bool,
    /// An array, a map, a set or an interface inside another value.
    pub nested: bool,
    pub json: bool,
}

impl Features {
    pub fn extended(self) -> bool {
        self.float
            || self.bytes
            || self.collections
            || self.generics
            || self.matching
            || self.nested
    }
}

/// Where a type appears decides which ones make sense there.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    /// Parameters of main and routes. The host supplies these as text.
    Input,
    /// A field of an interface.
    Field,
    /// One value: a list item, a payload in an enum or a type argument.
    Item,
    /// A Map key or a Set value.
    Key,
    /// A helper's parameter or result, or a local binding.
    Value,
}

fn is_word(c: char) -> bool {
    c == '$' || ident_char(c)
}

/// Replace each name in a type, keeping brackets and commas.
pub(super) fn map_names(ty: &str, name: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(ty.len() + 16);
    let mut rest = ty;
    while let Some(first) = rest.chars().next() {
        let after = rest.trim_start_matches(is_word);
        if after.len() < rest.len() {
            let word = &rest[..rest.len() - after.len()];
            out.push_str(&name(word));
            rest = after;
        } else {
            out.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    out
}

/// Interface and enum names in a type, without built-in types or parameters.
fn declared_names(ty: &str) -> Vec<&str> {
    ty.split(|c| !is_word(c))
        .filter(|word| word.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect()
}

pub(super) fn is_collection(ty: &str) -> bool {
    ty.starts_with("Map<") || ty.starts_with("Set<")
}

/// Helpers borrow objects, enums, maps and sets. Other values are copied.
pub(super) fn is_borrowed(ty: &str) -> bool {
    !scalar_type(ty) && !matches!(ty, "void" | "bytes") && !ty.starts_with('$')
}

pub(super) fn is_open(ty: &str) -> bool {
    ty.contains('$')
}

/// The spelling people write, for docs and messages.
pub(super) fn public_type(ty: &str) -> Cow<'_, str> {
    match ty {
        "str" => "string".into(),
        "bool" => "boolean".into(),
        _ if !ty.contains(['<', '$']) => ty.into(),
        _ => map_names(ty, |word| match word {
            "str" => "string".into(),
            "bool" => "boolean".into(),
            _ => word.trim_start_matches('$').into(),
        })
        .into(),
    }
}

pub(super) fn rust_type(ty: &str, owned: bool) -> Cow<'_, str> {
    match ty {
        "void" => "()".into(),
        "str" if owned => "String".into(),
        "str" => "&'s str".into(),
        "bool" => "bool".into(),
        _ if INTEGERS.contains(&ty) => ty.into(),
        _ => owned_type(ty).into(),
    }
}

/// The Rust type of a value that another value can hold.
fn owned_type(ty: &str) -> String {
    if let Some(item) = ty.strip_suffix("[]") {
        return format!("BlastoList<{}>", owned_type(item));
    }
    if let Some((name, arguments)) = ty.strip_suffix('>').and_then(|s| s.split_once('<')) {
        let name = match name {
            // Only the type arguments of a call.
            "" => String::new(),
            "Map" => "BlastoMap".into(),
            "Set" => "BlastoSet".into(),
            _ => format!("Record_{name}"),
        };
        let arguments: Vec<_> = split_arguments(arguments)
            .into_iter()
            .map(owned_type)
            .collect();
        return format!("{name}<{}>", arguments.join(", "));
    }
    match ty {
        "str" | "string" => "String".into(),
        "bool" | "boolean" => "bool".into(),
        "float" => "f64".into(),
        "bytes" => "Vec<u8>".into(),
        _ if INTEGERS.contains(&ty) => ty.into(),
        _ => match ty.strip_prefix('$') {
            Some(parameter) => format!("Param_{parameter}"),
            None => format!("Record_{ty}"),
        },
    }
}

/// The types between the outer angle brackets, or none.
pub(super) fn type_arguments(ty: &str) -> Vec<&str> {
    let inner = ty.strip_suffix('>').and_then(|s| s.split_once('<'));
    inner.map_or_else(Vec::new, |(_, arguments)| split_arguments(arguments))
}

/// Split `string, Map<string, u32>` at its outer commas.
fn split_arguments(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (at, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

impl<'a> Parser<'a> {
    /// `<T, U>` after the name of a helper or an interface.
    pub(super) fn type_parameters(&mut self) -> Parsed<()> {
        self.type_params.clear();
        self.key_params.clear();
        if !self.rest.starts_with('<') {
            return Ok(());
        }
        self.expect("<")?;
        self.uses.generics = true;
        self.needs_text = true;
        loop {
            let start = self.rest;
            let name = self.name()?;
            let problem = if !name.starts_with(|c: char| c.is_ascii_uppercase()) {
                "start a type parameter with an uppercase letter, as in `T`".to_owned()
            } else if matches!(name, "Map" | "Set") || self.is_declared_type(name) {
                format!("`{name}` already names a type. Choose another name such as `T`")
            } else if self.type_params.contains(&name) {
                format!("duplicate type parameter `{name}`")
            } else if self.type_params.len() == MAX_TYPE_PARAMETERS {
                format!("use at most {MAX_TYPE_PARAMETERS} type parameters")
            } else {
                String::new()
            };
            if !problem.is_empty() {
                self.rest = start;
                return self.error(problem);
            }
            if self.at_word("extends") {
                return self.error(
                    "a type parameter cannot have a limit. Remove `extends` and pass what the helper needs",
                );
            }
            self.type_params.push(name);
            if self.take(">") {
                return Ok(());
            }
            self.expect(",")?;
        }
    }

    /// The Rust version of the declared type parameters, or nothing.
    pub(super) fn rust_parameters(&self, bounds: bool) -> String {
        if self.type_params.is_empty() {
            return String::new();
        }
        let parameter = |name: &&str| {
            let key = if self.key_params.contains(name) {
                " + BlastoKey"
            } else {
                ""
            };
            if bounds {
                format!("Param_{name}: BlastoValue{key}")
            } else {
                format!("Param_{name}")
            }
        };
        let names: Vec<_> = self.type_params.iter().map(parameter).collect();
        format!("<{}>", names.join(", "))
    }

    fn is_declared_type(&self, name: &str) -> bool {
        self.record_types.iter().any(|r| r.name == name)
            || self.enum_types.iter().any(|e| e.name == name)
    }

    pub(super) fn ty(&mut self, place: Place) -> Parsed<Cow<'a, str>> {
        if self.type_depth == MAX_TYPE_DEPTH {
            return self.error(format!("nest types at most {MAX_TYPE_DEPTH} levels"));
        }
        self.type_depth += 1;
        let ty = self.single_type(place)?;
        // Elsewhere the caller decides what one pair of brackets means.
        let ty = match place {
            Place::Field | Place::Item => self.nested_array(ty)?,
            Place::Input | Place::Key | Place::Value => ty,
        };
        self.type_depth -= 1;
        Ok(ty)
    }

    /// `[]` after a type inside another type, once for each level.
    fn nested_array(&mut self, mut ty: Cow<'a, str>) -> Parsed<Cow<'a, str>> {
        let mut levels = 0;
        while self.take("[") {
            self.expect("]")?;
            levels += 1;
            if levels > MAX_ARRAY_LEVELS {
                return self.error(format!("nest arrays at most {MAX_ARRAY_LEVELS} levels"));
            }
            self.nest();
            ty = format!("{ty}[]").into();
        }
        Ok(ty)
    }

    /// `[]` after the type of a parameter or a local value. Any other pair
    /// belongs to the item, so `u32[][]` is an array of `u32[]`.
    pub(super) fn array_of(&mut self, ty: Cow<'a, str>) -> Parsed<(Cow<'a, str>, bool)> {
        if !self.take("[") {
            return Ok((ty, false));
        }
        self.expect("]")?;
        if is_collection(&ty) {
            self.nest();
        }
        Ok((self.nested_array(ty)?, true))
    }

    /// The next pass gives every stored value its own copy of its contents.
    pub(super) fn nest(&mut self) {
        self.uses.nested = true;
        self.needs_text = true;
    }

    fn single_type(&mut self, place: Place) -> Parsed<Cow<'a, str>> {
        let start = self.rest;
        let offset = self.offset();
        let name = self.ident()?;
        match name {
            "string" => {
                self.has_strings = true;
                return Ok("str".into());
            }
            "boolean" => return Ok("bool".into()),
            _ if INTEGERS.contains(&name) => return Ok(name.into()),
            "float" | "f64" if place != Place::Key => {
                self.uses.float = true;
                self.needs_text = true;
                return Ok("float".into());
            }
            "bytes" if !matches!(place, Place::Input | Place::Key) => {
                self.uses.bytes = true;
                self.needs_text = true;
                return Ok("bytes".into());
            }
            _ => {}
        }
        if self.type_params.contains(&name) && place != Place::Input {
            if place == Place::Key && !self.key_params.contains(&name) {
                if !self.in_signature {
                    self.rest = start;
                    if self.in_interface {
                        return self.error(format!(
                            "an interface cannot use `{name}` as a key. Choose a type such as string"
                        ));
                    }
                    return self.error(format!(
                        "to use `{name}` as a key here, also use it as a Map key or Set value in the helper's parameters or result"
                    ));
                }
                self.key_params.push(name);
            }
            return Ok(format!("${name}").into());
        }
        if matches!(name, "Map" | "Set") && self.rest.starts_with('<') {
            match place {
                Place::Value => {}
                Place::Field | Place::Item => self.nest(),
                Place::Key => {
                    self.rest = start;
                    return self.error("a Map key or Set value is a string, boolean or integer");
                }
                Place::Input => {
                    self.rest = start;
                    return self.error(format!(
                        "a {name} can be a helper's parameter but not an input of main or a route"
                    ));
                }
            }
            return self.collection_type(name).map(Cow::Owned);
        }
        let named = name.as_bytes()[0].is_ascii_uppercase();
        if named && matches!(place, Place::Field | Place::Item | Place::Value) {
            // Force a second pass even if a type is mentioned but never declared.
            self.needs_text = true;
            let interface = self.record_types.iter().find(|r| r.name == name);
            let enumeration = self.enum_types.iter().any(|e| e.name == name);
            if place == Place::Field && interface.is_some() {
                self.nest();
            }
            if !self.owned || enumeration || interface.is_some() {
                self.use_type(name, offset);
                let wanted = self.owned.then(|| interface.map_or(0, |r| r.params.len()));
                return self.type_arguments(name, wanted);
            }
            self.rest = start;
            return self.error(format!("unknown interface `{name}`"));
        }
        self.rest = start;
        let tip = match (name, place) {
            ("str", _) => "Use string",
            ("bool", _) => "Use boolean",
            ("number", _) => "Choose an integer type such as u32 or i64, or use float",
            (_, Place::Key) => "A Map key or Set value is a string, boolean or integer",
            (_, Place::Input) => "Use string, boolean, float or an integer type",
            _ => "Use string, boolean, float, bytes, an integer type or an interface",
        };
        self.error(format!("unsupported type `{name}`. {tip}"))
    }

    // Type arguments use the same grammar as other types. Record the written
    // form without spaces, so equal types always have equal names.
    fn type_arguments(&mut self, name: &'a str, wanted: Option<usize>) -> Parsed<Cow<'a, str>> {
        let start = self.rest;
        let mut arguments = Vec::new();
        if self.take("<") {
            loop {
                arguments.push(self.ty(Place::Item)?);
                if self.take(">") {
                    break;
                }
                self.expect(",")?;
            }
        }
        if let Some(wanted) = wanted.filter(|&n| n != arguments.len()) {
            self.rest = start;
            return self.error(match wanted {
                0 => format!("`{name}` takes no type arguments"),
                _ => format!(
                    "`{name}` needs {}, as in `{name}<{}>`",
                    count(wanted, "type argument"),
                    vec!["string"; wanted].join(", ")
                ),
            });
        }
        Ok(if arguments.is_empty() {
            name.into()
        } else {
            format!("{name}<{}>", arguments.join(", ")).into()
        })
    }

    /// The caller consumed the name. The next token is `<`.
    pub(super) fn collection_type(&mut self, name: &str) -> Parsed<String> {
        self.uses.collections = true;
        self.needs_text = true;
        self.expect("<")?;
        let key = self.ty(Place::Key)?;
        let ty = if name == "Map" {
            if !self.take(",") {
                return self.error("give a Map a key and a value type, as in `Map<string, u32>`");
            }
            format!("Map<{key}, {}>", self.ty(Place::Item)?)
        } else {
            format!("Set<{key}>")
        };
        self.expect(">")?;
        Ok(ty)
    }

    /// `identity<string>("Tea")`. A comparison never has this shape, since a
    /// helper is not a value and comparisons cannot be chained.
    pub(super) fn at_type_arguments(&self) -> bool {
        self.rest.starts_with('<')
            && skip_type_arguments(self.rest).is_some_and(|rest| rest.starts_with('('))
    }

    /// Rust's spelling of explicit type arguments, or nothing.
    pub(super) fn call_types(&mut self, name: &'a str) -> Parsed<String> {
        if !self.at_type_arguments() {
            return Ok(String::new());
        }
        self.uses.generics = true;
        self.needs_text = true;
        let wanted = self
            .signatures
            .and_then(|all| all.get(name))
            .map(|sig| sig.type_params);
        let written = self.type_arguments(name, wanted)?;
        Ok(format!("::{}", rust_type(&written[name.len()..], true)))
    }

    /// A type that holds itself has no size. Report it here, where the
    /// declaration is, instead of in the generated code.
    pub(super) fn check_finite_type(&self, name: &str) -> Parsed<()> {
        let mut seen = HashSet::new();
        let mut pending = vec![name];
        while let Some(current) = pending.pop() {
            let fields = self
                .record_types
                .iter()
                .filter(|r| r.name == current)
                .flat_map(|r| &r.fields);
            let payloads = self
                .enum_types
                .iter()
                .filter(|e| e.name == current)
                .flat_map(|e| e.variants.iter().flat_map(|v| &v.fields));
            for (_, ty) in fields.chain(payloads) {
                for next in declared_names(ty) {
                    if next == name {
                        return self.error(format!(
                            "`{name}` cannot contain itself. Keep a list of values and refer to them by position"
                        ));
                    }
                    if seen.insert(next) {
                        pending.push(next);
                    }
                }
            }
        }
        Ok(())
    }

    /// Everything a program needs for the optional types it uses.
    pub(super) fn emit_types(&self, output: &mut Translation) {
        let uses = self.uses;
        let reads = self.decodes_json;
        let mut add = |used: bool, text: &str| {
            if used {
                output.runtime(text);
            }
        };
        if uses.float {
            add(true, include_str!("../types/float.rs.template"));
            add(
                self.conversions,
                include_str!("../types/float_integer.rs.template"),
            );
            add(uses.json, include_str!("../types/float_json.rs.template"));
            add(reads, include_str!("../types/float_decode.rs.template"));
            add(
                self.rust_calls,
                include_str!("../types/float_rust.rs.template"),
            );
        }
        if uses.bytes || uses.nested {
            add(true, include_str!("../types/view.rs.template"));
        }
        if uses.nested {
            add(true, include_str!("../types/nested.rs.template"));
            add(uses.json, include_str!("../types/nested_json.rs.template"));
            add(reads, include_str!("../types/nested_decode.rs.template"));
        } else {
            // Only the binding of a list, a map or a set ever owns one.
            add(
                self.last_slice.is_some(),
                include_str!("../types/owned_list.rs.template"),
            );
            add(
                uses.collections,
                include_str!("../types/owned_collections.rs.template"),
            );
        }
        if uses.bytes {
            add(true, include_str!("../types/bytes.rs.template"));
            add(
                self.last_slice.is_some(),
                include_str!("../types/bytes_slice.rs.template"),
            );
            add(uses.json, include_str!("../types/bytes_json.rs.template"));
            add(reads, include_str!("../types/bytes_decode.rs.template"));
            add(
                self.rust_calls,
                include_str!("../types/bytes_rust.rs.template"),
            );
        }
        if uses.collections {
            add(true, include_str!("../types/collections.rs.template"));
            add(
                uses.json,
                include_str!("../types/collections_json.rs.template"),
            );
            add(
                reads,
                include_str!("../types/collections_decode.rs.template"),
            );
            add(
                uses.nested,
                include_str!("../types/nested_collections.rs.template"),
            );
        }
        if uses.generics {
            let text = include_str!("../types/generics.rs.template");
            if uses.json {
                // Then a generic helper can also write any value as JSON.
                add(true, &text.replace("Debug", "Debug + BlastoJson"));
            } else {
                add(true, text);
            }
        }
    }
}

/// Text after balanced angle brackets that contain only type names.
pub(super) fn skip_type_arguments(text: &str) -> Option<&str> {
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(text[at + 1..].trim_start());
                }
            }
            ',' | '[' | ']' => {}
            _ if ident_char(c) || c.is_whitespace() => {}
            _ => return None,
        }
    }
    None
}

pub(super) fn count(n: usize, noun: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::{translate, translate_docs};

    #[test]
    fn names_convert_to_rust_and_back() {
        for (ty, rust, public) in [
            ("str", "String", "string"),
            ("bool", "bool", "boolean"),
            ("float", "f64", "float"),
            ("bytes", "Vec<u8>", "bytes"),
            ("$T", "Param_T", "T"),
            ("Shop", "Record_Shop", "Shop"),
            (
                "Map<str, float>",
                "BlastoMap<String, f64>",
                "Map<string, float>",
            ),
            ("Set<$T>", "BlastoSet<Param_T>", "Set<T>"),
            // Without type arguments these are ordinary interface names.
            ("Map", "Record_Map", "Map"),
            (
                "Box<Box<bool>>",
                "Record_Box<Record_Box<bool>>",
                "Box<Box<boolean>>",
            ),
        ] {
            assert_eq!(rust_type(ty, true), rust, "{ty}");
            assert_eq!(public_type(ty), public, "{ty}");
        }
    }

    #[test]
    fn type_arguments_end_at_the_matching_bracket() {
        assert_eq!(skip_type_arguments("<string>(1)"), Some("(1)"));
        assert_eq!(skip_type_arguments("<Box<u8>, T> (1)"), Some("(1)"));
        for text in ["<string", "< (a) >", "< 2 && b > (c)", "b > (c)"] {
            assert_eq!(skip_type_arguments(text), None, "{text}");
        }
    }

    #[test]
    fn signatures_keep_the_written_types() {
        let code = translate_docs(
            "interface Box<T> { value: T; }
function open<T, U>(box: Box<T>, keys: Set<U>, raw: bytes, n: f64): Map<U, T> { return new Map<U, T>(); }
function main(): void {}",
        )
        .unwrap();
        assert_eq!(
            code.declarations[0].signature,
            "function open<T, U>(box: Box<T>, keys: Set<U>, raw: bytes, n: float): Map<U, T>"
        );
        assert_eq!(code.records[0].params, ["T"]);
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn only_programs_with_new_types_get_new_code() {
        let old = translate(
            "function main(): void { const names = [\"Tea\"]; console.log(names[0], 1 + 2); }",
        )
        .unwrap();
        assert!(!old.extended);
        for name in [
            "BlastoMap",
            "BlastoMath",
            "blasto_bytes_from",
            "map limit",
            "f64",
        ] {
            assert!(!old.rust.contains(name), "{name}");
        }
        for body in [
            "console.log(1.5);",
            "console.log(Bytes.fromString(\"a\").length);",
            "console.log(new Set<u8>().size);",
            "console.log(match (1) { _ => 2 });",
        ] {
            let code = translate(&format!("function main(): void {{ {body} }}")).unwrap();
            assert!(code.extended, "{body}");
            assert!(crate::replay::require_expression_scope(&code).is_err());
        }
    }
}
