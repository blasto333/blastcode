//! Import the line-oriented 0.1 agreement format. Only validated identifiers,
//! typed literals and operators chosen here enter the generated Blasto.
use crate::case::quote;
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct Policy {
    pub name: String,
    pub purpose: String,
    pub facts: Vec<(String, String)>,
    pub options: Vec<(String, String)>,
    pub rules: Vec<Rule>,
}

#[derive(Debug)]
pub struct Rule {
    pub kind: String,
    pub name: String,
    pub expr: String,
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn identifier(s: &str) -> Result<&str, String> {
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) || !s.chars().all(word) {
        return Err("expected an ASCII identifier".into());
    }
    Ok(s)
}

fn split(s: &str) -> Result<(&str, &str), String> {
    s.split_once(char::is_whitespace)
        .map(|(first, rest)| (first, rest.trim_start()))
        .ok_or_else(|| "expected a declaration followed by a value".into())
}

pub fn parse(source: &str) -> Result<Policy, String> {
    if source.len() > 65_536 {
        return Err("policy exceeds 64 KiB".into());
    }
    let mut policy = Policy::default();
    let mut labels = HashSet::new();
    for (i, raw) in source.lines().enumerate() {
        // Python splitlines also treats these characters as line breaks.
        // A comment must never swallow a requirement during conversion.
        if raw.contains([
            '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
        ]) {
            return Err(format!("line {}: use LF or CRLF line endings", i + 1));
        }
        let line = raw.trim();
        if !line.is_empty() && !line.starts_with('#') {
            policy
                .declaration(line, &mut labels)
                .map_err(|e| format!("line {}: {e}", i + 1))?;
        }
    }
    if policy.name.is_empty() || policy.purpose.is_empty() {
        return Err("provide a policy name and quoted purpose".into());
    }
    if policy.options.is_empty() {
        return Err("declare at least one option field".into());
    }
    if !policy.rules.iter().any(|rule| rule.kind == "require") {
        return Err("declare at least one require rule".into());
    }
    Ok(policy)
}

impl Policy {
    fn declaration<'a>(
        &mut self,
        line: &'a str,
        labels: &mut HashSet<&'a str>,
    ) -> Result<(), String> {
        let (kind, rest) = split(line)?;
        if self.name.is_empty() {
            if kind != "policy" {
                return Err("start with 'policy Name'".into());
            }
            self.name = identifier(rest)?.into();
            return Ok(());
        }
        if kind == "purpose" {
            if !self.purpose.is_empty() {
                return Err("duplicate purpose".into());
            }
            self.purpose =
                serde_json::from_str::<String>(rest).map_err(|_| "expected a quoted purpose")?;
            if self.purpose.trim().is_empty() {
                return Err("purpose must not be empty".into());
            }
            return Ok(());
        }
        let (label, body) = rest
            .split_once(':')
            .ok_or("expected a name followed by ':'")?;
        let name = identifier(label.trim())?;
        let body = body.trim();
        if matches!(kind, "fact" | "option") {
            if !self.rules.is_empty() {
                return Err("declare fields before rules".into());
            }
            let fields = if kind == "fact" {
                &mut self.facts
            } else {
                &mut self.options
            };
            if fields.len() >= 16 {
                return Err(format!("at most 16 {kind} fields fit a Blasto interface"));
            }
            if fields.iter().any(|(key, _)| key == name) {
                return Err(format!("duplicate field {kind}.{name}"));
            }
            let ty = match body {
                "int" => "i64",
                "bool" => "boolean",
                "text" => "string",
                _ => return Err("expected int, bool or text".into()),
            };
            fields.push((name.into(), ty.into()));
            return Ok(());
        }
        if !labels.insert(name) {
            return Err(format!("duplicate rule {name}"));
        }
        let (kind, body, expected) = match kind {
            "require" | "allow" => (kind, body, "boolean"),
            "prefer" => match split(body)? {
                (order @ ("minimize" | "maximize"), value) => (order, value, "i64"),
                _ => return Err("prefer needs minimize or maximize".into()),
            },
            _ => return Err("expected fact, option, require, allow or prefer".into()),
        };
        let expr = expression(self, body, expected).map_err(|e| format!("{name}: {e}"))?;
        self.rules.push(Rule {
            kind: kind.into(),
            name: name.into(),
            expr,
        });
        Ok(())
    }
}

