//! TypeScript-style array iteration and checked, bounded loops.
use super::{
    statements::Block, Hint, Parsed, Parser, Place, Translation, INTEGERS, MAX_BLOCK_DEPTH,
};

impl Parser<'_> {
    pub(super) fn loop_statement(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
        indent: &str,
    ) -> Parsed<()> {
        if block.loops >= 16 {
            return self.error("loops may nest at most 16 levels");
        }
        if block.depth >= MAX_BLOCK_DEPTH {
            return self.error("control flow may nest at most 32 levels");
        }

        let line = self.line();
        let outer = self.bindings.len();
        let closing;
        if self.take("while") {
            self.expect("(")?;
            let condition = self.expression(0)?;
            self.expect(")")?;
            let header = if condition == "true" {
                "loop".to_owned()
            } else {
                format!("while {condition}")
            };
            output.emit(line, &format!("{indent}{header} {{ blasto_charge(1);"));
            closing = "}";
        } else {
            self.expect("for")?;
            self.expect("(")?;
            let mutable = self.take("let");
            if !mutable && !self.take("const") {
                return self.error(
                    "use `for (const price of prices)` or `for (let i = 0; i < count; i++)`",
                );
            }
            if self.rest.starts_with('[') {
                let names = self.entry_names()?;
                self.expect("of")?;
                let items = self.expression(0)?;
                self.expect(")")?;
                let modifier = if mutable { "mut " } else { "" };
                output.has_mutation |= mutable;
                let pattern: Vec<_> = names
                    .iter()
                    .map(|name| match *name {
                        "_" => "_".to_owned(),
                        _ => format!("{modifier}v_{name}"),
                    })
                    .collect();
                self.bindings.extend(names);
                output.emit(
                    line,
                    &format!("{indent}{{ let blasto_values = blasto_entries(&({items}));"),
                );
                output.emit(
                    line,
                    &format!(
                        "{indent}for ({}) in blasto_items(&blasto_values[..]).cloned() {{",
                        pattern.join(", ")
                    ),
                );
                return self.loop_body(output, block, indent, "} }", outer);
            }
            let item = self.name()?;
            if self.take("of") {
                let items = self.initializer(0)?;
                self.bindings.push(item);
                self.expect(")")?;
                let modifier = if mutable { "mut " } else { "" };
                output.has_mutation |= mutable;
                // Explicitly bind the array so a temporary selected by a
                // ternary lives until the end of this loop and no longer.
                output.emit(line, &format!("{indent}{{ let blasto_values = {items};"));
                output.emit(
                    line,
                    &format!(
                        "{indent}for {modifier}v_{item} in blasto_items(&blasto_values[..]).cloned() {{"
                    ),
                );
                closing = "} }";
            } else {
                if !mutable || !self.rest.starts_with([':', '=']) {
                    return self.error_with_hint(
                        "expected `of` before the array, as in `for (const price of prices)`",
                        Hint::LoopIn,
                    );
                }
                let annotation = if self.take(":") {
                    let ty = self.ty(Place::Input)?;
                    if !INTEGERS.contains(&ty.as_ref()) {
                        return self.error("use an integer type for the loop counter");
                    }
                    format!(": {ty}")
                } else {
                    String::new()
                };
                self.expect("=")?;
                let start = self.expression(0)?;
                self.bindings.push(item);
                self.expect(";")?;
                let condition = self.expression(0)?;
                self.expect(";")?;
                let next = self.update(Some(item))?;
                self.expect(")")?;
                // Run the update at the next loop head so continue performs
                // it exactly once. Break and return skip it. The condition is
                // re-evaluated each time, outside the body's lexical scope.
                output.emit(line, &format!(
                    "{indent}{{ let mut v_{item}{annotation} = blasto_counter({start}); let mut blasto_first = true; while {{ if blasto_first {{ blasto_first = false; }} else {{ {next} }} {condition} }} {{ blasto_charge(1);"
                ));
                output.has_mutation = true;
                closing = "} }";
            }
        }
        self.loop_body(output, block, indent, closing, outer)
    }

    fn loop_body(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
        indent: &str,
        closing: &str,
        outer: usize,
    ) -> Parsed<()> {
        output.has_loops = true;
        self.statement_body(
            output,
            Block {
                depth: block.depth + 1,
                loops: block.loops + 1,
                ..block
            },
        )?;
        self.bindings.truncate(outer);
        let end_line = self.newlines.partition_point(|&n| n < self.token_end) + 1;
        output.emit(end_line, &format!("{indent}{closing}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_docs, validate_replacement};

    #[test]
    fn loop_keywords_are_reserved_but_longer_names_work() {
        for keyword in ["while", "break", "for", "continue"] {
            let bad = format!("function main(): void {{ let {keyword} = 0; }}");
            assert!(translate(&bad).is_err());
        }
        let source = "
            function whileReady(breakTime: u8): u8 { return breakTime; }
            function next(continued: u8): u8 { return whileReady(continued) + 1; }
            function main(): void {
                let whileReady = 1;
                whileReady = next(whileReady);
            }
        ";
        let code = translate_docs(source).unwrap();
        assert!(!code.has_loops);
        assert_eq!(code.declarations[1].calls, ["whileReady"]);
        assert_eq!(
            &source[code.functions[1].body.clone()],
            "whileReady(continued) + 1"
        );
    }

    #[test]
    fn unconditional_loops_still_charge_each_iteration() {
        let code = translate("function main(): void { while (true) { break; } }").unwrap();
        assert!(code.rust.contains("loop { blasto_charge(1);"));
    }

    #[test]
    fn conditional_loops_preserve_calls_and_the_final_result() {
        let source = "
            function ready(): boolean { return true; }
            function done(): boolean {
                while (ready()) {
                    for (const item of [true, false]) {
                        if (item) continue;
                        break;
                    }
                    break;
                }
                return true;
            }
            function main(): void {}
        ";
        let code = translate_docs(source).unwrap();
        assert!(code.has_loops && !code.has_mutation);
        assert_eq!(code.declarations[1].calls, ["ready"]);
        assert_eq!(&source[code.functions[1].body.clone()], "true");
        assert_eq!(code.lines.len(), code.rust.lines().count());
        let error =
            translate("function f(): u8 { while (?body) {} return 1; } function main(): void {}")
                .unwrap_err();
        assert_eq!(error.message, "unresolved expression hole");
    }

    #[test]
    fn array_loop_maps_to_the_loop_header_and_preserves_result_line() {
        let source = concat!(
            "function first(): u8 {\n",
            "    for (const item of true ? [1] : [2]) {\n",
            "        break;\n",
            "    }\n",
            "    return 3;\n",
            "}\nfunction main(): void {}",
        );
        let code = translate(source).unwrap();
        assert_eq!(&code.lines[2..9], [1, 2, 2, 3, 4, 5, 6]);
        let result = &code.functions[0];
        assert_eq!(code.lines[result.rust_line - 1], 5);
    }

    #[test]
    fn counted_loop_counter_and_condition_stay_scoped() {
        let source = "
            function sum(count: u32): u32 {
                let total = 0;
                for (let i: u32 = 0; i < count; ++i) {
                    if (i === 1) continue;
                    if (i > 10) return total;
                    total += i;
                }
                return total;
            }
            function main(): void { console.log(sum(3)); }
        ";
        let code = translate(source).unwrap();
        assert!(code.has_loops && code.has_mutation);
        assert_eq!(code.rust.matches("v_i += 1;").count(), 1);
        assert_eq!(&source[code.functions[0].body.clone()], "total");
        for bad in [
            "for (const i = 0; i < count; i++) {}",
            "for (let i = 0; i < count; j++) {}",
            "for (let i: boolean = 0; i < count; i++) {}",
            "for (const i in items) {}",
            "for i in 0..count {}",
            "while true {}",
            "for (const item of items) const other = item;",
        ] {
            assert!(
                translate(&format!("function main(): void {{ {bad} }}")).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn different_loop_kinds_share_one_nesting_limit() {
        for levels in [16, 17] {
            let source = format!(
                "function main(): void {{ {} while (false) {{}} {} }}",
                "for (const i of [1]) {".repeat(levels - 1),
                "}".repeat(levels - 1)
            );
            assert_eq!(translate(&source).is_ok(), levels == 16);
        }
        for edit in [
            "while (true) {}",
            "for (const n of [1]) {}",
            "break;",
            "continue;",
        ] {
            assert!(validate_replacement(edit).is_err(), "{edit}");
        }
    }
}
