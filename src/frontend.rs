//! Parser and safe Rust emitter for the initial Blastcode subset.
//! Only identifiers and unsigned decimal digits are copied from the input.
//! Helper functions cannot call main or print. Rust checks names and types.

#[derive(Debug)]
pub struct Diagnostic {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

type Parsed<T> = Result<T, Diagnostic>;

#[derive(Debug, Default)]
pub struct Translation {
    pub rust: String,
    /// One-based source line for each generated Rust line.
    pub lines: Vec<usize>,
}

impl Translation {
    fn emit(&mut self, line: usize, text: &str) {
        debug_assert!(!text.contains('\n'));
        self.rust.push_str(text);
        self.rust.push('\n');
        self.lines.push(line);
    }
}

pub fn translate(source: &str) -> Result<Translation, Diagnostic> {
    let mut parser = Parser {
        source,
        rest: source,
        newlines: source.match_indices('\n').map(|(pos, _)| pos).collect(),
        terms: 0,
        saw_main: false,
    };
    parser.skip();
    let mut output = Translation::default();
    output.emit(1, "#![forbid(unsafe_code)]");
    output.emit(
        1,
        "#![allow(dead_code, unused_variables, unused_parens, non_snake_case)]",
    );
    while !parser.rest.is_empty() {
        parser.function(&mut output)?;
    }
    if !parser.saw_main {
        return parser.error("missing entry point: fn main() { ... }");
    }
    Ok(output)
}

const INTEGERS: &[&str] = &["u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"];

fn conversion(name: &str) -> Option<&str> {
    let ty = name.strip_prefix("checked_").unwrap_or(name);
    INTEGERS.contains(&ty).then_some(ty)
}

fn ident_char(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

struct Parser<'a> {
    source: &'a str,
    rest: &'a str,
    newlines: Vec<usize>,
    terms: usize,
    saw_main: bool,
}

impl<'a> Parser<'a> {
    fn line(&self) -> usize {
        let offset = self.source.len() - self.rest.len();
        self.newlines.partition_point(|&newline| newline < offset) + 1
    }

    fn error<T>(&self, message: impl Into<String>) -> Parsed<T> {
        let line = self.line();
        let offset = self.source.len() - self.rest.len();
        let start = if line == 1 {
            0
        } else {
            self.newlines[line - 2] + 1
        };
        Err(Diagnostic {
            line,
            column: self.source[start..offset].chars().count() + 1,
            message: message.into(),
        })
    }

    fn skip(&mut self) {
        self.rest = self.rest.trim_start();
        while self.rest.starts_with("//") {
            self.rest = self.rest.trim_start_matches(|c| c != '\n').trim_start();
        }
    }

    // All keywords start with an ASCII letter. Match whole words only.
    fn take(&mut self, token: &str) -> bool {
        let Some(rest) = self.rest.strip_prefix(token) else {
            return false;
        };
        if token.starts_with(char::is_alphabetic) && rest.starts_with(ident_char) {
            return false;
        }
        self.rest = rest;
        self.skip();
        true
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        if self.take(token) {
            Ok(())
        } else {
            self.error(format!("expected `{token}`"))
        }
    }

    fn consume_while(&mut self, predicate: impl Fn(char) -> bool) -> &'a str {
        let start = self.rest;
        self.rest = start.trim_start_matches(predicate);
        let value = &start[..start.len() - self.rest.len()];
        self.skip();
        value
    }

