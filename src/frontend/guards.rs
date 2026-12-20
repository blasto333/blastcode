//! Local bindings for the success and failure branches of a check.
use super::{conversion, ident_start, reserved, Parsed, Parser};

// Matching the result of a JSON read evaluates it once and keeps each
// binding local to its own arm. Other guards have no failure value.
pub(super) enum Condition {
    Plain(String),
    Json { read: String, binding: String },
}

impl Condition {
    pub(super) fn header(&self) -> String {
        match self {
            Self::Plain(test) => format!("if {test}"),
            Self::Json { read, binding } => format!("match {read} {{ Ok({binding}) =>"),
        }
    }

    pub(super) fn closing(&self) -> &'static str {
        match self {
            Self::Plain(_) => "}",
            Self::Json { .. } => "} }",
        }
    }
}

impl Parser<'_> {
    // Both forms of if bind a value only in the success arm. Keep every
    // argument and subscript on the enclosing expression's depth budget.
    pub(super) fn condition(&mut self, depth: usize) -> Parsed<Condition> {
        if !self.take("let") {
            return self.expression(depth).map(Condition::Plain);
        }
        let mut name = self.name()?;
        let modifier = if name == "mut" && self.rest.starts_with(ident_start) {
            name = self.name()?;
            "mut "
        } else {
            ""
        };
        let (read, json) = if self.take(":") {
            self.list_start(depth, true)?
        } else {
            if !modifier.is_empty() {
                return self.error("leave out `mut` when reading one item or converting a number");
            }
            self.expect("=")?;
            (self.guarded_value(depth)?, false)
        };
        self.handles_failure = true;
        let binding = format!("{modifier}v_{name}");
        Ok(if json {
            Condition::Json { read, binding }
        } else {
            Condition::Plain(format!("let Some({binding}) = {read}"))
        })
    }

    pub(super) fn fallback(&mut self, condition: &Condition) -> Parsed<String> {
        if !matches!(condition, Condition::Json { .. }) {
            if self.rest.starts_with('(') {
                return self.error("use `else (too_big)` only after `if let` with `json.decode`");
            }
            return Ok("else".to_owned());
        }
        if !self.take("(") {
            return Ok("Err(_) =>".to_owned());
        }
        let name = self.name()?;
        self.expect(")")?;
        if !self.rest.starts_with('{') {
            return self.error("start the failure block with `{` after the name");
        }
        Ok(format!("Err(v_{name}) =>"))
    }

    fn guarded_value(&mut self, depth: usize) -> Parsed<String> {
        if self.at_word("text.split") {
            return self.error("use `if let items: [str] = text.split(value, separator)`");
        }
        if self.at_word("json.decode") {
            return self
                .error("give the list a type, as in `if let items: [str] = json.decode(saved)`");
        }
        const EXPECTED: &str = "try `if let item = items[i]` or `if let count = u8(value)`";
        if !self.rest.starts_with(ident_start) {
            return self.error(EXPECTED);
        }
        let head = self.ident()?;
        if let Some(ty) = conversion(head) {
            let converted = self.integer_conversion(ty, depth)?;
            return Ok(format!("{converted}.ok()"));
        }
        if reserved(head) || !self.take("[") {
            return self.error(EXPECTED);
        }
        self.list_ops = true;
        let index = self.expression(depth)?;
        self.expect("]")?;
        let items = self.variable(head);
        Ok(format!("blasto_try_at({items}, {index})"))
    }
}

#[cfg(test)]
mod tests {
    use crate::frontend::{translate, translate_docs};

    #[test]
    fn guards_preserve_helper_calls_and_source_locations() {
        let program = translate_docs(
            r#"fn pick() -> u8 !pure {
    let items = [1, 2];
    if let item = items[position()] {
        if let count = u8(amount(item)) { count } else { 0 }
    } else { 0 }
}
fn main() { print(pick()) }"#,
        )
        .unwrap();
        assert!(program.handles_failure);
        assert_eq!(program.declarations[0].calls, ["position", "amount"]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.rust.matches("f_position(").count(), 1);
        assert_eq!(program.rust.matches("f_amount(").count(), 1);
    }

    #[test]
    fn json_guards_evaluate_once_and_bind_only_after_a_direct_json_read() {
        let program = translate_docs(
            r#"fn size() -> bool !pure {
    if let items: [str] = json.decode(load()) { false } else (large) { large }
}
fn main() {
    if false {} else if let mut items: [str] = json.decode(backup()) {}
    else (large) { print(large) }
}"#,
        )
        .unwrap();
        assert!(program.handles_failure);
        assert!(crate::replay::require_expression_scope(&program).is_err());
        assert_eq!(program.declarations[0].calls, ["load"]);
        assert_eq!(program.declarations[1].calls, ["backup"]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.rust.matches("f_load(").count(), 1);
        assert_eq!(program.rust.matches("f_backup(").count(), 1);

        for condition in [
            "true",
            "let x = items[0]",
            "let n = u8(0)",
            "try items.remove(0)",
            r#"let parts: [str] = text.split(s, ",")"#,
            r#"let xs: [str] = text.split(if let ys: [str] = json.decode(s) { s } else { s }, ",")"#,
            "let xs: [str] = json.decode(s) {} else if false",
        ] {
            let source = format!(
                "fn main(s: str) {{\nif {condition} {{}}\nelse (large) {{ print(large) }}\n}}"
            );
            let error = translate(&source).unwrap_err();
            assert_eq!(error.line, 3, "{condition}");
            assert!(error.message.contains("json.decode"), "{condition}");
        }
        for invalid in ["()", "(if)", "(a, b)", "(big: bool)", "(big) if true"] {
            let source = format!(
                "fn main(s: str) {{ if let xs: [str] = json.decode(s) {{}} else {invalid} {{}} }}"
            );
            assert!(translate(&source).is_err(), "{invalid}");
        }
    }

    #[test]
    fn nested_subscripts_and_conversions_share_the_depth_limit() {
        for operation in ["items[VALUE]", "u8(VALUE)"] {
            let mut input = "0".to_owned();
            for _ in 0..70 {
                let read = operation.replace("VALUE", &input);
                input = format!("if let x = {read} {{ x }} else {{ 0 }}");
            }
            let error = translate(&format!("fn main() {{ print({input}) }}")).unwrap_err();
            assert!(error.message.contains("expression too complex"));
        }
    }
}
