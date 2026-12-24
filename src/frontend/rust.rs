//! Rust written inside a Blasto file, and calls to imported Rust crates. The
//! scanner only finds where a block ends. rustc checks everything inside it.
use super::types::{self, is_collection};
use super::{
    ident_char, rust_type, Diagnostic, Hint, Import, Mode, Parsed, Parser, Place, Translation,
};
use crate::interop::{self, Crate};
use crate::modules::Unit;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

const OPEN_BLOCK: &str = "this Rust block has no closing `}`";
const OPEN_COMMENT: &str = "this Rust comment has no closing `*/`";
const OPEN_TEXT: &str = "this Rust text has no closing quote";
const UNSAFE: &str =
    "Rust blocks must be safe. Remove `unsafe` or use a crate that offers a safe function";
const NO_VALUE: &str = "a Rust block with a type gives a value. Use it in an expression, as in `const n = rust(u32) { 1 + 1 };`";

pub(super) struct RustBlock<'a> {
    ty: Option<Cow<'a, str>>,
    text: &'a str,
    /// Source line and text. The first line keeps its original column.
    lines: Vec<(usize, String)>,
}

/// Find the brace that closes a block. The text starts after the opening one.
/// Braces in Rust strings, characters and comments do not count.
fn block_end(text: &str) -> Result<usize, (usize, &'static str)> {
    let mut at = 0;
    let mut depth = 0;
    while let Some(&byte) = text.as_bytes().get(at) {
        let rest = &text[at..];
        let step = match byte {
            b'{' => {
                depth += 1;
                1
            }
            b'}' if depth == 0 => return Ok(at),
            b'}' => {
                depth -= 1;
                1
            }
            b'/' if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
            b'/' if rest.starts_with("/*") => comment_end(rest).ok_or((at, OPEN_COMMENT))?,
            b'"' => string_end(rest).ok_or((at, OPEN_TEXT))?,
            b'\'' => quote_end(rest),
            _ if ident_char(char::from(byte)) => {
                let after = rest.trim_start_matches(ident_char);
                let word = rest.len() - after.len();
                match &rest[..word] {
                    "unsafe" => return Err((at, UNSAFE)),
                    "r" | "br" | "cr" if after.starts_with(['"', '#']) => {
                        word + raw_end(after).ok_or((at, OPEN_TEXT))?
                    }
                    _ => word,
                }
            }
            _ => rest.chars().next().map_or(1, char::len_utf8),
        };
        at += step;
    }
    Err((0, OPEN_BLOCK))
}