    fn ident(&mut self) -> Parsed<&'a str> {
        if !self
            .rest
            .starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        {
            return self.error("expected an identifier");
        }
        Ok(self.consume_while(ident_char))
    }

    fn name(&mut self) -> Parsed<&'a str> {
        let start = self.rest;
        let name = self.ident()?;
        if matches!(name, "fn" | "let" | "print" | "main" | "str") || conversion(name).is_some() {
            self.rest = start;
            return self.error(format!("reserved name `{name}`"));
        }
        Ok(name)
    }

    fn ty(&mut self) -> Parsed<&'a str> {
        let start = self.rest;
        let name = self.ident()?;
        match name {
            "str" => Ok("&'static str"),
            _ if INTEGERS.contains(&name) => Ok(name),
            _ => {
                self.rest = start;
                self.error(format!("unsupported type `{name}`"))
            }
        }
    }

    fn function(&mut self, output: &mut Translation) -> Parsed<()> {
        let line = self.line();
        self.expect("fn")?;
        let main = self.take("main");
        if main {
            if self.saw_main {
                return self.error("duplicate main function");
            }
            self.saw_main = true;
            self.expect("(")?;
            self.expect(")")?;
            output.emit(line, "fn main() {");
        } else {
            let name = self.name()?;
            self.expect("(")?;
            let mut args = Vec::new();
            if !self.take(")") {
                loop {
                    let param = self.name()?;
                    self.expect(":")?;
                    let ty = self.ty()?;
                    args.push(format!("v_{param}: {ty}"));
                    if self.take(")") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            self.expect("->")?;
            let ty = self.ty()?;
            if self.take("!") {
                self.expect("pure")?;
            }
            output.emit(
                line,
                &format!("fn f_{name}({}) -> {ty} {{", args.join(", ")),
            );
        }
        self.expect("{")?;
        loop {
            self.terms = 0;
            let line = self.line();
            if self.take("let") {
                let var = self.name()?;
                self.expect("=")?;
                let value = self.expression(0)?;
                self.expect(";")?;
                output.emit(line, &format!("    let v_{var} = {value};"));
            } else if main {
                if self.rest.starts_with('}') {
                    break;
                }
                self.expect("print")?;
                self.expect("(")?;
                let value = self.expression(0)?;
                self.expect(")")?;
                output.emit(line, &format!("    println!(\"{{}}\", {value});"));
                if !self.take(";") {
                    break;
                }
            } else {
                let value = self.expression(0)?;
                output.emit(line, &format!("    {value}"));
                break;
            }
        }
        output.emit(self.line(), "}");
        self.expect("}")?;
        Ok(())
    }

    // The five operators have the same precedence and associativity in Rust.
    fn expression(&mut self, depth: usize) -> Parsed<String> {
        let mut result = self.atom(depth)?;
        while let Some(op @ ('+' | '-' | '*' | '/' | '%')) = self.rest.chars().next() {
            self.rest = &self.rest[1..];
            self.skip();
            result.push(' ');
            result.push(op);
            result.push(' ');
            result.push_str(&self.atom(depth)?);
        }
        Ok(result)
    }

    fn atom(&mut self, depth: usize) -> Parsed<String> {
        // Bound both parser recursion and the depth of a left-associative Rust expression.
        self.terms += 1;
        if depth > 64 || self.terms > 256 {
            return self.error("expression too complex; split it into let bindings");
        }
        if self.take("(") {
            let inner = self.expression(depth + 1)?;
            self.expect(")")?;
            return Ok(format!("({inner})"));
        }
        if self.take("-") {
            return Ok(format!("- {}", self.atom(depth + 1)?));
        }
        if self.rest.starts_with('"') {
            return self.string();
        }
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok(self.consume_while(|c| c.is_ascii_digit()).to_owned());
        }
        if self.rest.starts_with('?') {
            return self.error("unresolved expression hole");
        }
        let start = self.rest;
        let name = self.ident()?;
        if let Some(ty) = conversion(name) {
            self.expect("(")?;
            let mut value = self.expression(depth + 1)?;
            self.expect(")")?;
            // Avoid rustc defaulting a large literal in a generic conversion to i32.
            if value
                .trim_start_matches("- ")
                .bytes()
                .all(|b| b.is_ascii_digit())
            {
                value.push_str("i128");
            }
            return Ok(format!(
                "std::convert::TryInto::<{ty}>::try_into({value}).expect(\"integer out of range for {ty}\")"
            ));
        }
        if matches!(name, "main" | "print" | "fn" | "let" | "str") {
            self.rest = start;
            return self.error(format!("`{name}` cannot be used in an expression"));
        }
        if !self.take("(") {
            return Ok(format!("v_{name}"));
        }
        let mut args = Vec::new();
        if !self.take(")") {
            loop {
                args.push(self.expression(depth + 1)?);
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        Ok(format!("f_{name}({})", args.join(", ")))
    }

    fn string(&mut self) -> Parsed<String> {
        self.rest = &self.rest[1..];
        let mut value = String::new();
        while let Some(ch) = self.rest.chars().next() {
            match ch {
                '"' => {
                    self.rest = &self.rest[1..];
                    self.skip();
                    // Rust's string Debug rendering quotes and escapes the decoded data.
                    return Ok(format!("{value:?}"));
                }
                '\\' => {
                    let escape = match self.rest.as_bytes().get(1) {
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        _ => return self.error("unsupported string escape"),
                    };
                    value.push(escape);
                    self.rest = &self.rest[2..];
                }
                '\n' | '\r' => return self.error("unterminated string"),
                c => {
                    value.push(c);
                    self.rest = &self.rest[c.len_utf8()..];
                }
            }
        }
        self.error("unterminated string")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_cover_multiline_and_multiple_statements() {
        let program = translate(
            "// test\r\nfn area(a:u64,b:u64)->u64 !pure {\n  a * b\n}\n\nfn main() {\n  let n = area(2,\n    3); print(n)\n}"
        ).unwrap();
        assert_eq!(program.lines, [1, 1, 2, 3, 4, 6, 7, 8, 9]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert!(program.rust.contains("let v_n = f_area(2, 3);"));
    }

    #[test]
    fn strings_stay_literal_and_do_not_break_line_mapping() {
        let program =
            translate(r#"fn main(){ print("{}\n\"); panic!(\"oops\");// Ω \\") }"#).unwrap();
        assert!(program
            .rust
            .contains(r#"println!("{}", "{}\n\"); panic!(\"oops\");// Ω \\");"#));
        assert_eq!(program.rust.lines().count(), program.lines.len());
    }

    #[test]
    fn identifiers_are_scoped_and_keywords_are_whole_words() {
        let program = translate(
            "fn mainly(unsafe:str)->str { unsafe } fn main(){ let letdown = mainly(\"yes\"); print(letdown) }"
        ).unwrap();
        assert!(program.rust.contains("fn f_mainly(v_unsafe: &'static str)"));
        assert!(program.rust.contains("v_letdown"));
    }

    #[test]
    fn rejects_invalid_programs() {
        for source in [
            "fn helper()->u8 {1}",
            "fn main(){} fn main(){}",
            "fn main(){print(std::process::exit(1))}",
            "fn main(){print(1); unsafe{} }",
            "fn main(){print(1) print(2)}",
            "fn main(){let n = 1}",
            "fn main(){print(\"unterminated)}",
            "fn main(){print(1)} // comment\n#[test]",
            "fn main(){print(?body)}",
            "fn f()->u32 !pure {print(4)} fn main(){}",
            "fn f()->u32 {main()} fn main(){}",
            "fn f()->u128 {0} fn main(){}",
        ] {
            assert!(translate(source).is_err(), "{source}");
        }
    }

    #[test]
    fn diagnostics_count_characters() {
        let err = translate("fn main(){\n  print(\"ü\\q\")\n}").unwrap_err();
        assert_eq!((err.line, err.column), (2, 11));
        assert_eq!(err.message, "unsupported string escape");
    }

    #[test]
    fn rejects_deep_and_long_expressions() {
        for expr in ["(".repeat(10000), "-".repeat(10000), "0+".repeat(10000)] {
            let err = translate(&format!("fn main(){{print({expr}0)}}")).unwrap_err();
            assert!(err.message.contains("too complex"));
        }
    }
}
