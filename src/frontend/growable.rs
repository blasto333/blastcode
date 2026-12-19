//! Typed local lists. Only the owner has access to the three update statements.
use super::{rust_type, Parsed, Parser, Translation};

impl Parser<'_> {
    // The caller has consumed let mut NAME and a colon. List types are local
    // to this syntax: no new parameter, field or return types are introduced.
    pub(super) fn growable_list(&mut self) -> Parsed<String> {
        self.expect("[")?;
        let item = self.ty(true)?;
        self.expect("]")?;
        self.expect("=")?;
        let ty = rust_type(item, true);
        let initial = if self.take("json.decode") {
            self.decodes_json = true;
            self.expect("(")?;
            let text = self.expression(0)?;
            self.expect(")")?;
            format!("blasto_json_decode::<{ty}>({text})")
        } else if self.take("[") && self.take("]") {
            format!("BlastoList::<{ty}>::new()")
        } else {
            return self.error("start a growable list with [] or json.decode(saved)");
        };
        self.expect(";")?;
        // Use owned strings throughout the file. Subsequent reads in this
        // function borrow the list as a slice, even for a read-only alias.
        self.needs_text = true;
        Ok(initial)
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
        assert!(std::panic::catch_unwind(|| blasto_json_decode::<String>(input + " ")).is_err());
    }

    #[test]
    fn nested_arrays_do_not_recurse() {
        let text = "[".repeat(100_000);
        assert!(BlastoReader { rest: &text }.list::<u32>().is_none());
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
    fn only_empty_typed_mutable_bindings_create_growable_lists() {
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
