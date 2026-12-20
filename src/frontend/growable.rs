//! Typed local lists. Only the owner has access to the three update statements.
use super::{ident_start, rust_type, Parsed, Parser, Translation};

impl Parser<'_> {
    // The caller has consumed let mut NAME and a colon. Only this local
    // binding owns the list and can change it.
    pub(super) fn growable_list(&mut self) -> Parsed<String> {
        let (list, _) = self.list_start(0, false)?;
        self.expect(";")?;
        Ok(list)
    }

    // The second value identifies the outer read. Its arguments can contain
    // other reads, so the program-wide decodes_json flag cannot tell us this.
    pub(super) fn list_start(&mut self, depth: usize, guarded: bool) -> Parsed<(String, bool)> {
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
            Ok((format!("{read}::<{ty}>({text})"), true))
        } else if self.take("text.split") {
            if item != "str" {
                return self.error("use [str] for the parts returned by text.split");
            }
            self.expect("(")?;
            let text = self.expression(depth)?;
            self.expect(",")?;
            let separator = self.expression(depth)?;
            self.expect(")")?;
            let split = format!("blasto_text_split({text}, {separator})");
            let value = if guarded {
                format!("{split}.ok()")
            } else {
                format!("blasto_require({split})")
            };
            Ok((value, false))
        } else if guarded {
            self.error("use json.decode(saved) or text.split(value, separator) after an if let list declaration")
        } else if self.take("[") && self.take("]") {
            Ok((format!("BlastoList::<{ty}>::new()"), false))
        } else {
            self.error(
                "start a growable list with [], json.decode(saved) or text.split(value, separator)",
            )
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
        let arguments = self.update_arguments(name, method)?;
        self.expect(";")?;
        output.has_mutation = true;
        output.emit(
            line,
            &format!("{indent}v_{name}.blasto_{method}({arguments});"),
        );
        Ok(true)
    }

    // Limit writes to statements. An ordinary variable or helper named
    // try remains valid, including in an if condition.
    pub(super) fn starts_guarded_update(&self) -> bool {
        let mut probe = self.look_ahead();
        probe.take("try") && probe.rest.starts_with(ident_start)
    }

    pub(super) fn guarded_update(&mut self) -> Parsed<String> {
        self.expect("try")?;
        let name = self.name()?;
        let path = self.qualified_helper(name)?;
        let method = &path[name.len() + 1..];
        if !matches!(method, "push" | "set" | "remove") {
            return self.error("use `if try` with a list's push, set or remove operation");
        }
        let arguments = self.update_arguments(name, method)?;
        self.handles_failure = true;
        Ok(format!("v_{name}.try_{method}({arguments}).is_ok()"))
    }

    fn update_arguments(&mut self, name: &str, method: &str) -> Parsed<String> {
        let usage = || match method {
            "push" => format!("use `{name}.push(value)` to add one item"),
            "set" => format!("use `{name}.set(index, value)` to replace one item"),
            "remove" => format!("use `{name}.remove(index)` to remove one item"),
            _ => unreachable!(),
        };
        self.expect("(")?;
        // Only diagnose argument boundaries here. Keep errors inside expressions intact.
        if self.rest.starts_with([',', ')']) {
            return self.error(usage());
        }
        let mut arguments = self.expression(0)?;
        if method == "set" {
            if !self.take(",") || self.rest.starts_with([',', ')']) {
                return self.error(usage());
            }
            arguments.push_str(", ");
            arguments.push_str(&self.expression(0)?);
        }
        if self.rest.starts_with(',') {
            return self.error(usage());
        }
        self.expect(")")?;
        Ok(arguments)
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod reader_limits {
    // Direct calls avoid OS-specific command line limits on large arguments.
    include!("../lists.rs.template");
    include!("../decode.rs.template");

    #[test]
    fn split_reuses_list_limits_and_keeps_empty_parts() {
        let split = |s: &str| blasto_text_split(s.to_owned(), ",".into());
        assert_eq!(split(",Tea,,").unwrap().items, ["", "Tea", "", ""]);
        assert_eq!(split("").unwrap().items, [""]);
        assert_eq!(split(&",".repeat(1023)).unwrap().len(), 1024);
        assert!(split(&",".repeat(1024)).is_err());
        assert!(blasto_text_split("Tea".into(), String::new()).is_err());
        let exact = "茶".repeat(BLASTO_LIST_TEXT_LIMIT / 3) + "x";
        assert_eq!(split(&exact).unwrap().text_bytes, BLASTO_LIST_TEXT_LIMIT);
        assert!(split(&(exact + "x")).is_err());
    }

    #[test]
    fn rejected_updates_preserve_items_and_utf8_budget() {
        let mut list = BlastoList::new();
        list.try_push("é".repeat(BLASTO_LIST_TEXT_LIMIT / 2 - 1))
            .unwrap();
        list.try_push("ab".to_owned()).unwrap();
        assert_eq!(list.text_bytes, BLASTO_LIST_TEXT_LIMIT);

        assert!(list.try_set(1, "茶".to_owned()).is_err());
        assert!(list.try_set(2, String::new()).is_err());
        assert!(list.try_remove(u32::MAX).is_err());
        assert!(list.try_push("x".to_owned()).is_err());
        assert_eq!(list.len(), 2);
        assert_eq!(list[1], "ab");
        assert_eq!(list.text_bytes, BLASTO_LIST_TEXT_LIMIT);

        list.try_set(1, "x".to_owned()).unwrap();
        list.try_push("y".to_owned()).unwrap();
        list.try_remove(0).unwrap();
        assert_eq!(list.blasto_read(), ["x", "y"]);
        assert_eq!(list.text_bytes, 2);
    }

    #[test]
    fn removal_frees_one_item_at_capacity() {
        let mut list = BlastoList::new();
        for i in 0..1024 {
            list.try_push(i).unwrap();
        }
        assert!(list.try_push(1024).is_err());
        assert!(list.try_remove(1024).is_err());
        assert_eq!(list.len(), 1024);
        list.try_remove(0).unwrap();
        list.try_push(1024).unwrap();
        assert_eq!(list[0], 1);
        assert_eq!(list[1023], 1024);
    }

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
        assert!(matches!(
            blasto_try_decode::<String>(input.clone() + " "),
            Err(true)
        ));
        assert!(std::panic::catch_unwind(|| blasto_json_decode::<String>(input + " ")).is_err());
    }

    #[test]
    fn nested_arrays_do_not_recurse() {
        let text = "[".repeat(100_000);
        assert!(matches!(blasto_try_decode::<u32>(text), Err(false)));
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
    fn guarded_updates_track_arguments_and_leave_try_available_as_a_name() {
        let program = translate_docs(
            r#"fn try() -> bool !pure { true }
fn shop.set() -> u32 !pure { 0 }
fn main() {
    let mut shop: [u32] = [];
    let try = true;
    if try { shop.push(1); }
    if try() {} else if try shop.set(shop.set(), shop[0]) {} else {}
}"#,
        )
        .unwrap();
        assert!(program.has_mutation && program.handles_failure);
        assert!(crate::replay::require_expression_scope(&program).is_err());
        assert_eq!(program.declarations[2].calls, ["try", "shop.set"]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.rust.matches("v_shop.try_set(").count(), 1);
    }

    #[test]
    fn guarded_updates_require_a_failure_branch_and_cannot_hide_in_values() {
        for statement in [
            "if try cart.pop(0) {} else {}",
            "if try cart.set(0) {} else {}",
            "if try cart.remove(0) {}",
            "if false {} else if try cart.push(1) {} else if true {}",
            "if try cart.push(1); {} else {}",
        ] {
            let source = format!("fn main() {{ let mut cart: [u8] = []; {statement} }}");
            assert!(translate(&source).is_err(), "{statement}");
        }
        let error = translate("fn main() { let result = if try cart.remove(0) { 1 } else { 0 }; }")
            .unwrap_err();
        assert!(error.message.contains("statement"));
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
        for binding in ["", " (big)"] {
            let mut input = r#""[]""#.to_owned();
            for _ in 0..70 {
                input = format!(
                    r#"if let x: [str] = json.decode({input}) {{ "[]" }} else{binding} {{ "[]" }}"#
                );
            }
            let error = translate(&format!("fn main() {{ print({input}) }}")).unwrap_err();
            assert!(error.message.contains("expression too complex"));
        }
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
