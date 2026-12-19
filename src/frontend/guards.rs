//! Local bindings that exist only when an operation succeeds.
use super::{conversion, ident_start, reserved, Parsed, Parser};

impl Parser<'_> {
    // Both forms of if bind a value only in the success arm. Keep every
    // argument and subscript on the enclosing expression's depth budget.
    pub(super) fn condition(&mut self, depth: usize) -> Parsed<String> {
        if !self.take("let") {
            return self.expression(depth);
        }
        let mut name = self.name()?;
        let modifier = if name == "mut" && self.rest.starts_with(ident_start) {
            name = self.name()?;
            "mut "
        } else {
            ""
        };
        let read = if self.take(":") {
            self.list_start(depth, true)?
        } else {
            if !modifier.is_empty() {
                return self.error("leave out `mut` when reading one item or converting a number");
            }
            self.expect("=")?;
            self.guarded_value(depth)?
        };
        self.handles_failure = true;
        Ok(format!("let Some({modifier}v_{name}) = {read}"))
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
