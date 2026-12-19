//! Typed local lists. Only the owner has access to the three update statements.
use super::{rust_type, Parsed, Parser, Translation};

impl Parser<'_> {
    // The caller has consumed let mut NAME and a colon. List types are local
    // to this syntax: no new parameter, field or return types are introduced.
    pub(super) fn growable_list(&mut self) -> Parsed<String> {
        let list = self.list_start(0, false)?;
        self.expect(";")?;
        Ok(list)
    }

    // Both expression and statement conditions bind the decoded list only
    // inside the success arm. Keep nested inputs on the same expression budget.
    pub(super) fn condition(&mut self, depth: usize) -> Parsed<String> {
        if !self.take("let") {
            return self.expression(depth);
        }
        let mut name = self.name()?;
        let modifier = if name == "mut" && self.rest.starts_with(super::ident_start) {
            name = self.name()?;
            "mut "
        } else {
            ""
        };
        self.expect(":")?;
        let list = self.list_start(depth, true)?;
        self.handles_failure = true;
        Ok(format!("let Some({modifier}v_{name}) = {list}"))
    }

    fn list_start(&mut self, depth: usize, guarded: bool) -> Parsed<String> {
        self.expect("[")?;
        let item = self.ty(true)?;
        self.expect("]")?;
        self.expect("=")?;
        self.needs_text = true;
        let ty = rust_type(item, true);
        if self.take("json.decode") {
            self.decodes_json = true;
            self.expect("(")?;
            let text = self.expression(depth)?;
            self.expect(")")?;
            let read = if guarded {
                "blasto_try_decode"
            } else {
                "blasto_json_decode"
            };
            Ok(format!("{read}::<{ty}>({text})"))
        } else if guarded {
            self.error("use json.decode(saved) after an if let list declaration")
        } else if self.take("[") && self.take("]") {
            Ok(format!("BlastoList::<{ty}>::new()"))
        } else {
            self.error("start a growable list with [] or json.decode(saved)")
        }
    }

    pub(super) fn list_update(
        &mut self,
        output: &mut Translation,
        indent: &str,
        can_return: bool,
    ) -> Parsed<bool> {
        let mut probe = self.look_ahead();
        let Ok(name) = probe.name() else {
            return Ok(false);
        };
        if !probe.rest.starts_with('.') {
            return Ok(false);
        }
        let Ok(path) = probe.qualified_helper(name) else {
            return Ok(false);
        };
        let method = &path[name.len() + 1..];
        if !matches!(method, "push" | "set" | "remove") || !probe.rest.starts_with('(') {
            return Ok(false);
        }
        // A result like menu.push(x) can still call a namespaced helper.
        // Only a statement with a semicolon selects the list operation.
        if can_return {
            let mut result = self.look_ahead();
            if result.primary(0).is_ok() && !result.rest.starts_with(';') {
                return Ok(false);
            }
        }
        let line = self.line();
        self.expect(path)?;
        self.expect("(")?;
        let mut arguments = self.expression(0)?;
        if method == "set" {
            self.expect(",")?;
            arguments.push_str(", ");
            arguments.push_str(&self.expression(0)?);
        }
        self.expect(")")?;
        self.expect(";")?;
        output.has_mutation = true;
        output.emit(
            line,
            &format!("{indent}v_{name}.blasto_{method}({arguments});"),
        );
        Ok(true)
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod reader_limits {
    // Direct calls avoid OS-specific command line limits on large arguments.
    include!("../lists.rs.template");
    include!("../decode.rs.template");

    #[test]
    fn input_limit_counts_all_utf8_bytes() {
        let value = "é".repeat((1024 * 1024 - 4) / 2);
        let input = format!(r#"["{value}"]"#);
        let list = blasto_json_decode::<String>(input.clone());
        assert_eq!(list[0], value);
        assert_eq!(
            blasto_try_decode::<String>(input.clone()).unwrap()[0],
            value
        );
        assert!(blasto_try_decode::<String>(input.clone() + " ").is_none());
        assert!(std::panic::catch_unwind(|| blasto_json_decode::<String>(input + " ")).is_err());
    }

    #[test]
    fn nested_arrays_do_not_recurse() {
        let text = "[".repeat(100_000);
        assert!(blasto_try_decode::<u32>(text).is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_docs};

    #[test]
    fn updates_track_the_arguments_but_are_not_calls_to_user_code() {
        let program = translate_docs(
            r#"fn shop.add(n: u32) -> u32 !pure { n + 1 }
fn shop.push(n: u32) -> u32 !pure { n }
fn basket() -> u32 !pure {
    let mut shop: [u32] = [];
    shop.push(shop.add(1));
    shop.set(0, shop[0]);
    shop.push(4);
    shop.remove(1);
    shop.push(shop[0])
}
fn main() { print(basket()) }"#,
        )
        .unwrap();
        assert!(program.has_mutation);
        assert_eq!(program.declarations[2].calls, ["shop.add", "shop.push"]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
    }

    #[test]
    fn recovery_is_visible_to_agents_and_outside_repair_scope() {
        let program = translate_docs(
            r#"fn load() -> str !pure { "[]" }
fn count() -> u32 !pure {
    if let items: [str] = json.decode(load()) { len(items) } else { 0 }
}
fn main() { print(count()) }"#,
        )
        .unwrap();
        assert!(program.handles_failure);
        assert_eq!(
            program.declarations[1]
                .calls
                .iter()
                .filter(|call| *call == "load")
                .count(),
            1
        );
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert!(crate::replay::require_expression_scope(&program).is_err());

        let exit = translate(r#"fn main() { fail("Check the list."); }"#).unwrap();
        assert!(crate::replay::require_expression_scope(&exit).is_err());
        let helper =
            translate("fn fail(n: u32) -> u32 { n } fn main() { print(fail(5)) }").unwrap();
        assert!(!helper.handles_failure);
    }

    #[test]
    fn guarded_reads_keep_the_expression_depth_limit() {
        let mut input = r#""[]""#.to_owned();
        for _ in 0..70 {
            input = format!(r#"if let x: [str] = json.decode({input}) {{ "[]" }} else {{ "[]" }}"#);
        }
        let error = translate(&format!("fn main() {{ print({input}) }}")).unwrap_err();
        assert!(error.message.contains("expression too complex"));
    }

    #[test]
    fn invalid_list_declarations_and_updates_are_rejected() {
        for body in [
            "let cart: [str] = [];",
            "let mut cart: [str] = [\"Milk\"];",
            "let mut cart: [[str]] = [];",
            "let mut cart: [Missing] = [];",
            "let mut cart: [str] = []; cart.push();",
            "let mut cart: [str] = []; cart.set(0);",
            "let mut cart: [str] = []; cart.remove(0, 1);",
            "let mut cart: [str] = []; cart.push(\"Milk\")",
        ] {
            assert!(
                translate(&format!("fn main() {{ {body} }}")).is_err(),
                "{body}"
            );
        }
    }
}