struct Expr {
    ty: String,
    code: String,
    depth: usize,
}

impl Expr {
    fn new(ty: &str, code: String, depth: usize) -> Result<Self, String> {
        // Chained comparisons can duplicate intermediate expressions.
        if depth > 32 || code.len() > 16_384 {
            return Err("expression is too complex".into());
        }
        Ok(Self {
            ty: ty.into(),
            code,
            depth,
        })
    }

    fn expect(&self, ty: &str) -> Result<(), String> {
        if self.ty == ty {
            Ok(())
        } else {
            Err(format!("expected {ty}, got {}", self.ty))
        }
    }
}

fn expression(policy: &Policy, source: &str, expected: &str) -> Result<String, String> {
    if source.len() > 4096 {
        return Err("expression exceeds 4096 bytes".into());
    }
    let mut parser = Parser {
        policy,
        rest: source,
        terms: 0,
    };
    let value = parser.expr(1, 1)?;
    if !parser.rest.is_empty() {
        return Err("unexpected text after expression".into());
    }
    value.expect(expected)?;
    Ok(value.code)
}

struct Parser<'a> {
    policy: &'a Policy,
    rest: &'a str,
    terms: usize,
}

// Lower precedence binds more loosely. Python's 'not' binds less tightly
// than a comparison, so 'not x == y' means '!(x === y)'.
const OPERATORS: &[(&str, u8, &str)] = &[
    ("or", 1, "||"),
    ("and", 2, "&&"),
    ("==", 4, "==="),
    ("!=", 4, "!=="),
    ("<=", 4, "<="),
    (">=", 4, ">="),
    ("<", 4, "<"),
    (">", 4, ">"),
    ("+", 5, "+"),
    ("-", 5, "-"),
    ("*", 6, "*"),
];

impl<'a> Parser<'a> {
    fn starts(&self, token: &str) -> bool {
        self.rest
            .strip_prefix(token)
            .is_some_and(|after| !token.ends_with(word) || !after.starts_with(word))
    }

    fn take(&mut self, token: &str) -> bool {
        if !self.starts(token) {
            return false;
        }
        self.rest = self.rest[token.len()..].trim_start();
        true
    }

    fn scan(&mut self, predicate: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest.trim_start_matches(predicate);
        let prefix = &self.rest[..self.rest.len() - rest.len()];
        self.rest = rest.trim_start();
        prefix
    }

    fn expr(&mut self, min: u8, depth: usize) -> Result<Expr, String> {
        self.terms += 1;
        if depth > 32 || self.terms > 128 {
            return Err("expression is too complex".into());
        }
        let mut lhs = self.atom(min, depth)?;
        // Comparisons are pure. Repeating the middle operand preserves both
        // its value and short-circuit behavior in a < b <= c.
        let mut previous = None::<Expr>;
        while let Some(&(token, level, op)) = OPERATORS
            .iter()
            .find(|(s, level, _)| *level >= min && self.starts(s))
        {
            self.take(token);
            let rhs = self.expr(level + 1, depth + 1)?;
            let height = lhs.depth.max(rhs.depth) + 1;
            if level == 4 {
                let left = previous.as_ref().unwrap_or(&lhs);
                if !matches!(op, "===" | "!==") {
                    left.expect("i64")?;
                }
                rhs.expect(&left.ty)?;
                let pair = format!("({} {op} {})", left.code, rhs.code);
                let test = if previous.is_some() {
                    format!("({} && {pair})", lhs.code)
                } else {
                    pair
                };
                lhs = Expr::new("boolean", test, height)?;
                previous = Some(rhs);
            } else {
                let ty = if level <= 2 { "boolean" } else { "i64" };
                lhs.expect(ty)?;
                rhs.expect(ty)?;
                lhs = Expr::new(ty, format!("({} {op} {})", lhs.code, rhs.code), height)?;
                previous = None;
            }
        }
        Ok(lhs)
    }

