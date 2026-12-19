//! Translate one integer function without starting PHP or running source code.
use std::collections::HashSet;

type Parsed<T> = Result<T, String>;

pub fn convert(source: &str) -> Result<String, String> {
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    // A PHP closing tag ends even a // comment and can start literal output.
    if let Some((before, _)) = source.split_once("?>") {
        let line = before.matches('\n').count() + 1;
        return Err(format!("PHP line {line}: closing tags are unsupported"));
    }
    let mut parser = Parser {
        rest: &source,
        params: HashSet::new(),
        terms: 0,
    };
    parser.function().map_err(|message| {
        let line = source[..source.len() - parser.rest.len()]
            .matches('\n')
            .count()
            + 1;
        format!("PHP line {line}: {message}")
    })
}

struct Parser<'a> {
    rest: &'a str,
    params: HashSet<&'a str>,
    terms: usize,
}

fn name_char(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        loop {
            self.rest = self.rest.trim_start_matches([' ', '\t', '\n']);
            if !self.rest.starts_with("//") {
                break;
            }
            self.rest = self.rest.trim_start_matches(|c| c != '\n');
        }
    }

    fn take(&mut self, token: &str) -> bool {
        self.skip();
        let Some(tail) = self.rest.strip_prefix(token) else {
            return false;
        };
        if token.ends_with(name_char) && tail.starts_with(name_char) {
            return false;
        }
        self.rest = tail;
        true
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        if self.take(token) {
            Ok(())
        } else {
            Err(format!("unsupported syntax, expected `{token}`"))
        }
    }

    // Read immediately after '$' so whitespace cannot splice a variable name.
    fn name(&mut self) -> Parsed<&'a str> {
        if !self
            .rest
            .starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
        {
            return Err("expected a simple ASCII identifier".into());
        }
        let tail = self.rest.trim_start_matches(name_char);
        let name = &self.rest[..self.rest.len() - tail.len()];
        let ty = name.strip_prefix("checked_").unwrap_or(name);
        if matches!(
            name,
            "fn" | "let" | "str" | "print" | "main" | "bool" | "if" | "else" | "true" | "false"
        ) || matches!(
            ty,
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64"
        ) {
            return Err(format!("rename `{name}`, reserved by Blasto"));
        }
        self.rest = tail;
        Ok(name)
    }

    fn function(&mut self) -> Parsed<String> {
        if let Some(tail) = self.rest.strip_prefix("<?php") {
            if !tail.starts_with([' ', '\n', '\t']) {
                return Err("expected whitespace after `<?php`".into());
            }
            self.rest = tail;
        }
        if self.take("declare") {
            for token in ["(", "strict_types", "=", "1", ")", ";"] {
                self.expect(token)?;
            }
        }
        self.expect("function")?;
        self.skip();
        let name = self.name()?;
        self.expect("(")?;
        let mut args = Vec::new();
        if !self.take(")") {
            loop {
                self.expect("int")?;
                self.expect("$")?;
                let arg = self.name()?;
                if matches!(
                    arg,
                    "this"
                        | "GLOBALS"
                        | "_GET"
                        | "_POST"
                        | "_COOKIE"
                        | "_FILES"
                        | "_SESSION"
                        | "_REQUEST"
                        | "_SERVER"
                        | "_ENV"
                ) {
                    return Err(format!("special PHP variable `${arg}` is unsupported"));
                }
                if !self.params.insert(arg) {
                    return Err(format!("duplicate parameter `${arg}`"));
                }
                args.push(format!("{arg}: i64"));
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        for token in [":", "int", "{", "return"] {
            self.expect(token)?;
        }
        let body = self.expression(0)?;
        self.expect(";")?;
        self.expect("}")?;
        self.skip();
        if !self.rest.is_empty() {
            return Err("unexpected content after the function, import one function only".into());
        }
        let args = args.join(", ");
        Ok(format!(
            "fn {name}({args}) -> i64 !pure {{\n    {body}\n}}\n\nfn main() {{}}\n"
        ))
    }

    // Both languages give * higher precedence than + and -. Keep their order
    // and explicit parentheses, and group each lowered intdiv call as one atom.
    fn expression(&mut self, depth: usize) -> Parsed<String> {
        let mut text = self.atom(depth)?;
        loop {
            self.skip();
            if self.rest.starts_with('/') {
                return Err("PHP / can produce a float, use intdiv for integer division".into());
            }
            let Some(op @ ('+' | '-' | '*')) = self.rest.chars().next() else {
                return Ok(text);
            };
            self.rest = &self.rest[1..];
            if self.rest.starts_with(op) {
                return Err(format!("unsupported PHP operator `{op}{op}`"));
            }
            text.push_str(&format!(" {op} {}", self.atom(depth)?));
        }
    }

    fn atom(&mut self, depth: usize) -> Parsed<String> {
        self.skip();
        self.terms += 1;
        if depth > 64 || self.terms > 256 {
            return Err("expression exceeds Blasto nesting or size limits".into());
        }
        if self.take("$") {
            let name = self.name()?;
            if !self.params.contains(name) {
                return Err(format!("undeclared parameter `${name}`"));
            }
            return Ok(name.into());
        }
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            let tail = self.rest.trim_start_matches(|c: char| c.is_ascii_digit());
            let digits = &self.rest[..self.rest.len() - tail.len()];
            if digits.len() > 1 && digits.starts_with('0') {
                return Err("leading zeros can denote octal, use decimal integers".into());
            }
            if digits.parse::<i64>().is_err() {
                return Err("integer literal exceeds signed 64-bit range".into());
            }
            self.rest = tail;
            return Ok(digits.into());
        }
        if self.take("(") {
            let inner = self.expression(depth + 1)?;
            self.expect(")")?;
            return Ok(format!("({inner})"));
        }
        if self.rest.starts_with("--") || self.rest.starts_with("++") {
            return Err("increment and decrement are unsupported".into());
        }
        if self.take("-") {
            return Ok(format!("-{}", self.atom(depth + 1)?));
        }
        if self.take("+") {
            return self.atom(depth + 1);
        }
        if self.take("intdiv") {
            self.expect("(")?;
            self.terms += 2; // Account for the generated argument parentheses.
            let left = self.expression(depth + 2)?;
            self.expect(",")?;
            let right = self.expression(depth + 2)?;
            self.expect(")")?;
            return Ok(format!("(({left}) / ({right}))"));
        }
        Err("expected a parameter, decimal integer, parentheses or intdiv".into())
    }
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn translates_the_isolated_pricing_function() {
        let php = include_str!("../examples/migration/typed.php");
        assert_eq!(
            convert(php).unwrap(),
            "fn due(cents: i64, pct: i64) -> i64 !pure {\n    ((cents * (100 - pct)) / (100))\n}\n\nfn main() {}\n"
        );
    }

    #[test]
    fn preserves_division_grouping_and_unary_minus() {
        let php = "function f(int $n): int { return 3 * intdiv(-$n + 1, 2 * 4) - 5; }";
        assert!(convert(php)
            .unwrap()
            .contains("3 * ((-n + 1) / (2 * 4)) - 5"));
        assert!(convert("function f():int{return // comment\n+42;}").is_ok());
    }

    #[test]
    fn rejects_dynamic_operations_and_ambiguous_numbers() {
        for expr in [
            "$$x",
            "$missing",
            "strlen($x)",
            "$x()",
            "1 / 2",
            "1.5",
            "1e3",
            "010",
            "0xf",
            "9223372036854775808",
            "$x++",
            "--$x",
            "$x--1",
            "$x ** 2",
            "intdiv($x)",
            "$x; echo 1",
            "$x + 1; return 2",
            "1 // ?>output",
        ] {
            let php = format!("<?php\r\nfunction f(int $x): int {{\r\nreturn {expr};\r\n}}");
            let err = convert(&php).expect_err(expr);
            assert!(err.starts_with("PHP line 3:"), "{expr}: {err}");
        }
    }

    #[test]
    fn consumes_the_whole_file() {
        for php in [
            "function main():int{return 1;}",
            "function f(int $bool):int{return $bool;}",
            "function f(int $_GET):int{return $_GET;}",
            "function f(int $x,int $x):int{return $x;}",
            "function f(int $ x):int{return $x;}",
            "function f(float $x):int{return 1;}",
            "function f():int{$x=1;return $x;}",
            "function f():int{return 1;} function g():int{return 2;}",
            "function f():int{return 1;} echo 2;",
            "declare(strict_types=0);function f():int{return 1;}",
            "functionf():int{return 1;}",
        ] {
            assert!(convert(php).is_err(), "{php}");
        }
        let deep = "(".repeat(10000);
        assert!(convert(&format!("function f():int{{return {deep}")).is_err());
    }
}