// Rust allows a block comment inside another one.
fn comment_end(text: &str) -> Option<usize> {
    let mut at = 0;
    let mut depth = 0;
    while let Some(pair) = text.as_bytes().get(at..at + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

fn string_end(text: &str) -> Option<usize> {
    let mut at = 1;
    while let Some(byte) = text.as_bytes().get(at) {
        match byte {
            b'"' => return Some(at + 1),
            b'\\' => at += 2,
            _ => at += 1,
        }
    }
    None
}

// The text after r, br or cr. A raw name such as r#type has no quote.
fn raw_end(text: &str) -> Option<usize> {
    let after = text.trim_start_matches('#');
    let hashes = text.len() - after.len();
    let Some(body) = after.strip_prefix('"') else {
        return Some(hashes);
    };
    let close = format!("\"{}", "#".repeat(hashes));
    let end = body.find(&close)?;
    Some(hashes + 1 + end + close.len())
}

// A quote starts a character such as '{' or a lifetime such as 'a.
fn quote_end(text: &str) -> usize {
    let mut chars = text[1..].chars();
    match chars.next() {
        Some('\\') => {
            chars.next();
            let tail = chars.as_str();
            let end = tail.find('\'');
            end.map_or(1, |end| text.len() - tail.len() + end + 1)
        }
        Some(c) if c != '\'' && chars.as_str().starts_with('\'') => c.len_utf8() + 2,
        _ => 1,
    }
}

impl<'a> Parser<'a> {
    /// Only `rust {` and `rust(type) {` start a block. A variable or a
    /// function named `rust` keeps its ordinary meaning everywhere else.
    pub(super) fn at_rust_block(&self) -> bool {
        if self.mode == Mode::Replacement || !self.at_word("rust") {
            return false;
        }
        let mut probe = self.look_ahead();
        probe.take("rust");
        if probe.take("(") {
            // The real parse explains a missing or unsupported type.
            let _ = probe.ident();
            if let Some(rest) = types::skip_type_arguments(probe.rest) {
                probe.rest = rest;
            }
            if probe.take("[") {
                probe.take("]");
            }
            if !probe.take(")") {
                return false;
            }
        }
        probe.rest.starts_with('{')
    }

    /// Call this only after `at_rust_block`.
    fn rust_block(&mut self) -> Parsed<RustBlock<'a>> {
        if self.numeric_only {
            return self.error("Rust blocks are not allowed in a replacement");
        }
        let start = self.location(self.offset());
        self.rust_at.get_or_insert(start);
        self.needs_text = true;
        self.expect("rust")?;
        let mut ty = None;
        if self.take("(") {
            let start = self.rest;
            let written = self.ty(Place::Value)?;
            if is_collection(&written) {
                self.rest = start;
                return self
                    .error("a Rust block cannot give a Map or a Set. Return text or an interface");
            }
            ty = Some(written);
            if self.rest.starts_with('[') {
                return self.error("a Rust block can give one value but not an array");
            }
            self.expect(")")?;
        }
        let open = self.offset();
        let body = &self.rest[1..];
        let end = match block_end(body) {
            Ok(end) => end,
            Err((at, problem)) => {
                self.rest = &body[at..];
                return self.error(problem);
            }
        };
        let text = &body[..end];
        // Source markers use this character, so it can never come from a file.
        if let Some(at) = text.find('\0') {
            self.rest = &body[at..];
            return self.error("remove the hidden NUL character from this Rust block");
        }
        let (first, column) = self.location(open + 1);
        let mut lines = Vec::new();
        for (index, line) in text.split('\n').enumerate() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if index > 0 {
                lines.push((first + index, line.to_owned()));
            } else if !line.trim().is_empty() {
                lines.push((first, " ".repeat(column - 1) + line));
            }
        }
        self.rust_blocks.push(crate::interop::InlineRust {
            line: first,
            column,
            text: text.to_owned(),
        });
        self.rest = &body[end + 1..];
        self.skip();
        Ok(RustBlock { ty, text, lines })
    }

    // Give the block a copy of each Blasto value it mentions, under the name
    // used in the source. Each line then keeps its own place in the source.
    fn rust_code(&self, block: &RustBlock<'_>) -> String {
        let words: HashSet<_> = block.text.split(|c| !ident_char(c)).collect();
        let used = |name: &&str| words.contains(name) && !interop::reserved(name);
        let mut names: Vec<_> = self.bindings.iter().copied().filter(used).collect();
        names.sort_unstable();
        names.dedup();
        let mut code = String::from("{");
        for name in names {
            code.push_str(&format!(" let {name} = v_{name}.blasto_read();"));
        }
        for (line, text) in &block.lines {
            code.push_str(&format!("\0;{line}\0{text}"));
        }
        code.push('}');
        code
    }

    pub(super) fn rust_value(&mut self) -> Parsed<String> {
        let block = self.rust_block()?;
        let code = self.rust_code(&block);
        Ok(match &block.ty {
            Some(ty) if ty == "float" => {
                format!("({{ let blasto_rust: f64 = {code}; blasto_finite(blasto_rust) }})")
            }
            Some(ty) => {
                let ty = rust_type(ty, true);
                format!("({{ let blasto_rust: {ty} = {code}; blasto_rust }})")
            }
            None => format!("blasto_rust_value({code})"),
        })
    }

    pub(super) fn rust_statement(&mut self) -> Parsed<String> {
        let start = self.rest;
        let block = self.rust_block()?;
        if block.ty.is_some() {
            self.rest = start;
            return self.error(NO_VALUE);
        }
        self.take(";");
        Ok(self.rust_code(&block))
    }

    /// Functions, types and `use` lines at the top level of a file.
    pub(super) fn rust_items(&mut self, output: &mut Translation) -> Parsed<()> {
        let start = self.rest;
        let block = self.rust_block()?;
        if block.ty.is_some() {
            self.rest = start;
            return self.error("remove the type from this Rust block. A type needs an expression");
        }
        self.take(";");
        let first = output.lines.len();
        for (line, text) in &block.lines {
            output.emit(*line, text);
        }
        output.keep_from(first);
        output.interop.items = true;
        Ok(())
    }

    /// Bring imported names into the generated program, once each.
    pub(super) fn rust_imports(files: &[Unit], output: &mut Translation) -> Parsed<()> {
        let first = output.lines.len();
        let mut names = HashMap::new();
        for unit in files {
            for import in &unit.rust_imports {
                let Some(item) = &import.rust else { continue };
                let line = unit.line + import.line - 1;
                let error = |message| Diagnostic {
                    line,
                    column: import.column,
                    message,
                    hint: Hint::None,
                };
                let at = (line, import.column);
                output.interop.add(item, at).map_err(error)?;
                let ident = item.ident();
                for name in &import.names {
                    let path = if !import.namespace {
                        format!("::{ident}::{name}")
                    } else if *name == ident {
                        format!("::{ident}")
                    } else {
                        format!("::{ident} as {name}")
                    };
                    match names.get(name) {
                        Some(known) if *known == path => continue,
                        Some(_) => {
                            return Err(error(format!(
                                "another file imports a different `{name}` from Rust. Choose one of them"
                            )));
                        }
                        None => {}
                    }
                    // A crate is already in scope under its own name.
                    if !import.namespace || *name != ident {
                        output.emit(line, &format!("#[allow(unused_imports)] use {path};"));
                    }
                    names.insert(name.clone(), path);
                }
            }
        }
        // Someone who builds this Rust by hand needs the same crates.
        let crates = output.interop.crates.iter().filter(|item| !item.dylib);
        let notes: Vec<_> = crates.map(Crate::dependency).collect();
        for note in notes {
            output.emit(1, &format!("// Cargo.toml: {note}"));
        }
        output.keep_from(first);
        Ok(())
    }

    /// Each file sees only the names in its own imports.
    pub(super) fn rust_import(&self, name: &str) -> Option<&'a Import> {
        let mut imports = self.unit?.rust_imports.iter();
        imports.find(|import| import.names.iter().any(|other| other == name))
    }

    /// The crate and Rust path for `slugify` or `slug.slugify`.
    pub(super) fn rust_function(&self, name: &str) -> Option<(&'a Crate, String)> {
        let (first, member) = match name.split_once('.') {
            Some((first, member)) => (first, Some(member)),
            None => (name, None),
        };
        let import = self.rust_import(first)?;
        if import.namespace != member.is_some() {
            return None;
        }
        let item = import.rust.as_ref()?;
        let path = format!("::{}::{}", item.ident(), member.unwrap_or(first));
        Some((item, path))
    }

    pub(super) fn at_rust_call(&self) -> bool {
        if self.unit.is_none_or(|unit| unit.rust_imports.is_empty()) {
            return false;
        }
        let mut probe = self.look_ahead();
        let Ok(first) = probe.ident() else {
            return false;
        };
        let mut name = first.to_owned();
        if probe.take(".") {
            let Ok(member) = probe.ident() else {
                return false;
            };
            name = format!("{first}.{member}");
        }
        probe.rest.starts_with('(') && self.rust_function(&name).is_some()
    }

    /// Parse the arguments after `name(`. Like a call to a `blasto:` module,
    /// a missing value or an error stops here unless the source handles it.
    pub(super) fn rust_call(
        &mut self,
        (item, path): (&Crate, String),
        offset: usize,
        depth: usize,
    ) -> Parsed<String> {
        self.needs_text = true;
        self.rust_calls = true;
        let mut args = Vec::new();
        for (arg, _) in self.call_arguments(depth)? {
            // Rust picks the type of a plain number from the function.
            args.push(if Self::decimal_literal_end(&arg).is_some() {
                arg
            } else {
                format!("blasto_rust_argument(&({arg}))")
            });
        }
        let call = format!("blasto_rust_reply({path}({}))", args.join(", "));
        let required = format!("blasto_std_require({:?}, {call})", item.label());
        self.std_result = Some(call);
        Ok(self.mark_operator(offset, required))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_project};
    use super::*;
    use crate::backend::Failure;
    use crate::modules::Project;
    use std::path::Path;

    fn project(entry: &str, library: &str) -> Result<Translation, Failure> {
        let path = Path::new("main.blasto");
        let project = Project::load_with(path, entry.into(), |_| Ok(library.into()))?;
        translate_project(&project, Mode::Program, false)
    }

    fn slug(body: &str) -> Result<Translation, Failure> {
        let source = format!(
            "import {{ slugify }} from \"rust:slug@0.1\";\n\
             import * as json from \"rust:serde_json@1?features=preserve_order\";\n\
             function main(text: string): void {{ {body} }}"
        );
        project(&source, "")
    }

    #[test]
    fn only_a_real_closing_brace_ends_a_block() {
        for text in [
            "",
            " let point = Point { x: 1 }; ",
            r#" let s = "}"; let t = "\"}"; "#,
            " let s = r\"}\\\"; ",
            r###" let s = r#"} " }"#; let b = br##"}"# }"##; "###,
            r" let c = '}'; let q = '\''; let b = b'{'; let u = '\u{7d}'; ",
            " fn first<'a>(x: &'a str) -> &'a str { x } ",
            " 'outer: loop { break 'outer; } ",
            " // } comment\n let x = 1; /* } /* { */ } */ ",
            " let r#type = 1; let r = 2; let br = 3; ",
            " let \u{e9} = '\u{e9}'; let s = \"\u{1f375}}\"; ",
            " println!(\"{{}} {}\", 1); ",
        ] {
            let source = format!("{text}}} rest }}");
            assert_eq!(block_end(&source), Ok(text.len()), "{text}");
        }
        for (text, at, problem) in [
            (" { ", 0, OPEN_BLOCK),
            (" // }", 0, OPEN_BLOCK),
            (" \"} ", 1, OPEN_TEXT),
            (" r#\"}\" ", 1, OPEN_TEXT),
            (" /* /* */ } ", 1, OPEN_COMMENT),
            (" unsafe { } }", 1, UNSAFE),
        ] {
            assert_eq!(block_end(text), Err((at, problem)), "{text}");
        }
        // The word is harmless in text, in a comment or inside another name.
        let text = " let s = \"unsafe\"; /* unsafe */ let unsafe_count = 1; ";
        assert_eq!(block_end(&format!("{text}}}")), Ok(text.len()));
    }

    #[test]
    fn each_kind_of_block_keeps_its_source_lines() {
        let source = "rust {
    fn double(n: u32) -> u32 {
        n * 2
    }
}
function twice(n: u32): u32 {
    rust { assert!(n < 100); }
    return rust(u32) {
        let text = \"}\";
        double(n)
    };
}
function main(): void {
    const n = rust { 1u32 + 1 };
    console.log(twice(n));
}
test(twice(rust(u32) { 2 }) === 4);";
        for source in [source.to_owned(), source.replace('\n', "\r\n")] {
            let code = translate(&source).unwrap();
            assert!(code.rust.starts_with("#![forbid(unsafe_code)]\n"));
            assert!(!code.rust.contains(['\0', '\r']));
            assert_eq!(code.lines.len(), code.rust.lines().count());
            assert!(code.interop.items);
            assert_eq!(code.interop.block_at, Some((1, 1)));
            for (index, line) in code.rust.lines().enumerate() {
                if line.trim_end() == "        double(n)" {
                    assert_eq!(code.lines[index], 10);
                }
                if line == "        n * 2" {
                    assert_eq!(code.lines[index], 3);
                }
            }
            for part in [
                "\n    fn double(n: u32) -> u32 {\n        n * 2\n    }\n",
                "    { let n = v_n.blasto_read();\n",
                "({ let blasto_rust: u32 = { let n = v_n.blasto_read();\n        let text",
                "blasto_rust_value({\n",
            ] {
                assert!(code.rust.contains(part), "{part}\n{}", code.rust);
            }
            assert!(crate::replay::require_expression_scope(&code).is_err());
        }
    }

    #[test]
    fn a_name_like_rust_keeps_its_ordinary_meaning() {
        let source = "function rust(n: u32): u32 { return n; }
            function main(): void {
                let rust = 1;
                rust += 1;
                if (rust > 1) { console.log(rust); }
                if (true) console.log(rust(3));
            }";
        let code = translate(source).unwrap();
        assert!(code.interop.block_at.is_none());
        assert!(!code.rust.contains("blasto_rust"));
        assert!(code.rust.contains("f_rust(3)"));
    }

    #[test]
    fn block_mistakes_point_to_the_source() {
        for (body, column, problem) in [
            ("rust { unsafe { } }", 8, "Rust blocks must be safe"),
            ("rust { if x { {", 7, "no closing `}`"),
            ("rust { \"} }", 8, "no closing quote"),
            ("rust(u32) { 1 }", 1, "a Rust block with a type"),
            ("const n = rust(u8[]) { x };", 18, "not an array"),
            ("const n = rust(double) { 1.0 };", 16, "unsupported type"),
            ("rust { \0 }", 8, "NUL"),
        ] {
            let source = format!("function main(): void {{\n{body}\n}}");
            let error = translate(&source).unwrap_err();
            assert!(error.message.contains(problem), "{body}: {}", error.message);
            assert_eq!((error.line, error.column), (2, column), "{body}");
        }
        let error = translate("rust(u32) { 1 }\nfunction main(): void {}").unwrap_err();
        assert!(error.message.contains("remove the type"));
    }

    #[test]
    fn imported_functions_become_checked_calls() {
        let code = slug("console.log(slugify(text), json.from_str(text));").unwrap();
        for part in [
            "use ::slug::slugify;\n",
            "use ::serde_json as json;\n",
            "// Cargo.toml: slug = \"0.1\"\n",
            "features = [\"preserve_order\"]",
            "blasto_std_require(\"rust:slug\", blasto_rust_reply(::slug::slugify(blasto_rust_argument(&(v_text.blasto_read())))))",
            "blasto_rust_reply(::serde_json::from_str(",
            "problem.starts_with(\"rust:\")",
        ] {
            assert!(code.rust.contains(part), "{part}\n{}", code.rust);
        }
        assert_eq!(code.rust.matches("trait BlastoRustReply").count(), 1);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        assert!(code.interop.needs_cargo() && code.stdlib.is_none());
        assert_eq!(code.interop.block_at, None);

        // A literal takes its number type from the Rust function.
        let code = slug("json.pick(5, -3, true);").unwrap();
        let call = "::serde_json::pick(5, - 3, blasto_rust_argument(&(true)))";
        assert!(code.rust.contains(call));
        assert!(code.rust.contains("let _ = ({"));
    }

    #[test]
    fn a_failed_call_uses_the_existing_guard_and_fallback() {
        let strict = "blasto_std_require(\"";
        let code = slug("console.log(slugify(text) ?? \"none\");").unwrap();
        assert!(code.rust.contains(".ok().unwrap_or_else(|| "));
        assert!(!code.rust.contains(strict));
        for (ty, typed) in [("", false), (": string", true)] {
            let code = slug(&format!(
                "if (const x{ty} = json.read(text)) {{ console.log(x); }} \
                 else (const reason) {{ console.log(reason); }}"
            ))
            .unwrap();
            assert!(code.rust.contains("Ok(v_x) =>"));
            assert!(code.rust.contains("Err(v_reason) =>"));
            assert_eq!(code.rust.contains("Result<String, String> = "), typed);
            assert!(!code.rust.contains(strict));
        }
    }

    #[test]
    fn import_mistakes_point_to_the_name_or_path() {
        for (import, column, problem) in [
            ("import * as s from \"rust:sl ug\"", 20, "name one Rust"),
            ("import { a } from \"rust:slug@x\"", 19, "a crate version"),
            ("import { Result } from \"rust:slug\"", 10, "already has"),
            ("import * as Math from \"rust:slug\"", 13, "already has"),
            ("import * as s from \"./s.blasto\"", 8, "only a rust: path"),
            ("import * from \"rust:slug\"", 8, "pkg:owner/repo@v1"),
            ("import * { a } from \"rust:slug\"", 8, "pkg:owner/repo@v1"),
        ] {
            let source = format!("{import};\nfunction main(): void {{}}");
            let error = project(&source, "").unwrap_err();
            assert_eq!(error.line(), Some(1), "{import}");
            assert!(error.message().contains(problem), "{}", error.message());
            let error = super::super::imports(&source).unwrap_err();
            assert_eq!(error.column, column, "{import}");
        }
        for path in ["rust:slug@1\\\"", "rust:slug\n[patch]"] {
            let source = format!("import {{ a }} from \"{path}\";\nfunction main(): void {{}}");
            assert!(project(&source, "").is_err());
        }
        let taken = "import { slugify } from \"rust:slug\";\n\
                     function slugify(): u8 { return 1; } function main(): void {}";
        let error = project(taken, "").unwrap_err();
        assert!(error.message().contains("imported from `rust:slug`"));
    }

    #[test]
    fn files_share_crates_but_not_imported_names() {
        let main = "import { page } from \"./page.blasto\";\n\
                    import { slugify } from \"rust:slug@0.1\";\n\
                    function main(): void { console.log(slugify(page())); }";
        let library = "export function page(): string { return slugify(\"Hot Tea\"); }";
        let error = project(main, library).unwrap_err();
        assert!(error.message().contains("slugify"));
        assert_eq!(error.file(), Some(Path::new("page.blasto")));

        let same = format!("import {{ slugify }} from \"rust:slug\";\n{library}");
        let code = project(main, &same).unwrap();
        assert_eq!(code.interop.crates.len(), 1);
        assert_eq!(code.rust.matches("use ::slug::slugify;").count(), 1);

        for (path, problem) in [
            ("rust:slug@0.2", "same version"),
            ("rust:other", "a different `slugify`"),
        ] {
            let library = format!("import {{ slugify }} from \"{path}\";\n{library}");
            let error = project(main, &library).unwrap_err();
            assert!(error.message().contains(problem), "{}", error.message());
            assert_eq!(error.line(), Some(1));
            assert_eq!(error.file(), Some(Path::new("page.blasto")));
        }
    }
}
