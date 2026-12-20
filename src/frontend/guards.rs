//! Branch-local bindings for a checked operation.
use super::{conversion, ident_start, reserved, Parsed, Parser};

// Match the result of a JSON read once. The array and the failure reason
// live in separate arms. Other checks carry no failure value.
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
    // A successful read binds the item only inside the if block. Missing
    // values do not become zero, false or empty strings.
    pub(super) fn condition(&mut self, depth: usize) -> Parsed<Condition> {
        let mutable = self.take("let");
        if !mutable && !self.take("const") {
            return self.expression(depth).map(Condition::Plain);
        }
        let name = self.name()?;
        let array = self.take(":");
        let (read, json) = if array {
            let item = self.ty(true)?;
            self.expect("[")?;
            self.expect("]")?;
            self.expect("=")?;
            self.guarded_list(item, depth)?
        } else {
            self.expect("=")?;
            (self.guarded_value(depth)?, false)
        };
        self.bindings.push(name);
        self.handles_failure = true;
        let modifier = if mutable {
            "mut "
        } else if array {
            "ref mut "
        } else {
            ""
        };
        let binding = format!("{modifier}v_{name}");
        Ok(if json {
            Condition::Json { read, binding }
        } else {
            Condition::Plain(format!("let Some({binding}) = {read}"))
        })
    }

    pub(super) fn else_header(&mut self, condition: &Condition) -> Parsed<String> {
        if !matches!(condition, Condition::Json { .. }) {
            if self.rest.starts_with('(') {
                return self.error("use `else (const tooBig)` only after a guarded JSON.parse");
            }
            return Ok("else".to_owned());
        }
        if !self.take("(") {
            return Ok("Err(_) =>".to_owned());
        }
        self.expect("const")?;
        let name = self.name()?;
        self.expect(")")?;
        if !self.rest.starts_with('{') {
            return self.error("start the failure block with `{` after the name");
        }
        self.bindings.push(name);
        Ok(format!("Err(v_{name}) =>"))
    }

    fn guarded_value(&mut self, depth: usize) -> Parsed<String> {
        if self.at_word("JSON.parse") {
            return self.error(
                "give the array a type, as in `if (const items: string[] = JSON.parse(saved))`",
            );
        }
        const EXPECTED: &str = "try `if (const item = items[i])` or `if (const count = u8(value))`";
        if !self.rest.starts_with(ident_start) {
            return self.error(EXPECTED);
        }
        let head = self.ident()?;
        if let Some(ty) = conversion(head) {
            let converted = self.integer_conversion(ty, depth)?;
            return Ok(format!("{converted}.ok()"));
        }
        if !reserved(head) && self.take(".") {
            self.expect("charAt")?;
            self.expect("(")?;
            let index = self.expression(depth)?;
            self.expect(")")?;
            self.needs_text = true;
            return Ok(format!("blasto_char_at(&v_{head}, {index})"));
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
            r#"function pick(): u8 {
    const items = [1, 2];
    if (const item = items[position()]) {
        if (const count = u8(amount(item))) { return count; } else { return 0; }
    } else { return 0; }
}
function main(): void { console.log(pick()); }"#,
        )
        .unwrap();
        assert!(program.handles_failure);
        assert_eq!(program.declarations[0].calls, ["position", "amount"]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.rust.matches("f_position(").count(), 1);
        assert_eq!(program.rust.matches("f_amount(").count(), 1);
    }

    #[test]
    fn only_json_guards_bind_a_reason_and_evaluate_the_read_once() {
        let program = translate_docs(
            r#"function size(): boolean {
    if (const items: string[] = JSON.parse(load())) { return false; }
    else (const large) { return large; }
}
function main(): void {
    if (false) {} else if (let items: string[] = JSON.parse(backup())) {}
    else (const large) { console.log(large); }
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
        assert_eq!(program.rust.matches("blasto_try_decode::<").count(), 2);

        for condition in [
            "true",
            "const x = items[0]",
            "const n = u8(0)",
            "const c = s.charAt(0)",
            "items.tryRemove(0)",
            r#"const parts: string[] = s.split(",")"#,
            r#"const xs: string[] = s.trim().split(",")"#,
            "const xs: string[] = JSON.parse(s)) {} else if (false",
        ] {
            let source = format!(
                "function main(s: string): void {{ const items: string[] = JSON.parse(s);\nif ({condition}) {{}}\nelse (const large) {{ console.log(large); }}\n}}"
            );
            let error = translate(&source).unwrap_err();
            assert_eq!(error.line, 3, "{condition}");
            assert!(error.message.contains("JSON.parse"), "{condition}");
        }
        for invalid in [
            "()",
            "(big)",
            "(let big)",
            "(const if)",
            "(const a, b)",
            "(const big: boolean)",
            "(const big) if (true)",
        ] {
            let source = format!(
                "function main(s: string): void {{ if (const xs: string[] = JSON.parse(s)) {{}} else {invalid} {{}} }}"
            );
            assert!(translate(&source).is_err(), "{invalid}");
        }
    }

    #[test]
    fn nested_subscripts_and_conversions_share_the_depth_limit() {
        for operation in ["items[VALUE]", "u8(VALUE)"] {
            let mut input = "0".to_owned();
            for _ in 0..70 {
                input = operation.replace("VALUE", &input);
            }
            let error = translate(&format!(
                "function main(): void {{ if (const x = {input}) {{}} else {{}} }}"
            ))
            .unwrap_err();
            assert!(error.message.contains("expression too complex"));
        }
    }
}
