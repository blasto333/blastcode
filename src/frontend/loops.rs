//! Range loops, list iteration and bounded while loops.
use super::{ident_start, Hint, Parsed, Parser, Translation, MAX_BLOCK_DEPTH};

impl Parser<'_> {
    pub(super) fn loop_statement(
        &mut self,
        output: &mut Translation,
        main: bool,
        depth: usize,
        loop_depth: usize,
    ) -> Parsed<bool> {
        // Loop words can also be local names or calls in a helper's result.
        // Commit only after seeing a statement. Probes leave no calls, list
        // items or template markers behind in the real parser.
        let mut probe = self.look_ahead();
        let head = probe.ident()?;
        let line = self.line();
        match head {
            "break" | "continue" if !probe.rest.starts_with('=') => {
                if loop_depth == 0 {
                    if !probe.rest.starts_with(';') {
                        return Ok(false);
                    }
                    return self.error_with_hint(
                        format!("{head} is only allowed inside a loop"),
                        Hint::LoopControl,
                    );
                }
                self.expect(head)?;
                self.expect(";")?;
                let indent = "    ".repeat(depth + 1);
                output.emit(line, &format!("{indent}{head};"));
                return Ok(true);
            }
            "for" if probe.rest.starts_with(ident_start) => {}
            "while" if !probe.rest.starts_with('=') => {
                if !main && depth == 0 {
                    let mut result = self.look_ahead();
                    if result.expression(0).is_ok() && result.rest.starts_with('}') {
                        return Ok(false);
                    }
                }
            }
            _ => return Ok(false),
        }
        if loop_depth >= 16 {
            return self.error("loops may nest at most 16 levels");
        }
        if depth >= MAX_BLOCK_DEPTH {
            return self.error("control flow may nest at most 32 levels");
        }
        self.expect(head)?;
        let indent = "    ".repeat(depth + 1);
        let mut closing = "}";
        if head == "for" {
            let item = self.name()?;
            if !self.take("in") {
                return self.error_with_hint(
                    "expected `in` after the item name. In `main`, try `for price in [4, 5] { print(price) }`",
                    Hint::LoopIn,
                );
            }
            let first = self.expression(0)?;
            let items = if self.take("..=") {
                let end = self.expression(0)?;
                format!("blasto_range_inclusive({first}, {end})")
            } else if self.take("..") {
                let end = self.expression(0)?;
                format!("blasto_range({first}, {end})")
            } else {
                // A let binding keeps a literal chosen by an if expression
                // alive until the loop exits. The private block then drops
                // the borrowed array before the next Blasto statement.
                output.emit(line, &format!("{indent}{{ let blasto_values = {first};"));
                closing = "} }";
                "blasto_items(blasto_values).cloned()".to_owned()
            };
            if !self.take("{") {
                return self.error(
                    "expected `{` to start the `for` loop body. In `main`, try `for seat in 1..4 { print(seat) }`",
                );
            }
            output.emit(line, &format!("{indent}for v_{item} in {items} {{"));
        } else {
            let condition = self.expression(0)?;
            self.expect("{")?;
            output.emit(line, &format!("{indent}while {condition} {{"));
            output.emit(line, &format!("{indent}    blasto_charge(1);"));
        }
        output.has_loops = true;
        self.statements(output, main, depth + 1, loop_depth + 1)?;
        output.emit(self.line(), &format!("{indent}{closing}"));
        self.expect("}")?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_docs, validate_replacement};

    #[test]
    fn loop_words_remain_ordinary_names_outside_loop_heads() {
        let source = "
            fn while(break: u8) -> u8 { break }
            fn next(continue: u8) -> u8 { while(continue) + 1 }
            fn smaller(while: u8) -> u8 { while - 1 }
            fn first() -> u8 { let while = [2]; while[0] }
            fn main() {
                let mut while = 1;
                while = next(while);
                let mut continue = 2;
                let mut break = 3;
                continue = smaller(continue);
                break = first();
            }
        ";
        let code = translate_docs(source).unwrap();
        assert!(!code.has_loops);
        assert_eq!(code.declarations[1].calls, ["while"]);
        assert_eq!(
            &source[code.functions[1].body.clone()],
            "while(continue) + 1"
        );
    }

    #[test]
    fn conditional_loops_preserve_calls_and_the_final_result() {
        let source = "
            fn ready() -> bool { true }
            fn done() -> bool {
                while (ready()) {
                    for item in [true, false] {
                        if item { continue; }
                        break;
                    }
                    break;
                }
                true
            }
            fn main() {}
        ";
        let code = translate_docs(source).unwrap();
        assert!(code.has_loops && !code.has_mutation);
        assert_eq!(code.declarations[1].calls, ["ready"]);
        assert_eq!(&source[code.functions[1].body.clone()], "true");
        assert_eq!(code.lines.len(), code.rust.lines().count());
        let error = translate("fn f()->u8 { while ?body {} 1 } fn main() {}").unwrap_err();
        assert_eq!(error.message, "unresolved expression hole");
    }

    #[test]
    fn the_private_list_binding_maps_to_the_loop_header() {
        let source = concat!(
            "fn first() -> u8 {\n",
            "    for item in if true { [1] } else { [2] } {\n",
            "        break;\n",
            "    }\n",
            "    3\n",
            "}\nfn main() {}",
        );
        let code = translate(source).unwrap();
        assert_eq!(&code.lines[2..9], [1, 2, 2, 3, 4, 5, 6]);
        let result = &code.functions[0];
        assert_eq!(code.lines[result.rust_line - 1], 5);
    }

    #[test]
    fn different_loop_kinds_share_one_nesting_limit() {
        for levels in [16, 17] {
            let source = format!(
                "fn main() {{ {} while false {{}} {} }}",
                "for i in [1] {".repeat(levels - 1),
                "}".repeat(levels - 1)
            );
            assert_eq!(translate(&source).is_ok(), levels == 16);
        }
        for edit in ["while true {}", "for n in [1] {}", "break;", "continue;"] {
            assert!(validate_replacement(edit).is_err(), "{edit}");
        }
    }
}
