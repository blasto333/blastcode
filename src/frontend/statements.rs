//! Statements lower directly to checked Rust. Only a function's final return
//! expression is eligible for expression-level repairs.
use super::collections::is_collection_method;
use super::guards::Condition;
use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub(super) struct Block<'a> {
    pub result: &'a str,
    pub depth: usize,
    pub loops: usize,
}

impl Block<'_> {
    fn is_void(self) -> bool {
        self.result == "void"
    }

    fn nested(self) -> Self {
        Self {
            depth: self.depth + 1,
            ..self
        }
    }
}

impl<'a> Parser<'a> {
    pub(super) fn function_statements(
        &mut self,
        output: &mut Translation,
        result: &str,
        parameters: &HashSet<&'a str>,
    ) -> Parsed<bool> {
        self.statements(
            output,
            Block {
                result,
                depth: 0,
                loops: 0,
            },
            parameters.clone(),
        )
    }

    // A loop may run zero times. Only an unconditional return or a full
    // chain of returning branches can guarantee a result.
    fn statements(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
        mut locals: HashSet<&'a str>,
    ) -> Parsed<bool> {
        while !self.rest.starts_with('}') && !self.rest.is_empty() {
            if !block.is_void()
                && block.depth == 0
                && (self.at_word("return") || self.collect_edits && self.is_bare_name_statement())
            {
                // The caller records the exact range of a single result.
                return Ok(false);
            }
            if self.statement(output, block, Some(&mut locals))? {
                if !self.rest.starts_with('}') && !self.rest.is_empty() {
                    return self.error("unreachable statement after a return or failure");
                }
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn is_bare_name_statement(&self) -> bool {
        let mut probe = self.look_ahead();
        probe.name().is_ok() && probe.rest.starts_with(';')
    }

    // A control flow body may be a single statement. Always emit braces,
    // including for a nested if, so an else binds to the nearest condition.
    pub(super) fn statement_body(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
    ) -> Parsed<bool> {
        if self.take("{") {
            let returns = self.statements(output, block, HashSet::new())?;
            self.expect("}")?;
            Ok(returns)
        } else {
            self.statement(output, block, None)
        }
    }

    fn statement(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
        locals: Option<&mut HashSet<&'a str>>,
    ) -> Parsed<bool> {
        let line = self.line();
        let indent = "    ".repeat(block.depth + 1);
        if self.at_word("const") || self.at_word("let") {
            let Some(locals) = locals else {
                return self.error("put a local declaration inside braces");
            };
            self.binding(output, block, locals, &indent)?;
        } else if self.at_rust_block() {
            let code = self.rust_statement()?;
            output.emit(line, &format!("{indent}{code}"));
        } else if self.take("return") {
            let value = if block.is_void() {
                if !self.rest.starts_with(';') {
                    return self.error("use `return;` in a void function");
                }
                String::new()
            } else if self.take("{") {
                // The declared return type disambiguates an object literal
                // even when several interfaces have the same fields.
                format!(" {}", self.object_literal(0, Some(block.result))?)
            } else {
                let value = self.expression(0)?;
                format!(" {}", self.returned_value(block.result, value))
            };
            self.expect(";")?;
            output.emit(line, &format!("{indent}return{value};"));
            return Ok(true);
        } else if self.at_word("if") {
            return self.if_statement(output, block);
        } else if self.at_match() {
            return self.match_statement(output, block);
        } else if self.at_word("for") || self.at_word("while") {
            self.loop_statement(output, block, &indent)?;
        } else if self.at_word("break") || self.at_word("continue") {
            let control = if self.at_word("break") {
                "break"
            } else {
                "continue"
            };
            if block.loops == 0 {
                return self.error_with_hint(
                    format!("{control} is only allowed inside a loop"),
                    Hint::LoopControl,
                );
            }
            self.expect(control)?;
            self.expect(";")?;
            output.emit(line, &format!("{indent}{control};"));
        } else if self.at_word("console") {
            if !block.is_void() {
                return self.error("use console.log in a void function and return a value here");
            }
            self.console_log(output, &indent)?;
        } else if block.is_void()
            && self.at_word("fail")
            && self.failure_statement(output, &indent)?
        {
            return Ok(true);
        } else if self.list_update(output, &indent)? {
            // List updates consume their own semicolon.
        } else if let Some(callee) = self.helper_call_name() {
            if !block.is_void() {
                return self.error(
                    "use the function result or call a void function from another void function",
                );
            }
            self.terms = 0;
            if self.std_function(callee).is_some() || self.rust_function(callee).is_some() {
                // The reply is optional here. A failure still stops the program.
                let call = self.primary(0)?;
                self.expect(";")?;
                output.emit(line, &format!("{indent}let _ = {call};"));
                return Ok(false);
            }
            let offset = self.offset();
            let call_start = self.helper_refs.len();
            if let Some((name, method)) = callee.split_once('.') {
                if crate::builtins::is_recent(method)
                    && self.bindings.contains(&name)
                    && self.signatures.is_some()
                    && !self.helper_exists(callee)
                {
                    return self.error(format!(
                        "`.{method}()` gives a new value and does not change `{name}`. Save the result, as in `const result = {name}.{method}(...);`"
                    ));
                }
            }
            // A discarded list read still needs a missing-item diagnostic.
            // Let the same parser distinguish it from a dotted void helper.
            let read = callee.rsplit_once('.').is_some_and(|(_, method)| {
                method == "at" || is_collection_method(method) || crate::builtins::is_recent(method)
            });
            let call = if read {
                self.atom(0, None)?
            } else {
                self.primary(0)?
            };
            // Only the outer call may be void. A call nested inside its
            // arguments, even under a built-in, still has to produce a value.
            if self
                .helper_refs
                .get(call_start)
                .is_some_and(|(_, at)| *at == offset)
            {
                self.void_calls.push(self.helper_refs.remove(call_start));
            }
            self.expect(";")?;
            output.emit(line, &format!("{indent}let (): () = {call};"));
        } else {
            let update = self.update(None)?;
            self.expect(";")?;
            output.has_mutation = true;
            output.emit(line, &format!("{indent}{update}"));
        }
        Ok(false)
    }

    pub(super) fn helper_call_name(&self) -> Option<&'a str> {
        let mut probe = self.look_ahead();
        let first = probe.name().ok()?;
        let name = if probe.rest.starts_with('.') {
            probe.qualified_helper(first).ok()?
        } else {
            first
        };
        probe.rest.starts_with('(').then_some(name)
    }

    fn binding(
        &mut self,
        output: &mut Translation,
        block: Block<'_>,
        locals: &mut HashSet<&'a str>,
        indent: &str,
    ) -> Parsed<()> {
        let line = self.line();
        let mutable = self.take("let");
        if !mutable {
            self.expect("const")?;
        }
        let start = self.rest;
        let name = self.name()?;
        if !locals.insert(name) {
            self.rest = start;
            return self.error(format!("duplicate declaration of `{name}` in this block"));
        }
        let (ty, array) = if self.take(":") {
            let ty = self.ty(Place::Value)?;
            let (ty, array) = self.array_of(ty)?;
            (Some(ty), array)
        } else {
            (None, false)
        };
        if array {
            self.list_names.insert(name);
        }
        let ty = ty.as_deref();
        self.expect("=")?;
        let modifier = if mutable { "mut " } else { "" };
        output.has_mutation |= mutable;
        let binding = if let Some(item) = ty.filter(|_| array) {
            let list = self.growable_list(item)?;
            // Const fixes the binding while allowing checked methods such as
            // push on its contents. Rust rejects reassignment of the binding.
            let borrow = if mutable { "" } else { "&mut " };
            format!("let {modifier}v_{name} = {borrow}{list};")
        } else {
            let annotation = match ty {
                Some("str") if !self.owned => ": &str".to_owned(),
                Some(ty) => format!(": {}", rust_type(ty, self.owned)),
                None => String::new(),
            };
            let owns = self.owns_collection(ty);
            let value = if let Some(record) = ty.filter(|_| self.at_word("JSON.parse")) {
                self.json_record(record, 0, false)?
            } else if self.take("{") {
                self.object_literal(0, ty)?
            } else {
                let start = self.offset();
                let value = self.initializer(0)?;
                if self.is_list_value(start) {
                    self.list_names.insert(name);
                }
                value
            };
            if owns {
                // Const fixes the binding. Its contents can still change.
                let value = match ty {
                    Some(ty) => format!("blasto_owned::<{}, _>({value})", rust_type(ty, true)),
                    None => value,
                };
                let borrow = if mutable { "" } else { "&mut " };
                self.finish_binding(block)?;
                self.bindings.push(name);
                output.emit(
                    line,
                    &format!("{indent}let {modifier}v_{name} = {borrow}{value};"),
                );
                return Ok(());
            }
            let value = if mutable {
                // Mutable inferred arrays own their contents, so subsequent
                // array reads must borrow them like explicit array bindings.
                if ty.is_none() && (self.list_items > 0 || output.has_list_params) {
                    self.needs_text = true;
                }
                format!("blasto_mutable({value})")
            } else {
                value
            };
            format!("let {modifier}v_{name}{annotation} = {value};")
        };
        self.finish_binding(block)?;
        self.bindings.push(name);
        output.emit(line, &format!("{indent}{binding}"));
        Ok(())
    }

    fn finish_binding(&mut self, block: Block<'_>) -> Parsed<()> {
        if !(self.collect_edits && self.suggest_binding_separator(block.is_void())) {
            self.expect(";")?;
        }
        Ok(())
    }

    // Share the same checked update semantics between loop headers and
    // ordinary statements. Never copy a source operator into generated code.
    pub(super) fn update(&mut self, counter: Option<&str>) -> Parsed<String> {
        let mut operator = self.offset();
        let prefix = ["++", "--"].into_iter().find(|op| self.take(op));
        let name = self.name()?;
        if counter.is_some_and(|counter| counter != name) {
            return self.error("update the loop counter in the last part of a counted for loop");
        }
        let bracket = self.offset();
        if prefix.is_none() && counter.is_none() && self.take("[") {
            let marker = self.operator_marker(bracket).unwrap_or_default();
            let index = self.expression(0)?;
            self.expect("]")?;
            if self.rest.starts_with(['[', '.']) {
                return self.error(format!(
                    "a value inside `{name}` is a copy. Change it in a local value and put it back, as in `{name}[i] = row;`"
                ));
            }
            self.expect("=")?;
            let value = self.item(0, None)?;
            return Ok(format!("v_{name}.{marker}blasto_set({index}, {value});"));
        }
        if self.is_field_assignment() {
            return self.error("interface fields are read-only");
        }
        let mut field = self.look_ahead();
        if field.take(".") && self.bindings.contains(&name) {
            if let Some(field) = field
                .ident()
                .ok()
                .filter(|_| field.rest.starts_with(['.', '[']))
            {
                return self.error(format!(
                    "interface fields are read-only. Change a copy, as in `let {field} = {name}.{field};`"
                ));
            }
        }
        let op = prefix.or_else(|| {
            operator = self.offset();
            ["++", "--", "+=", "-=", "*=", "/=", "%=", "="]
                .into_iter()
                .find(|op| self.take(op))
        });
        let Some(op) = op else {
            return self.error_with_hint(
                "expected an assignment, a function call or `return value;`",
                Hint::Assignment,
            );
        };
        self.has_addition |= op == "+=";
        Ok(match op {
            "+=" if self.owned => {
                // #[track_caller] points at the method name, after the dot.
                let marker = self.operator_marker(operator).unwrap_or_default();
                let rhs = self.expression(0)?;
                format!("v_{name}.{marker}blasto_plus_assign({rhs});")
            }
            "-=" | "*=" | "/=" | "%=" if self.uses.float && self.owned => {
                let method = match op {
                    "-=" => "minus",
                    "*=" => "times",
                    "/=" => "divide",
                    _ => "remainder",
                };
                let marker = self.operator_marker(operator).unwrap_or_default();
                let rhs = self.expression(0)?;
                format!("v_{name}.{marker}blasto_{method}_assign({rhs});")
            }
            "+=" | "-=" | "*=" | "/=" | "%=" => {
                let update = format!("v_{name} {op} {}", self.expression(0)?);
                format!("{};", self.mark_operator(operator, update))
            }
            "++" | "--" => {
                let marker = self.operator_marker(operator).unwrap_or_default();
                let step = if op == "++" { "+=" } else { "-=" };
                format!("{marker}v_{name} {step} 1;")
            }
            // Like a let initializer, reassignment must copy any borrowed
            // array. Scalars pass through without changing type.
            "=" if counter.is_none() => {
                format!("v_{name} = blasto_mutable({});", self.expression(0)?)
            }
            _ => format!("v_{name} {op} {};", self.expression(0)?),
        })
    }

    fn console_log(&mut self, output: &mut Translation, indent: &str) -> Parsed<()> {
        let line = self.line();
        self.expect("console")?;
        self.expect(".")?;
        self.expect("log")?;
        self.expect("(")?;
        // The format string is compiler-generated. Arguments are evaluated
        // in order and concatenate without inserting spaces.
        let mut parts = vec![self.expression(0)?];
        while self.take(",") {
            if parts.len() == 64 {
                return self.error("console.log accepts at most 64 values");
            }
            parts.push(self.expression(0)?);
        }
        self.expect(")")?;
        if !(self.collect_edits && self.suggest_print_separator()) {
            self.expect(";")?;
        }
        let format = "{}".repeat(parts.len());
        let values = parts.join(", ");
        output.emit(line, &format!("{indent}println!(\"{format}\", {values});"));
        Ok(())
    }

    fn failure_statement(&mut self, output: &mut Translation, indent: &str) -> Parsed<bool> {
        let mut probe = self.look_ahead();
        if !probe.take("fail") || !probe.rest.starts_with('(') {
            return Ok(false);
        }
        let line = self.line();
        self.expect("fail")?;
        self.expect("(")?;
        if !self.rest.starts_with(['\'', '"']) {
            return self.error("use a fixed message such as `fail(\"Check the list.\");`");
        }
        let message = self.string_value()?;
        if message.trim().is_empty() || !safe_line(&message) {
            return self.error("give fail one line of readable text");
        }
        self.expect(")")?;
        self.expect(";")?;
        self.handles_failure = true;
        output.emit(
            line,
            &format!(r#"{indent}eprintln!("{{}}", {message:?}); std::process::exit(1);"#),
        );
        Ok(true)
    }

    fn if_statement(&mut self, output: &mut Translation, mut block: Block<'_>) -> Parsed<bool> {
        let mut pending = Vec::new();
        let mut all_return = true;
        let mut guarded = false;
        let closing_line = loop {
            let line = self.line();
            let outer = self.bindings.len();
            self.expect("if")?;
            if block.depth >= MAX_BLOCK_DEPTH {
                return self.error("control flow may nest at most 32 levels");
            }
            self.expect("(")?;
            let condition = if self.starts_guarded_update() {
                output.has_mutation = true;
                guarded = true;
                Condition::Plain(self.guarded_update()?)
            } else {
                guarded |= self.at_word("const") || self.at_word("let");
                self.condition(0)?
            };
            self.expect(")")?;
            let indent = "    ".repeat(block.depth + 1);
            output.emit(line, &format!("{indent}{} {{", condition.header()));
            all_return &= self.statement_body(output, block.nested())?;
            self.bindings.truncate(outer);
            let end_line = self.newlines.partition_point(|&n| n < self.token_end) + 1;
            output.emit(end_line, &format!("{indent}}}"));
            if !self.take("else") {
                if guarded {
                    return self
                        .error("add a final `else` block to handle a failed read or update");
                }
                all_return = false;
                break end_line;
            }
            // A subsequent if runs only on failure, even in chains that
            // alternate ordinary tests with JSON matches.
            let line = self.line();
            let fallback = self.else_header(&condition)?;
            output.emit(line, &format!("{indent}{fallback} {{"));
            pending.push(format!("{indent}{}", condition.closing()));
            if self.at_word("if") {
                block.depth += 1;
                continue;
            }
            all_return &= self.statement_body(output, block.nested())?;
            self.bindings.truncate(outer);
            break self.newlines.partition_point(|&n| n < self.token_end) + 1;
        };
        for closing in pending.iter().rev() {
            output.emit(closing_line, closing);
        }
        Ok(all_return)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate, translate_docs};

    #[test]
    fn nested_returns_preserve_only_the_single_final_result_for_repairs() {
        let source = "
            function first(values: u32[]): u32 {
                for (const value of values) {
                    if (value > 0) return value;
                }
                return 0;
            }
            function choose(ready: boolean): u8 {
                if (ready) { return 1; } else { return 2; }
            }
            function main(): void {
                if (choose(false) === 1) return;
                console.log(first([0, 3]));
            }";
        let code = translate(source).unwrap();
        assert_eq!(&source[code.functions[0].body.clone()], "0");
        assert!(code.functions[1].body.is_empty());
        assert_eq!(code.lines.len(), code.rust.lines().count());
        for invalid in [
            "if (ready) return 1;",
            "if (ready) return;",
            "if (ready) return 1; else if (ready) return 2;",
            "while (ready) return 3;",
            "if (ready) { return 1; } else { return 2; } return 0;",
        ] {
            let source = format!(
                "function f(ready: boolean): u32 {{ {invalid} }} function main(): void {{}}"
            );
            assert!(translate(&source).is_err(), "{invalid}");
        }
    }

    #[test]
    fn early_object_returns_have_the_same_context_as_the_final_return() {
        let source = r#"
            interface Book { title: string; }
            interface Movie { title: string; }
            function book(name: string): Book {
                if (name === "") return { title: "Untitled" };
                return { title: name };
            }
            function main(): void {
                const item = book("");
                console.log(item.title);
            }"#;
        let code = translate(source).unwrap();
        assert_eq!(code.rust.matches("(Record_Book { field_title:").count(), 2);
        let invalid = source.replace(r#"title: "Untitled""#, r#"name: "Untitled""#);
        assert!(translate(&invalid).is_err());
    }

    #[test]
    fn namespace_calls_named_like_array_updates_are_still_helpers() {
        let source = "
            function main(): void {
                menu.push(3);
                menu.set(4);
                menu.remove();
                if (menu.tryPush()) console.log(1);
                if (menu.trySet()) console.log(2);
                if (menu.tryRemove()) console.log(3);
            }
            function menu.push(n: u32): void { console.log(n); }
            function menu.set(n: u32): void { console.log(n); }
            function menu.remove(): void { console.log(0); }
            function menu.tryPush(): boolean { return true; }
            function menu.trySet(): boolean { return false; }
            function menu.tryRemove(): boolean { return true; }";
        let code = translate_docs(source).unwrap();
        assert_eq!(
            code.declarations[0].calls,
            [
                "menu.push",
                "menu.set",
                "menu.remove",
                "menu.tryPush",
                "menu.trySet",
                "menu.tryRemove",
            ]
        );
        assert!(!code.has_mutation && !code.handles_failure);
        assert!(code.rust.contains("let (): () = ns_4_menu_push(3);"));
        assert!(!code.rust.contains("v_menu."));
        let invalid = format!("{source} function bad(): u32 {{ menu.push(1); return 2; }}");
        assert!(translate(&invalid).is_err());
    }

    #[test]
    fn local_array_updates_shadow_helpers_only_within_the_binding_scope() {
        let source = "
            function menu.push(n: u32): void { console.log(n); }
            function menu.tryPush(): boolean { return true; }
            function main(): void {
                if (true) {
                    let menu: u32[] = [];
                    menu.push(3);
                    if (menu.tryPush(5)) {} else {}
                }
                if (menu.tryPush()) menu.push(4);
            }";
        let code = translate_docs(source).unwrap();
        assert_eq!(code.declarations[2].calls, ["menu.tryPush", "menu.push"]);
        assert!(code.has_mutation && code.handles_failure);
        assert!(code.rust.contains("v_menu.blasto_push(3);"));
        assert!(code.rust.contains("v_menu.try_push(5).is_ok()"));
        assert!(code.rust.contains("let (): () = ns_4_menu_push(4);"));
    }

    #[test]
    fn void_calls_are_statements_even_with_forward_declarations() {
        let helpers = "
            function show(n: u32): void { console.log(n); }
            function value(): u32 { return 2; }";
        let source = format!("function main(): void {{ show(value()); }} {helpers}");
        let code = translate_docs(&source).unwrap();
        assert_eq!(code.declarations[0].calls, ["show", "value"]);
        assert!(code.rust.contains("let (): () = f_show(f_value());"));
        for invalid in [
            "function main(): void { const x = show(3); }",
            "function main(): void { show(show(1)); }",
            "function main(): void { console.log(show(1)); }",
            "function main(): void { return show(2); }",
            "function main(): void { return 1; }",
            "function main(): void {} function bad(): u8 { show(3); return 0; }",
            "function main(): void {} function bad(): u8 { return show(3); }",
            "function main(): void {} test(show(1) === show(1));",
        ] {
            assert!(
                translate(&format!("{invalid} {helpers}")).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn local_names_are_unique_per_block_and_duplicates_pinpoint_the_name() {
        for second in ["const n = 1;", "let n = 1;"] {
            let source = format!("function main(): void {{\n    const n = 0;\n    {second}\n}}");
            let error = translate(&source).unwrap_err();
            let column = second.find("n =").unwrap() + 5;
            assert_eq!((error.line, error.column), (3, column));
            assert!(error.message.contains("duplicate declaration"));
            assert!(translate(&format!("function main(n: u32): void {{ {second} }}")).is_err());
            assert!(translate(&format!(
                "function main(n: u32): void {{ if (true) {{ {second} }} }}"
            ))
            .is_ok());
        }
    }

    #[test]
    fn assignment_in_a_condition_points_to_the_operator() {
        for condition in ["if (n = 1)", "while (n = 1)", "for (let i = 0; i = 1; i++)"] {
            let source = format!("function main(n: u32): void {{\n{condition} {{}}\n}}");
            let error = translate(&source).unwrap_err();
            let column = condition.rfind('=').unwrap() + 1;
            assert_eq!((error.line, error.column), (2, column));
            assert!(error.message.contains("==="));
        }
        assert!(translate(
            "function main(): void { const values = [2]; if (const n = values[0]) console.log(n); else return; }"
        )
        .is_ok());
    }

    #[test]
    fn a_typed_const_array_can_update_items_without_rebinding() {
        let source = "function main(): void {
            const values: u32[] = [3, 4];
            values[0] = 5;
            values.push(6);
            console.log(values.length);
        }";
        let code = translate(source).unwrap();
        assert!(code.has_mutation);
        assert!(code.rust.contains("let v_values = &mut BlastoList::<u32>"));
        assert!(code.rust.contains("v_values.\nblasto_set(0, 5);"));
    }

    #[test]
    fn updates_are_complete_statements_and_never_values() {
        for update in [
            "++n", "--n", "n++", "n--", "n += 2", "n -= 1", "n *= 2", "n /= 2", "n %= 2",
        ] {
            let source = format!("function main(): void {{ let n: i64 = 10; {update}; }}");
            let code = translate(&source).unwrap();
            assert!(code.has_mutation);
            let invalid =
                format!("function main(): void {{ let n: i64 = 10; const bad = {update}; }}");
            assert!(translate(&invalid).is_err(), "{update}");
        }
    }
}
