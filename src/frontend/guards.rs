//! Branch-local bindings for a checked operation.
use super::{expressions::Guard, rust_type, types::is_collection, Parsed, Parser, Place};

// Match the result of a JSON read or a library call once. The value and the
// failure reason live in separate arms. Other checks carry no failure value.
pub(super) enum Condition {
    Plain(String),
    Reason { read: String, binding: String },
}

impl Condition {
    pub(super) fn header(&self) -> String {
        match self {
            Self::Plain(test) => format!("if {test}"),
            Self::Reason { read, binding } => format!("match {read} {{ Ok({binding}) =>"),
        }
    }

    pub(super) fn closing(&self) -> &'static str {
        match self {
            Self::Plain(_) => "}",
            Self::Reason { .. } => "} }",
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
        let mut array = false;
        let (read, reason) = if self.take(":") {
            let ty = self.ty(Place::Value)?;
            let (item, list) = self.array_of(ty)?;
            // The binding owns a list, a map or a set, so it can change it.
            array = list || is_collection(&item);
            if list {
                self.expect("=")?;
                self.guarded_list(&item, depth)?
            } else {
                self.expect("=")?;
                if self.at_rust_call() || self.at_bytes_call() {
                    let (read, reason) = self.guarded_lookup(depth)?;
                    if reason {
                        // Let rustc compare the written type with the result.
                        let ty = rust_type(&item, true);
                        let typed = format!("let blasto_rust: Result<{ty}, String> = {read};");
                        (format!("({{ {typed} blasto_rust }})"), true)
                    } else {
                        (read, false)
                    }
                } else if item == "str" && self.at_std_call() {
                    self.guarded_lookup(depth)?
                } else {
                    (self.json_record(&item, depth, true)?, true)
                }
            }
        } else {
            self.expect("=")?;
            self.guarded_lookup(depth)?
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
        Ok(if reason {
            Condition::Reason { read, binding }
        } else {
            Condition::Plain(format!("let Some({binding}) = {read}"))
        })
    }

    // Only a call to an imported library function also gives a reason here.
    fn guarded_lookup(&mut self, depth: usize) -> Parsed<(String, bool)> {
        self.std_guard = false;
        let read = self.guarded_read(depth, Guard::Lookup)?;
        Ok((read, std::mem::take(&mut self.std_guard)))
    }

    pub(super) fn else_header(&mut self, condition: &Condition) -> Parsed<String> {
        if !matches!(condition, Condition::Reason { .. }) {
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