    fn atom(&mut self, min: u8, depth: usize) -> Result<Expr, String> {
        if self.take("(") {
            let inner = self.expr(1, depth + 1)?;
            if !self.take(")") {
                return Err("expected ')'".into());
            }
            return Ok(inner);
        }
        if min <= 3 && self.take("not") {
            let arg = self.expr(3, depth + 1)?;
            arg.expect("boolean")?;
            return Expr::new("boolean", format!("(!{})", arg.code), arg.depth + 1);
        }
        if self.take("True") {
            return Expr::new("boolean", "true".into(), 1);
        }
        if self.take("False") {
            return Expr::new("boolean", "false".into(), 1);
        }
        if let Some(delimiter @ ('"' | '\'')) = self.rest.chars().next() {
            return Expr::new("string", self.string(delimiter)?, 1);
        }
        let negative = self.take("-");
        let digits = self.scan(|c| c.is_ascii_digit());
        if !digits.is_empty() {
            // Parse the sign together with the digits to admit i64::MIN.
            if digits.starts_with('0') && digits.contains(|c: char| c != '0') {
                return Err("unexpected leading zero".into());
            }
            let sign = if negative { "-" } else { "" };
            let n = format!("{sign}{digits}")
                .parse::<i64>()
                .map_err(|_| "integer outside i64 range")?;
            return Expr::new("i64", format!("i64({n})"), 1);
        }
        if negative {
            let arg = self.expr(7, depth + 1)?;
            arg.expect("i64")?;
            return Expr::new("i64", format!("(-{})", arg.code), arg.depth + 1);
        }
        let (group, fields) = if self.take("fact") {
            ("facts", &self.policy.facts)
        } else if self.take("option") {
            ("choice", &self.policy.options)
        } else {
            return Err("expected a literal, fact.name, option.name or '('".into());
        };
        if !self.take(".") {
            return Err("expected a field after '.'".into());
        }
        let name = identifier(self.scan(word))?;
        let (_, ty) = fields
            .iter()
            .find(|(key, _)| key == name)
            .ok_or_else(|| format!("unknown field {name}"))?;
        Expr::new(ty, format!("{group}.{name}"), 1)
    }

