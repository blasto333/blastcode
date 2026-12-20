//! Local bindings that exist only when an operation succeeds.
use super::{conversion, ident_start, reserved, Parsed, Parser};

impl Parser<'_> {
    // A successful read binds the item only inside the if block. Missing
    // values do not become zero, false or empty strings.
    pub(super) fn condition(&mut self, depth: usize) -> Parsed<String> {
        let mutable = self.take("let");
        if !mutable && !self.take("const") {
            return self.expression(depth);
        }
        let name = self.name()?;
        let array = self.take(":");
        let read = if array {
            let item = self.ty(true)?;
            self.expect("[")?;
            self.expect("]")?;
            self.expect("=")?;
            self.guarded_list(item, depth)?
        } else {
            self.expect("=")?;
            self.guarded_value(depth)?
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
        Ok(format!("let Some({modifier}v_{name}) = {read}"))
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