    fn string(&mut self, delimiter: char) -> Result<String, String> {
        let mut chars = self.rest[1..].chars();
        let mut value = String::new();
        while let Some(c) = chars.next() {
            if c == delimiter {
                self.rest = chars.as_str().trim_start();
                return quote(&value);
            }
            value.push(if c == '\\' {
                match chars.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some(c @ ('\'' | '"' | '\\')) => c,
                    _ => return Err("unsupported string escape".into()),
                }
            } else {
                c
            });
        }
        Err("unterminated string".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELDS: &str = "policy Shop\npurpose \"Choose shipping\"\n\
        fact fragile: bool\nfact limit: int\noption cost: int\noption label: text\n";

    fn rule(body: &str) -> Result<Policy, String> {
        parse(&format!("{FIELDS}require valid: {body}"))
    }

    #[test]
    fn comments_cannot_hide_a_rule_after_a_nonstandard_separator() {
        for separator in [
            "\r", "\x0b", "\x0c", "\x1c", "\x1d", "\x1e", "\u{85}", "\u{2028}", "\u{2029}",
        ] {
            let source = format!("{FIELDS}require basic: True\n# note{separator}require protection: fact.fragile\nallow routine: True");
            assert!(parse(&source).unwrap_err().contains("line endings"));
            assert_eq!(
                parse(&source.replace(separator, "\r\n"))
                    .unwrap()
                    .rules
                    .len(),
                3
            );
        }
    }

    #[test]
    fn typed_branches_preserve_precedence_and_chained_comparisons() {
        let source = format!("{FIELDS}\
            require safe: not option.label == 'box' or fact.fragile and 0 < option.cost <= fact.limit\n\
            # Require approval for anything over ten.\n\
            allow small: option.cost <= 10\n\
            prefer cost: minimize option.cost + 2 * 3\n\
            prefer margin: maximize -(option.cost - fact.limit)");
        let p = parse(&source).unwrap();
        assert_eq!(p.facts[1], ("limit".into(), "i64".into()));
        assert_eq!(p.options[1], ("label".into(), "string".into()));
        assert_eq!(
            p.rules[0].expr,
            r#"((!(choice.label === "box")) || (facts.fragile && ((i64(0) < choice.cost) && (choice.cost <= facts.limit))))"#
        );
        assert_eq!(p.rules[1].kind, "allow");
        assert_eq!(p.rules[2].kind, "minimize");
        assert_eq!(p.rules[2].expr, "(choice.cost + (i64(2) * i64(3)))");
        assert_eq!(p.rules[3].kind, "maximize");
        assert_eq!(p.rules[3].expr, "(-(choice.cost - facts.limit))");
    }

    #[test]
    fn literal_bounds_and_escapes_are_checked_before_emission() {
        for n in [i64::MIN, i64::MAX] {
            let p = rule(&format!("option.cost == {n}")).unwrap();
            assert_eq!(p.rules[0].expr, format!("(choice.cost === i64({n}))"));
        }
        let p = rule(r#"option.label == 'Jo\'s "shop"\n${x}'"#).unwrap();
        assert_eq!(
            p.rules[0].expr,
            r#"(choice.label === "Jo's \"shop\"\n${x}")"#
        );
        assert!(rule("option.cost == -9223372036854775809").is_err());
        assert!(rule("option.cost == 9223372036854775808").is_err());
    }

    #[test]
    fn invalid_and_unreachable_expressions_fail_at_the_rule() {
        for expr in [
            "",
            "True or option.cost",
            "not 0",
            "1 == True",
            "True + True",
            "True < False",
            "1 == 1 == True",
            "'a' < 'b'",
            "fact.unknown",
            "option.label.trim()",
            "fact.fragile.__class__",
            "option['cost']",
            "option.cost <= 1; return true",
            "True // ignore",
            "True or input()",
            "option.cost = 1",
            "'unfinished",
            "1.0 == 1",
            "0b1 == 1",
            "3 / 2 == 1",
            "True or (not False",
            "TrueValue",
            "fact.fragile andTrue",
        ] {
            let err = rule(expr).unwrap_err();
            assert!(err.starts_with("line 7: valid:"), "{expr}: {err}");
        }
    }

    #[test]
    fn check_declarations_and_bound_parser_work() {
        for line in [
            "require valid: False",
            "option extra: int",
            "allow x: 1",
            "prefer x: minimize False",
            "prefer x: cost 1",
            "purpose \"again\"",
            "run shell()",
            "allow x);: True",
            "allow x: fact.unknown",
        ] {
            assert!(rule(&format!("True\n{line}")).is_err(), "{line}");
        }
        assert!(parse(&format!("{FIELDS}allow x: True")).is_err());
        assert!(parse(&format!("{FIELDS}option cost: int\nrequire x: True")).is_err());
        assert!(parse(&format!("{FIELDS}fact bad;: int\nrequire x: True")).is_err());
        assert!(rule(&format!("{}True", "not ".repeat(40))).is_err());
        assert!(rule(&format!("{}True", "True or ".repeat(256))).is_err());
        assert!(parse(&"#".repeat(65_537)).is_err());
    }
}
