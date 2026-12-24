use super::collections::is_collection_method;
use super::enums::{after_brackets, after_parentheses};
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Guard {
    Lookup,
    Split,
}

impl<'a> Parser<'a> {
    pub(super) fn expression(&mut self, depth: usize) -> Parsed<String> {
        let value = self.initializer(depth)?;
        Ok(self.read_slice(value))
    }

    // A binding or a for...of loop must keep the owner of a freshly copied
    // list alive. Other expressions read a slice like any named value.
    pub(super) fn initializer(&mut self, depth: usize) -> Parsed<String> {
        let condition = self.logical(depth, true)?;
        if self.mode != Mode::Replacement && self.take("?") {
            let start = self.offset();
            let yes = self.initializer(depth + 1)?;
            let yes_owner = self.take_list_owner(start);
            let sliced = self.last_slice == Some(self.token_end);
            self.expect(":")?;
            let start = self.offset();
            let no = self.initializer(depth + 1)?;
            let no_owner = self.take_list_owner(start);
            if sliced || self.last_slice == Some(self.token_end) {
                // Move temporary results out of the selected branch without
                // cloning its items. Named lists still use borrowed views.
                self.last_slice = Some(self.token_end);
                let yes = yes_owner.unwrap_or_else(|| format!("({yes}).blasto_branch()"));
                let no = no_owner.unwrap_or_else(|| format!("({no}).blasto_branch()"));
                return Ok(format!("(if {condition} {{ {yes} }} else {{ {no} }})"));
            }
            return Ok(format!("(if {condition} {{ {yes} }} else {{ {no} }})"));
        }
        Ok(condition)
    }

    // Never replace a larger expression with the owner of one of its parts.
    fn take_list_owner(&mut self, start: usize) -> Option<String> {
        let (span, owner) = self.temporary_list.take()?;
        (span == (start..self.token_end)).then_some(owner)
    }

    pub(super) fn read_slice(&self, value: String) -> String {
        if self.last_slice == Some(self.token_end) {
            format!("({value}).blasto_read()")
        } else {
            value
        }
    }

    /// The declared type of a literal that starts here and ends the value.
    /// `[a].map(...)` can hold something else, so it gets no hint.
    pub(super) fn hint_type(&mut self, ty: &str) {
        let ends = self.rest.starts_with(['[', '{'])
            && after_brackets(self.rest)
                .is_some_and(|rest| rest.starts_with([',', ';', ')', ']', '}', ':']));
        self.hint = ends.then(|| (self.offset(), ty.to_owned()));
    }

    fn take_hint(&mut self, start: usize) -> Option<String> {
        self.hint.take_if(|(at, _)| *at == start).map(|(_, ty)| ty)
    }

    /// Was the value that started here an array? Only the first pass needs to
    /// know, so it looks at names and at arrays a method just made.
    pub(super) fn is_list_value(&self, start: usize) -> bool {
        let made = |(span, _): &(std::ops::Range<usize>, String)| *span == (start..self.token_end);
        if self.temporary_list.as_ref().is_some_and(made) {
            return true;
        }
        let source = &self.source[start..self.token_end];
        let name = source.trim_end_matches(ident_char).is_empty();
        let first = source.split(|c| !ident_char(c)).next().unwrap_or("");
        (name || self.last_slice == Some(self.token_end)) && self.list_names.contains(first)
    }

    /// Give a stored value its own contents. Nothing changes in a program
    /// without values inside other values.
    pub(super) fn stored(&self, value: String) -> String {
        let digits = value.bytes().all(|b| b.is_ascii_digit());
        if self.uses.nested && self.owned && !digits {
            format!("blasto_mutable({value})")
        } else {
            value
        }
    }

    /// Read a list from inside another value as a view.
    pub(super) fn nested_view(&self, value: String) -> String {
        if self.uses.nested && self.owned {
            format!("({value}).blasto_view()")
        } else {
            value
        }
    }

    /// One value that goes inside another: a field, a list item, an entry or
    /// the result of a callback. Pass its declared type if there is one.
    pub(super) fn item(&mut self, depth: usize, ty: Option<&str>) -> Parsed<String> {
        if depth > 64 {
            return self.error("expression too complex; split it into const bindings");
        }
        if let Some(empty) = self.empty_list()? {
            return Ok(empty);
        }
        if let Some(ty) = ty {
            self.hint_type(ty);
        }
        let start = self.offset();
        if self.owned && !self.uses.nested {
            return self.expression(depth);
        }
        // Each branch owns its result, so a list can appear in just one.
        let condition = self.logical(depth, true)?;
        if self.take("?") {
            let yes = self.item(depth + 1, ty)?;
            self.expect(":")?;
            let no = self.item(depth + 1, ty)?;
            return Ok(format!("(if {condition} {{ {yes} }} else {{ {no} }})"));
        }
        if !self.owned && self.is_list_value(start) {
            self.nest();
        }
        let value = self.read_slice(condition);
        Ok(self.stored(value))
    }

    /// `[]` has a type only where another value holds it.
    fn empty_list(&mut self) -> Parsed<Option<String>> {
        let mut probe = self.look_ahead();
        if !probe.take("[") || !probe.take("]") {
            return Ok(None);
        }
        self.nest();
        self.expect("[")?;
        self.expect("]")?;
        Ok(Some("BlastoList::new()".into()))
    }

    pub(super) fn logical(&mut self, depth: usize, allow_equality: bool) -> Parsed<String> {
        if depth == 0 {
            self.terms = 0;
        }
        if self.mode == Mode::Replacement {
            return self.arithmetic(depth, None);
        }
        // Emit Rust's short-circuit operators directly. Both languages group
        // && before ||. Every operand respects the same outer test separator.
        let mut result = self.comparison(depth, allow_equality, true)?;
        loop {
            let op = if self.take("&&") {
                " && "
            } else if self.take("||") {
                " || "
            } else if self.rest.starts_with(['&', '|']) {
                return self.error("use `&&` for boolean AND or `||` for boolean OR");
            } else {
                return Ok(result);
            };
            result.push_str(op);
            result.push_str(&self.comparison(depth, allow_equality, false)?);
        }
    }

    fn comparison(&mut self, depth: usize, allow_equality: bool, first: bool) -> Parsed<String> {
        let left = self.arithmetic(depth, first.then_some(allow_equality))?;
        // Keep the outer === of test(actual === expected) for the test parser.
        for op in ["===", "!==", "<=", ">=", "<", ">"] {
            if op == "===" && !allow_equality && self.rest.starts_with(op) {
                return Ok(left);
            }
            if self.rest.starts_with(op) {
                let left = self.read_slice(left);
                self.expect(op)?;
                let right = self.arithmetic(depth, None)?;
                let right = self.read_slice(right);
                let checked = match op {
                    "===" => "==",
                    "!==" => "!=",
                    _ => op,
                };
                return Ok(format!("({left} {checked} {right})"));
            }
        }
        if self.rest.starts_with("==") || self.rest.starts_with("!=") {
            return self.error("use `===` or `!==` to compare values of the same type");
        }
        if allow_equality && self.rest.starts_with('=') && !self.rest.starts_with("=>") {
            return self
                .error("use `===` to compare values. Use `=` only in a separate assignment");
        }
        Ok(left)
    }

    // Multiplication has higher precedence than addition. For programs with
    // text, BlastoAdd permits only matching integers or two strings. A numeric
    // repair still goes through the original arithmetic-only parser.
    fn arithmetic(&mut self, depth: usize, fallback: Option<bool>) -> Parsed<String> {
        let mut result = self.product(depth, fallback)?;
        while self.rest.starts_with(['+', '-']) {
            if self.rest.starts_with("++") || self.rest.starts_with("--") {
                return self.error("put ++ or -- in a separate update statement");
            }
            let operator = self.offset();
            let add = self.take("+");
            if !add {
                self.expect("-")?;
            }
            let right = self.product(depth, None)?;
            self.has_addition |= add;
            if self.owned && !self.numeric_only && (add || self.uses.float) {
                let function = if add { "add" } else { "minus" };
                result = format!("blasto_{function}({result}, {right})");
            } else {
                result.push_str(if add { " + " } else { " - " });
                result.push_str(&right);
            }
            result = self.mark_operator(operator, result);
        }
        Ok(result)
    }

    // Give each checked CLI operation its own panic site, even in a / b / c.
    pub(super) fn operator_marker(&self, offset: usize) -> Option<String> {
        let function = self.cli_function?;
        let (line, column) = self.location(offset);
        let row = self.unit.map_or(line, |file| line - file.line + 1);
        Some(format!("\0!{function}:{row}:{column}\0"))
    }

    pub(super) fn mark_operator(&self, offset: usize, result: String) -> String {
        let Some(marker) = self.operator_marker(offset) else {
            return result;
        };
        format!("({{{marker}{result}}})")
    }

    fn product(&mut self, depth: usize, fallback: Option<bool>) -> Parsed<String> {
        let mut result = self.atom(depth, fallback)?;
        while let Some(op @ ('*' | '/' | '%')) = self.rest.chars().next() {
            let operator = self.offset();
            self.rest = &self.rest[1..];
            self.skip();
            let right = self.atom(depth, None)?;
            result = if self.uses.float && self.owned {
                let function = match op {
                    '*' => "times",
                    '/' => "divide",
                    _ => "remainder",
                };
                format!("blasto_{function}({result}, {right})")
            } else {
                format!("{result} {op} {right}")
            };
            result = self.mark_operator(operator, result);
        }
        Ok(result)
    }

    fn list(&mut self, depth: usize, ty: Option<&str>) -> Parsed<String> {
        if self.rest.starts_with(']') {
            return self.error("give an empty array a type, as in `const items: string[] = [];`");
        }
        // Bound the storage for literals even across many let bindings. List
        // values borrow fixed arrays, so copying a name only copies a reference.
        let mut values = Vec::new();
        loop {
            if values.len() == 64 {
                return self.error("a list supports at most 64 items");
            }
            if self.list_items == 1024 {
                return self.error("a program supports at most 1024 list items");
            }
            self.list_items += 1;
            values.push(self.item(depth + 1, ty)?);
            if self.take("]") {
                break;
            }
            self.expect(",")?;
            if self.take("]") {
                break;
            }
        }
        Ok(format!("blasto_list([{}])", values.join(", ")))
    }

    pub(super) fn atom(&mut self, depth: usize, fallback: Option<bool>) -> Parsed<String> {
        self.postfix(depth, fallback, None)
    }

    pub(super) fn guarded_read(&mut self, depth: usize, guard: Guard) -> Parsed<String> {
        if depth == 0 {
            self.terms = 0;
        }
        self.postfix(depth, None, Some(guard))
    }

    // Only the final operation can select the else branch. Parse the
    // receiver once and preserve strict checks on all earlier reads.
    fn postfix(
        &mut self,
        depth: usize,
        fallback: Option<bool>,
        guard: Option<Guard>,
    ) -> Parsed<String> {
        self.term(depth)?;
        let receiver_start = self.offset();
        let std_call = self.at_std_call() || self.at_bytes_call();
        let mut value = if self.mode != Mode::Replacement && self.starts_float_conversion() {
            self.ident()?;
            let converted = self.float_conversion(depth + 1)?;
            if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                return Ok(converted);
            }
            if self.rest.starts_with("??") {
                return self.fallback(converted, depth, fallback);
            }
            self.require_float(receiver_start, &converted)
        } else if guard == Some(Guard::Lookup) {
            if self.at_word("JSON.parse") {
                return self.error(
                    "give JSON.parse an interface or array type, as in `if (const ticket: Ticket = JSON.parse(saved))`",
                );
            }
            if let Some(ty) = self.look_ahead().ident().ok().and_then(conversion) {
                self.ident()?;
                let converted = self.integer_conversion(ty, depth + 1)?;
                if self.rest.starts_with(')') {
                    return Ok(format!("{converted}.ok()"));
                }
                self.require_integer(receiver_start, ty, &converted)
            } else {
                self.primary(depth)?
            }
        } else {
            self.primary(depth)?
        };
        if self.mode == Mode::Replacement {
            return Ok(value);
        }
        if let Some(read) = self.std_result.take().filter(|_| std_call) {
            // An if binding also gets the reason. A fallback needs only the miss.
            if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                self.std_guard = true;
                return Ok(read);
            }
            if self.rest.starts_with("??") {
                return self.fallback(format!("{read}.ok()"), depth, fallback);
            }
        }
        // The field that `value` copies. Reading a part of it needs no copy of
        // everything around that part.
        let mut place: Option<String> = None;
        while self.rest.starts_with(['.', '[']) {
            self.term(depth)?;
            value = self.read_slice(value);
            let field = place.take();
            let viewed = match &field {
                Some(field) => format!("(&{field})"),
                None => value.clone(),
            };
            let bracket = self.offset();
            if self.take("[") {
                self.list_ops = true;
                value = viewed;
                let index = self.expression(depth + 1)?;
                self.expect("]")?;
                value = self.item_view(value);
                if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                    return Ok(format!("blasto_try_at({value}, {index})"));
                }
                if self.rest.starts_with("??") {
                    let read = format!("blasto_try_at({value}, {index})");
                    return self.fallback(read, depth, fallback);
                }
                if self.rest.starts_with("?.") {
                    return self.error_with_hint(
                        "optional chaining with `?.` is unsupported after an array index",
                        Hint::OptionalIndex,
                    );
                }
                value = self.mark_operator(bracket, format!("blasto_at({value}, {index})"));
            } else {
                self.expect(".")?;
                let start = self.rest;
                let property = self.ident()?;
                let path = &self.source[receiver_start..self.token_end];
                if self.take("(") {
                    if property == "split" && guard == Some(Guard::Split) {
                        let separator = self.expression(depth + 1)?;
                        self.take(",");
                        self.expect(")")?;
                        let split = format!("blasto_text_split({value}, {separator})");
                        if self.rest.starts_with(')') {
                            return Ok(format!("{split}.ok()"));
                        }
                        let required = self.require_split(start, &split);
                        value = format!("&({required})[..]");
                    } else if matches!(property, "find" | "findLast") {
                        let read = self.array_callback(viewed, property, depth + 1)?;
                        if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                            return Ok(read);
                        }
                        if self.rest.starts_with("??") {
                            return self.fallback(read, depth, fallback);
                        }
                        if self.rest.starts_with("?.") {
                            return self.error_with_hint(
                                format!("optional chaining with `?.` is unsupported after `.{property}()`"),
                                Hint::OptionalMatch,
                            );
                        }
                        self.rest = start;
                        return self.error_with_hint(
                            format!("handle a missing .{property}() match with `??` or `if (const item = ...)`"),
                            Hint::MissingMatch,
                        );
                    } else if property == "at" {
                        let helper = path.strip_suffix(".at").is_some_and(|name| {
                            self.bindings.contains(&name) && !crate::builtins::is_namespace(name)
                        });
                        let calls = self.calls.len();
                        let refs = self.helper_refs.len();
                        let args = self.call_arguments(depth)?;
                        let guarded = guard == Some(Guard::Lookup) && self.rest.starts_with(')');
                        if !guarded && !self.rest.starts_with("??") {
                            if self.rest.starts_with("?.") {
                                return self.error_with_hint(
                                    "optional chaining with `?.` is unsupported after `.at()`",
                                    Hint::ListAt,
                                );
                            }
                            // Before list.at, a bare call could name a dotted helper,
                            // even when the prefix also named a local. Check forward
                            // declarations on the signature pass.
                            if helper && self.signatures.is_none() {
                                self.needs_text = true;
                                continue;
                            }
                            if helper && self.signatures.is_some_and(|all| all.contains_key(path)) {
                                self.helper_refs
                                    .insert(refs, (path.to_owned(), receiver_start));
                                if self.mode == Mode::Documentation {
                                    self.calls.insert(calls, path.to_owned());
                                }
                                value = self.helper_call(path, "", args);
                                continue;
                            }
                            self.rest = start;
                            return self.error_with_hint(
                                "handle a missing .at() item with `??` or `if (const item = ...)`",
                                Hint::ListAt,
                            );
                        }
                        let [(index, _)] = args.as_slice() else {
                            self.rest = start;
                            return self
                                .error_with_hint("`.at()` needs one position", Hint::ListAt);
                        };
                        self.list_ops = true;
                        value = self.item_view(viewed);
                        let read = format!("blasto_list_at({value}, {index})");
                        if guarded {
                            return Ok(read);
                        }
                        return self.fallback(read, depth, fallback);
                    } else if crate::builtins::is_recent(property) && self.signatures.is_none() {
                        // This can still be a helper such as `menu.sort(1, 2)`.
                        // The next pass knows, so only read past the inputs.
                        self.skip_inputs(property, depth)?;
                        if matches!(property, "flatMap" | "sortBy")
                            || crate::builtins::is_array_copy(property)
                        {
                            self.temporary_list =
                                Some((receiver_start..self.token_end, String::new()));
                        }
                        if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                            return Ok(value);
                        }
                        if self.rest.starts_with("??") {
                            return self.fallback(value, depth, fallback);
                        }
                    } else if property == "indexOf" {
                        self.needs_text = true;
                        let wanted = self.item(depth + 1, None)?;
                        self.take(",");
                        self.expect(")")?;
                        let read = format!("({viewed}).blasto_index_of({wanted})");
                        if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                            return Ok(read);
                        }
                        if self.rest.starts_with("??") {
                            return self.fallback(read, depth, fallback);
                        }
                        self.rest = start;
                        return self.error_with_hint(
                            "handle a missing .indexOf() match with `??` or `if (const position = ...)`",
                            Hint::MissingMatch,
                        );
                    } else if property == "charAt" {
                        self.needs_text = true;
                        let index = self.expression(depth + 1)?;
                        self.expect(")")?;
                        let read = format!("blasto_char_at(&({value}), {index})");
                        if guard == Some(Guard::Lookup) && self.rest.starts_with(')') {
                            return Ok(read);
                        }
                        if self.rest.starts_with("??") {
                            return self.fallback(read, depth, fallback);
                        }
                        let message = "string index out of bounds";
                        value = if self.cli_function.is_some() {
                            // Mark expect itself, even when the receiver or index has other sites.
                            let call = format!(r#"Option::expect({read}, "{message}")"#);
                            self.mark_operator(self.source.len() - start.len(), call)
                        } else {
                            format!(r#"{read}.expect("{message}")"#)
                        };
                    } else if is_collection_method(property)
                        && (self.signatures.is_none() || self.uses.collections)
                    {
                        // `delete` needs the name itself to change its contents.
                        let receiver = if property == "delete" { value } else { viewed };
                        let call = self
                            .collection_method(receiver, property, start, depth, fallback, guard)?;
                        match call {
                            Ok(read) => value = read,
                            Err(finished) => return Ok(finished),
                        }
                    } else {
                        let borrows = crate::builtins::is_array_callback(property)
                            || crate::builtins::is_array_copy(property)
                            || matches!(property, "includes" | "contains" | "join" | "slice");
                        let receiver = if borrows { viewed } else { value };
                        value = self.method(receiver, property, depth + 1, start)?;
                        if matches!(
                            property,
                            "map" | "parallelMap" | "filter" | "split" | "flatMap" | "sortBy"
                        ) || crate::builtins::is_array_copy(property)
                        {
                            self.temporary_list = Some((
                                receiver_start..self.token_end,
                                format!("BlastoSelection::Copied({value})"),
                            ));
                            value = format!("&({value})[..]");
                        }
                    }
                } else if property == "length" {
                    self.needs_text = true;
                    value = format!("({viewed}).blasto_length()");
                } else if property == "size" && self.uses.collections {
                    value = format!("({viewed}).blasto_size()");
                } else if self.uses.nested && self.owned {
                    let whole =
                        field.unwrap_or_else(|| match value.strip_suffix(".blasto_read()") {
                            Some(name) if name.chars().all(ident_char) => name.to_owned(),
                            _ => value,
                        });
                    let field = format!("({whole}).field_{property}");
                    value = format!("Clone::clone(&{field})");
                    place = Some(field);
                } else {
                    value = format!("Clone::clone(&({value}).field_{property})");
                }
            }
        }
        match guard {
            Some(Guard::Split) => {
                self.error("finish the guarded array read with `.split(separator)`")
            }
            Some(Guard::Lookup) => self.error(
                "use an index, .at(), .charAt(), .find(), .findLast(), .indexOf(), .get() or a number conversion in this guard",
            ),
            None => Ok(value),
        }
    }

    // Only the first operand of a comparison may start a fallback. A
    // top-level test still owns its === separator. Unparenthesized && / ||
    // cannot be mixed with ??, and a ternary selects on the whole result.
    pub(super) fn fallback(
        &mut self,
        read: String,
        depth: usize,
        equality: Option<bool>,
    ) -> Parsed<String> {
        let Some(allow_equality) = equality else {
            return self.error("put the read and fallback in parentheses, as in `(items[i] ?? 0)`");
        };
        self.expect("??")?;
        self.handles_failure = true;
        let default = match self.empty_list()? {
            Some(empty) => empty,
            None => {
                let default = self.comparison(depth + 1, allow_equality, true)?;
                self.stored(self.read_slice(default))
            }
        };
        if self.rest.starts_with("&&") || self.rest.starts_with("||") {
            return self.error("use parentheses when combining ?? with && or ||");
        }
        // Evaluate the index and the receiver once, and the default only if missing.
        Ok(format!("{read}.unwrap_or_else(|| {default})"))
    }

    fn term(&mut self, depth: usize) -> Parsed<()> {
        self.terms += 1;
        if depth > 64 || self.terms > 256 {
            return self.error("expression too complex; split it into const bindings");
        }
        Ok(())
    }

    // Determine the value type before a list reader coerces a fixed-size
    // array reference to a slice. Both strict and guarded reads use this path.
    pub(super) fn variable(&self, name: &str) -> String {
        if self.owned {
            format!("v_{name}.blasto_read()")
        } else {
            format!("v_{name}")
        }
    }

    fn require_integer(&self, offset: usize, ty: &str, converted: &str) -> String {
        let message = format!("invalid decimal or integer out of range for {ty}");
        if self.cli_function.is_some() {
            // Put expect itself at the marked column, even if its argument
            // contains another marked call. Discard the conversion error.
            let call = format!("Option::<{ty}>::expect({converted}.ok(), \"{message}\")");
            return self.mark_operator(offset, call);
        }
        format!("{converted}.expect(\"{message}\")")
    }

    // Parentheses and signs can surround a single literal. Keep it intact
    // for signed minima and the i128 suffix used by integer conversions.
    pub(super) fn decimal_literal_end(value: &str) -> Option<usize> {
        let prefix = value.trim_end_matches(')');
        let digits = prefix.trim_start_matches(['(', '-', ' ']);
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then_some(prefix.len())
    }

    fn integer_conversion(&mut self, ty: &str, argument_depth: usize) -> Parsed<String> {
        self.expect("(")?;
        let mut value = self.expression(argument_depth)?;
        self.expect(")")?;
        // A lone decimal literal would otherwise default to i32.
        if let Some(end) = Self::decimal_literal_end(&value) {
            value.insert_str(end, "i128");
        }
        if self.numeric_only {
            return Ok(format!("std::convert::TryInto::<{ty}>::try_into({value})"));
        }
        self.conversions = true;
        Ok(format!("BlastoInteger::<{ty}>::blasto_integer({value})"))
    }

    pub(super) fn primary(&mut self, depth: usize) -> Parsed<String> {
        let start = self.offset();
        if self.mode != Mode::Replacement && self.take("[") {
            let ty = self.take_hint(start);
            let ty = ty.as_deref().and_then(|ty| ty.strip_suffix("[]"));
            let items = self.list(depth, ty)?;
            self.temporary_list = Some((
                start..self.token_end,
                format!("BlastoSelection::Fixed(Box::new({items}))"),
            ));
            return Ok(format!("&{items}"));
        }
        if self.take("(") {
            let inner_start = self.offset();
            let inner = self.initializer(depth + 1)?;
            let owner = self.take_list_owner(inner_start);
            let slice = self.last_slice == Some(self.token_end);
            self.expect(")")?;
            self.temporary_list = owner.map(|value| (start..self.token_end, value));
            if slice {
                self.last_slice = Some(self.token_end);
            }
            return Ok(format!("({inner})"));
        }
        if self.rest.starts_with("--") || self.rest.starts_with("++") {
            return self.error("put ++ or -- in a separate update statement");
        }
        if self.take("-") {
            let value = format!("- {}", self.atom(depth + 1, None)?);
            if Self::decimal_literal_end(&value).is_some() {
                return Ok(value);
            }
            let value = if self.uses.float && self.owned {
                format!("blasto_negate({})", &value[2..])
            } else {
                value
            };
            return Ok(self.mark_operator(start, value));
        }
        if self.mode != Mode::Replacement && self.take("!") {
            // A bare Rust ! would also accept integers as a bitwise complement.
            return Ok(format!(
                "<bool as std::ops::Not>::not({})",
                self.atom(depth + 1, None)?
            ));
        }
        if self.mode != Mode::Replacement && self.take("{") {
            let ty = self.take_hint(start);
            return self.object_literal(depth, ty.as_deref());
        }
        if self.rest.starts_with('`') && self.mode != Mode::Replacement {
            return self.template_string(depth);
        }
        if self.rest.starts_with(['"', '\'']) {
            let literal = self.string()?;
            return Ok(if self.owned {
                format!("String::from({literal})")
            } else {
                literal
            });
        }
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            if self.mode != Mode::Replacement {
                if let Some(value) = self.float_literal()? {
                    return Ok(value);
                }
            }
            return Ok(self.consume_while(|c| c.is_ascii_digit()).to_owned());
        }
        if self.rest.starts_with('?') {
            if self
                .rest
                .strip_prefix("?body")
                .is_some_and(|s| !s.starts_with(ident_char))
            {
                return self.error_with_hint("unresolved expression hole", Hint::Body);
            }
            return self.error("unresolved expression hole");
        }
        if self.rest.is_empty()
            || self
                .rest
                .starts_with([')', '}', '{', ';', ',', '&', '|', '='])
        {
            return self.error("expected an expression");
        }
        if self.at_rust_block() {
            return self.rust_value();
        }
        if self.mode != Mode::Replacement {
            if self.at_new_collection() {
                return self.new_collection(depth);
            }
            if self.at_match() {
                return self.match_expression(depth);
            }
        }
        let start = self.rest;
        let name = self.ident()?;
        if self.mode != Mode::Replacement {
            if self.at_float_conversion(name) {
                let converted = self.float_conversion(depth + 1)?;
                return Ok(self.require_float(self.source.len() - start.len(), &converted));
            }
            if let Some(choice) = self
                .known_enum(name)
                .filter(|_| !self.bindings.contains(&name))
            {
                if let Some(value) = self.variant_value(choice, start, depth)? {
                    return Ok(value);
                }
            }
        }
        if let Some(ty) = conversion(name) {
            let converted = self.integer_conversion(ty, depth + 1)?;
            return Ok(self.require_integer(self.source.len() - start.len(), ty, &converted));
        }
        if self.mode != Mode::Replacement && matches!(name, "true" | "false") {
            return Ok(name.to_owned());
        }
        if keyword(name) {
            self.rest = start;
            return self.error(format!("`{name}` cannot be used in an expression"));
        }
        // A property or a familiar method is consumed by the postfix parser.
        // A dotted helper call remains a single symbol for docs and repair.
        let mut types = String::new();
        let (name, builtin) = if self.rest.starts_with('.') && self.is_dotted_call() {
            let mut probe = self.look_ahead();
            probe.expect(".")?;
            let member = probe.ident()?;
            // A local can share a library name. Resolve html.charAt(i) as
            // an instance method while leaving html.escape(text) static.
            if crate::builtins::is_method(member)
                && self.bindings.contains(&name)
                && !(self.collect_edits && member == "length")
                && (member != "parallelMap" || self.parallel_callback_start(probe))
                && !(crate::builtins::is_recent(member)
                    && self.helper_exists(&format!("{name}.{member}")))
            {
                return Ok(self.variable(name));
            }
            if is_collection_method(member)
                && self.bindings.contains(&name)
                && !self.helper_exists(&format!("{name}.{member}"))
            {
                return Ok(self.variable(name));
            }
            if crate::builtins::is_namespace(name) {
                let qualified = format!("{name}.{member}");
                self.expect(".")?;
                self.ident()?;
                if qualified == "JSON.parse" {
                    self.rest = start;
                    return self.error("give JSON.parse an interface or array type, as in `const items: string[] = JSON.parse(saved);`");
                }
                let Some(entry) = crate::builtins::static_function(&qualified) else {
                    self.rest = start;
                    return self.error(format!("unknown library function `{qualified}`"));
                };
                self.builtins = true;
                self.encodes_json |= qualified == "JSON.stringify";
                self.needs_text |= name != "Math";
                self.expect("(")?;
                (entry.name, Some(entry))
            } else if matches!(member, "trySet" | "tryPush" | "tryRemove")
                && self.bindings.contains(&name)
            {
                return self.error("use a guarded array update only in an if condition");
            } else {
                let full = self.qualified_helper(name)?;
                types = self.call_types(full)?;
                self.expect("(")?;
                (full, None)
            }
        } else if self.rest.starts_with('<')
            && !self.bindings.contains(&name)
            && self.at_type_arguments()
        {
            types = self.call_types(name)?;
            self.expect("(")?;
            (name, None)
        } else if self.take("(") {
            (name, None)
        } else {
            return Ok(self.variable(name));
        };
        if self.mode == Mode::Replacement {
            self.rest = start;
            return self.error("only integer conversions can be called in a replacement");
        }
        if builtin.is_some_and(|entry| entry.name == "html.template") {
            let literal = self.rest;
            if !literal.starts_with(['"', '\'', '`']) {
                return self.error("html.template requires one string literal");
            }
            let value = self.string_value()?;
            self.expect(")")?;
            let template = match crate::template::compile(&value) {
                Ok(template) => template,
                Err(message) => {
                    self.rest = literal;
                    let hint = match message {
                        "missing closing HTML tag, endif or endfor"
                        | "unfinished HTML tag"
                        | "expected }} after the name"
                        | "expected %} after the directive"
                        | "match opening and closing tags within each template block" => {
                            Hint::TemplateTags
                        }
                        _ => Hint::None,
                    };
                    return self.error_with_hint(format!("html.template: {message}"), hint);
                }
            };
            self.template_loops |= template.loops;
            return Ok(template.rust);
        }
        if let Some(function) = self.std_function(name).filter(|_| builtin.is_none()) {
            return self.std_call(function, self.source.len() - start.len(), depth);
        }
        if let Some(function) = self.rust_function(name).filter(|_| builtin.is_none()) {
            return self.rust_call(function, self.source.len() - start.len(), depth);
        }
        if builtin.is_none() {
            self.note_helper(name, self.source.len() - start.len());
        }
        let args = self.call_arguments(depth)?;
        if self.collect_edits && builtin.is_none() && name.contains('.') {
            self.suggest_call(name, self.source.len() - start.len());
        }
        if let Some(entry) = builtin {
            if entry.inputs.len() != args.len() {
                self.rest = start;
                return self.error_with_hint(
                    format!(
                        "{} expects {} arguments",
                        entry.public_name(),
                        entry.inputs.len()
                    ),
                    Hint::ArgumentCount,
                );
            }
            let implementation = match entry.name.strip_prefix("math.") {
                Some(name @ ("abs" | "min" | "max" | "clamp")) if self.uses.float => {
                    format!("number_{name}")
                }
                _ => entry.name.replace('.', "_"),
            };
            let call = format!(
                "blasto_{implementation}({})",
                args.into_iter()
                    .map(|(arg, _)| arg)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if let Some(member) = entry.name.strip_prefix("bytes.") {
                let member = entry
                    .public_name()
                    .split_once('.')
                    .map_or(member, |(_, m)| m);
                return Ok(self.bytes_call(member, call, self.source.len() - start.len()));
            }
            self.uses.float |= matches!(
                entry.name,
                "math.floor" | "math.ceil" | "math.round" | "math.trunc" | "math.sqrt"
            );
            self.needs_text |= self.uses.float;
            if matches!(entry.name, "math.abs" | "math.clamp" | "math.sqrt") {
                return Ok(self.mark_operator(self.source.len() - start.len(), call));
            }
            return Ok(call);
        }
        Ok(self.helper_call(name, &types, args))
    }

    // A local and a dotted helper can share the same name. Resolve record
    // borrowing only after the closing parenthesis distinguishes a helper
    // call from a guarded list read.
    fn helper_call(&self, name: &str, types: &str, args: Vec<(String, &str)>) -> String {
        let signature = self.signatures.and_then(|all| all.get(name));
        let args = args
            .into_iter()
            .enumerate()
            .map(|(i, (arg, source))| {
                let is = |kinds: fn(&HelperSignature) -> &Vec<bool>| {
                    signature.is_some_and(|sig| kinds(sig).get(i) == Some(&true))
                };
                if is(|sig| &sig.borrow) {
                    Self::record_argument(arg, source)
                } else if is(|sig| &sig.lists) {
                    self.nested_view(arg)
                } else if is(|sig| &sig.open) {
                    self.stored(arg)
                } else {
                    arg
                }
            })
            .collect::<Vec<_>>();
        format!("{}{types}({})", rust_helper(name), args.join(", "))
    }

    pub(super) fn call_arguments(&mut self, depth: usize) -> Parsed<Vec<(String, &'a str)>> {
        let mut args = Vec::new();
        if !self.take(")") {
            loop {
                let start = self.offset();
                let arg = self.expression(depth + 1)?;
                args.push((arg, &self.source[start..self.token_end]));
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
                if self.take(")") {
                    break;
                }
            }
        }
        Ok(args)
    }

    pub(super) fn string(&mut self) -> Parsed<String> {
        // One escaped Rust literal keeps source line mappings intact.
        Ok(format!("{:?}", self.string_value()?))
    }

    // Preserve qualified calls like list.parallelMap(price, 2) when list
    // also names a local. A callback must be an arrow or a helper, never
    // a local value. Inspect only the first argument's opening tokens.
    fn parallel_callback_start(&self, mut probe: Parser<'_>) -> bool {
        if !probe.take("(") {
            return false;
        }
        let parens = probe.take("(");
        let Ok(first) = probe.name() else {
            return false;
        };
        if parens {
            return probe.take(":") || (probe.take(")") && probe.take("=>"));
        }
        if probe.take("=>") {
            return true;
        }
        if self.bindings.contains(&first) {
            return false;
        }
        if probe.take(".") && probe.name().is_err() {
            return false;
        }
        probe.rest.starts_with([',', ')'])
    }

    fn slice_marker(&self, offset: usize) -> String {
        let (line, column) = self.location(offset);
        format!("\0{line}:{column}\0")
    }

    fn slice_position(&mut self, depth: usize) -> Parsed<String> {
        let start = self.offset();
        let mut probe = self.look_ahead();
        let mut groups = 0;
        while groups < 64 && probe.take("(") {
            groups += 1;
        }
        let token = start + probe.offset();
        probe.take("-");
        let digits = probe.consume_while(|c| c.is_ascii_digit());
        if !digits.is_empty()
            && probe
                .rest
                .strip_prefix('.')
                .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
        {
            self.rest = &self.source[token..];
            return self
                .error_with_hint("a `.slice()` position must be a whole number", Hint::Slice);
        }
        let mut value = self.expression(depth)?;
        // For a grouped literal rustc can point at the outer parentheses
        // (negation) or at the digits (overflow). Map both to the token.
        if groups > 0
            && !digits.is_empty()
            && (0..groups).all(|_| probe.take(")"))
            && start + probe.token_end == self.token_end
        {
            let marker = self.slice_marker(token);
            value.insert_str(groups, &marker);
            return Ok(format!("{marker}{value}"));
        }
        Ok(format!("{}{value}", self.slice_marker(start)))
    }

    // Map the call that raises the split error. A final guarded split
    // consumes the Result directly, even after an earlier strict split.
    fn require_split(&self, start: &str, split: &str) -> String {
        self.mark_operator(
            self.source.len() - start.len(),
            format!("blasto_require({split})"),
        )
    }

    fn method(
        &mut self,
        receiver: String,
        method: &str,
        depth: usize,
        start: &'a str,
    ) -> Parsed<String> {
        self.needs_text = true;
        if method == "parallelMap" {
            if matches!(self.mode, Mode::Server | Mode::Browser) {
                self.rest = start;
                return self
                    .error("parallelMap requires a native CLI program. Use .map() on this target");
            }
            let location = self.location(self.source.len() - start.len());
            self.parallel_at.get_or_insert(location);
        }
        if crate::builtins::is_array_callback(method) {
            return self.array_callback(receiver, method, depth);
        }
        if crate::builtins::is_array_copy(method) {
            return self.array_copy(receiver, method, depth, start);
        }
        let mut args = Vec::new();
        while !self.take(")") {
            if method == "slice" && (args.len() >= 2 || self.rest.starts_with(',')) {
                return self
                    .error_with_hint("`.slice(start, end)` needs two positions", Hint::Slice);
            }
            if args.len() >= 2 {
                return self.error(format!("too many arguments to `.{method}()`"));
            }
            args.push(if method == "slice" {
                self.slice_position(depth)?
            } else {
                self.expression(depth)?
            });
            if self.take(")") {
                break;
            }
            self.expect(",")?;
        }
        if method == "split" && args.len() == 1 {
            let split = format!("blasto_text_split({receiver}, {})", args[0]);
            return Ok(self.require_split(start, &split));
        }
        if matches!(method, "includes" | "contains") && args.len() == 1 {
            let value = self.stored(args.remove(0));
            return Ok(format!("({receiver}).blasto_includes({value})"));
        }
        if method == "toString" {
            if !args.is_empty() {
                self.rest = start;
                return self.error("use `.toString()` without arguments");
            }
            self.builtins = true;
            return Ok(format!("blasto_to_string(&({receiver}))"));
        }
        if method == "join" && args.len() <= 1 {
            self.builtins = true;
            let separator = args.first().map_or("String::from(\",\")", String::as_str);
            let receiver = self.nested_view(receiver);
            let call = format!("blasto_text_join({receiver}, {separator})");
            return Ok(self.mark_operator(self.source.len() - start.len(), call));
        }
        if method == "length" {
            self.rest = start;
            return self.error("length is a property. Write `items.length` without parentheses");
        }
        let Some(entry) = crate::builtins::method(method) else {
            self.rest = start;
            let hint = match method {
                "upper" | "lower" | "to_ascii_uppercase" | "to_ascii_lowercase" => Hint::TextCase,
                "strip" => Hint::Trim,
                _ => Hint::None,
            };
            return self.error_with_hint(format!("unknown method `.{method}()`. Run `blasto doc --builtins` for the available methods"), hint);
        };
        if matches!(method, "padStart" | "padEnd") && args.len() == 1 {
            args.push("String::from(\" \")".into());
        }
        if entry.inputs.len() != args.len() + 1 {
            self.rest = start;
            if method == "slice" {
                return self
                    .error_with_hint("`.slice(start, end)` needs two positions", Hint::Slice);
            }
            return self.error_with_hint(
                format!("`.{method}()` expects {} arguments", entry.inputs.len() - 1),
                Hint::ArgumentCount,
            );
        }
        self.builtins = true;
        if method == "slice" {
            self.last_slice = Some(self.token_end);
            let marker = self.slice_marker(self.source.len() - start.len());
            return Ok(format!(
                "({receiver}).{marker}blasto_slice({}, {})",
                args[0], args[1]
            ));
        }
        args.insert(0, receiver);
        let call = format!(
            "blasto_{}({})",
            entry.name.replace('.', "_"),
            args.join(", ")
        );
        if matches!(
            method,
            "substr" | "repeat" | "replaceAll" | "replace" | "padStart" | "padEnd"
        ) {
            return Ok(self.mark_operator(self.source.len() - start.len(), call));
        }
        Ok(call)
    }

    fn note_helper(&mut self, name: &str, offset: usize) {
        self.helper_refs.push((name.to_owned(), offset));
        if self.mode == Mode::Documentation {
            self.calls.push(name.to_owned());
        }
    }

    // A callback name is a static call to a declared helper. Never resolve a
    // local value or a method on an object as a function.
    fn named_callback(&mut self, method: &str, arity: usize) -> Parsed<String> {
        let start = self.rest;
        let offset = self.offset();
        let prefix = self.name()?;
        if self.bindings.contains(&prefix) {
            self.rest = start;
            return self.error(format!(
                "`{prefix}` is a local value here. Use a distinct helper name or an arrow"
            ));
        }
        let name = if self.rest.starts_with('.') {
            if crate::builtins::is_namespace(prefix) {
                self.rest = start;
                return self.error(
                    "wrap a library function in an arrow, as in `numbers.map(n => Math.abs(n))`",
                );
            }
            self.qualified_helper(prefix)?
        } else {
            prefix
        };
        if !self.rest.starts_with([',', ')']) {
            self.rest = start;
            return self.error(format!(
                "pass `{name}` to `{method}` without calling it, or use an arrow"
            ));
        }
        if self.std_function(name).is_some() || self.rust_function(name).is_some() {
            self.rest = start;
            return self.error(format!(
                "wrap an imported library function in an arrow, as in `items.{method}(item => {name}(item))`"
            ));
        }
        self.note_helper(name, offset);
        let Some(helpers) = self.signatures else {
            // Array callbacks always request the second pass. By then later
            // declarations are known, including which arguments to borrow.
            return Ok(rust_helper(name));
        };
        let Some(sig) = helpers.get(name) else {
            self.rest = start;
            return self.error(format!(
                "unknown function `{name}`. Define or import it in this file or pass an arrow to `{method}`"
            ));
        };
        if sig.borrow.len() != arity {
            self.rest = start;
            let expected = if method == "zip" {
                "two parameters (first, second)"
            } else if arity == 2 {
                "two parameters (total, item)"
            } else {
                "one parameter (item)"
            };
            return self.error(format!(
                "`{method}` needs a helper with {expected}. Check `{name}`"
            ));
        }
        if sig.lists.contains(&true) && !self.uses.nested {
            self.rest = start;
            return self.error(format!(
                "`{name}` takes a list. Choose a helper that handles one item at a time for `{method}`"
            ));
        }
        if matches!(
            method,
            "filter" | "some" | "every" | "any" | "all" | "find" | "findLast"
        ) && !sig.returns_boolean
        {
            self.rest = start;
            return self.error(format!(
                "`{method}` needs a helper that returns boolean. Check `{name}`"
            ));
        }
        let helper = rust_helper(name);
        if !sig.borrow.contains(&true) && !sig.lists.contains(&true) {
            return Ok(helper);
        }
        let params = &["blasto_arg0", "blasto_arg1"][..arity];
        let args = params
            .iter()
            .zip(sig.borrow.iter().zip(&sig.lists))
            .map(|(arg, (borrow, list))| {
                if *borrow {
                    format!("&{arg}")
                } else if *list {
                    format!("&{arg}[..]")
                } else {
                    arg.to_string()
                }
            })
            .collect::<Vec<_>>();
        Ok(format!(
            "|{}| {helper}({})",
            params.join(", "),
            args.join(", ")
        ))
    }

    // Arrow bodies are ordinary checked expressions. The only generated closure
    // identifiers are prefixed, validated parameter names. A callback cannot
    // mutate a captured value, start a statement or run code supplied as data.
    fn arrow_callback(&mut self, arity: usize, depth: usize, stored: bool) -> Parsed<String> {
        let parens = self.take("(");
        let mut names = Vec::new();
        let mut params = Vec::new();
        if !parens && arity == 2 {
            return self.error("use `items.reduce((sum, item) => sum + item, 0)`");
        }
        for index in 0..arity {
            if index != 0 {
                self.expect(",")?;
            }
            let name = self.name()?;
            if names.contains(&name) {
                return self.error("give each callback parameter a different name");
            }
            names.push(name);
            let annotation = if parens && self.take(":") {
                format!(": {}", rust_type(&self.ty(Place::Item)?, true))
            } else {
                String::new()
            };
            params.push(format!("v_{name}{annotation}"));
        }
        if parens {
            self.expect(")")?;
        }
        self.expect("=>")?;
        let outer = self.bindings.len();
        self.bindings.extend(names);
        let result = |parser: &mut Self| {
            if stored {
                parser.item(depth, None)
            } else {
                parser.expression(depth)
            }
        };
        let body = if self.take("{") {
            self.expect("return")?;
            let result = result(self)?;
            self.take(";");
            self.expect("}")?;
            result
        } else {
            result(self)?
        };
        self.bindings.truncate(outer);
        Ok(format!("|{}| {body}", params.join(", ")))
    }

    fn array_callback(&mut self, receiver: String, method: &str, depth: usize) -> Parsed<String> {
        self.needs_text = true;
        self.template_loops = true;
        let arity = if method == "reduce" { 2 } else { 1 };
        let stored = matches!(method, "map" | "parallelMap" | "reduce" | "flatMap");
        if method == "flatMap" {
            self.nest();
        }
        let mut probe = self.look_ahead();
        let callback = if probe.ident().is_ok() && !probe.rest.starts_with("=>") {
            if method == "flatMap" {
                return self.error("give flatMap an arrow with an array as its result, as in `orders.flatMap(order => order.items)`");
            }
            self.named_callback(method, arity)?
        } else {
            self.arrow_callback(arity, depth, stored)?
        };
        // Charge the same budget used by for...of. Build bounded outputs via
        // BlastoList, and pass shared slices to subsequent operations.
        let receiver = self.item_view(receiver);
        let items = format!("blasto_items({receiver})");
        let result = match method {
            "some" | "any" => format!("{items}.cloned().any({callback})"),
            "every" | "all" => format!("{items}.cloned().all({callback})"),
            "find" => format!("blasto_find({items}, {callback})"),
            "findLast" => format!("blasto_find({items}.rev(), {callback})"),
            "parallelMap" => {
                let usage = "give parallelMap a worker count from 2 to 8, as in items.parallelMap(n => n * 2, 2)";
                if !self.take(",") {
                    return self.error(usage);
                }
                let start = self.rest;
                let workers = self.consume_while(|ch| ch.is_ascii_digit());
                if !matches!(workers.as_bytes(), [b'2'..=b'8'])
                    || !self.rest.starts_with([',', ')'])
                {
                    self.rest = start;
                    return self.error(usage);
                }
                format!("blasto_parallel_map({receiver}, {callback}, {workers})")
            }
            "reduce" => {
                if !self.take(",") {
                    return self.error("give reduce an initial value, as in `items.reduce((sum, item) => sum + item, 0)`");
                }
                let initial = self.item(depth, None)?;
                format!("{items}.cloned().fold({initial}, {callback})")
            }
            "flatMap" => format!("blasto_flat_map({items}.cloned(), {callback})"),
            "sortBy" => format!("blasto_sort_by({items}.cloned(), {callback})"),
            _ => format!("blasto_{method}({items}.cloned(), {callback})"),
        };
        self.take(",");
        self.expect(")")?;
        Ok(result)
    }

    /// Methods that copy an array in a new order or in new groups.
    fn array_copy(
        &mut self,
        receiver: String,
        method: &str,
        depth: usize,
        start: &'a str,
    ) -> Parsed<String> {
        self.template_loops = true;
        let receiver = self.item_view(receiver);
        let items = format!("blasto_items({receiver}).cloned()");
        let offset = self.source.len() - start.len();
        let result = match method {
            "chunk" => {
                self.nest();
                if self.rest.starts_with([',', ')']) {
                    return self.error("give chunk a size, as in `items.chunk(2)`");
                }
                let size = self.expression(depth)?;
                self.mark_operator(offset, format!("blasto_chunk({receiver}, {size})"))
            }
            "zip" => {
                if self.rest.starts_with([',', ')']) {
                    return self.error("give zip another array, as in `names.zip(prices, (name, price) => ({ name, price }))`");
                }
                let other = self.expression(depth)?;
                let other = self.item_view(other);
                if self.take(",") && !self.rest.starts_with(')') {
                    let mut probe = self.look_ahead();
                    let callback = if probe.ident().is_ok() {
                        self.named_callback(method, 2)?
                    } else {
                        self.arrow_callback(2, depth, true)?
                    };
                    format!("blasto_zip({items}, blasto_items({other}).cloned(), {callback})")
                } else {
                    self.nest();
                    let pairs = format!("blasto_pairs({receiver}, {other})");
                    self.mark_operator(offset, pairs)
                }
            }
            _ => {
                if !self.rest.starts_with(')') {
                    let tip = match method {
                        "sort" => "use `.sort()` without arguments. For another order use `.sortBy(item => item.price)`".into(),
                        _ => format!("use `.{method}()` without arguments"),
                    };
                    return self.error(tip);
                }
                match method {
                    "sort" => format!("blasto_sort({items})"),
                    "unique" => format!("blasto_unique({items})"),
                    _ => format!("blasto_collect({items}.rev())"),
                }
            }
        };
        self.take(",");
        self.expect(")")?;
        Ok(result)
    }

    // Read the inputs of a call that is a method or a helper. Notice what the
    // next pass has to know, including arrays that go inside other values.
    fn skip_inputs(&mut self, method: &str, depth: usize) -> Parsed<()> {
        self.needs_text = true;
        if matches!(method, "chunk" | "zip" | "flatMap") {
            self.nest();
        }
        while !self.take(")") {
            let mut probe = self.look_ahead();
            let single = probe.ident().is_ok() && probe.rest.starts_with("=>");
            let pair = after_parentheses(self.rest).is_some_and(|rest| rest.starts_with("=>"));
            if single || pair {
                // Read two names after sort too, so the next pass can explain it.
                let names = if matches!(method, "zip" | "sort") {
                    2
                } else {
                    1
                };
                self.arrow_callback(names, depth + 1, true)?;
            } else {
                self.item(depth + 1, None)?;
            }
            if self.take(")") {
                break;
            }
            self.expect(",")?;
        }
        Ok(())
    }

    // A literal is parsed once and quoted by Rust's Debug formatter. Neither
    // backslashes nor braces from user text can become Rust syntax.
    pub(super) fn string_value(&mut self) -> Parsed<String> {
        self.has_strings = true;
        let Some(quote @ ('"' | '\'' | '`')) = self.rest.chars().next() else {
            return self.error("expected a string literal");
        };
        self.rest = &self.rest[1..];
        let value = self.string_part(quote)?;
        if !self.take(quote.encode_utf8(&mut [0; 4])) {
            return self.error(
                "use a fixed string here. In html.template use {{ name }} for escaped text",
            );
        }
        Ok(value)
    }

    fn template_string(&mut self, depth: usize) -> Parsed<String> {
        self.has_strings = true;
        self.rest = &self.rest[1..];
        let mut text = self.string_part('`')?;
        if self.take("`") {
            return Ok(if self.owned {
                format!("String::from({text:?})")
            } else {
                format!("{text:?}")
            });
        }
        self.builtins = true;
        self.needs_text = true;
        let mut result = format!("{{ let mut blasto_text = String::new(); blasto_template_add(&mut blasto_text, {text:?});");
        while self.take("${") {
            let value = self.expression(depth + 1)?;
            // Do not skip spaces or comments following a closing brace. The
            // next character is literal text even when it starts a new line.
            let Some(rest) = self.rest.strip_prefix('}') else {
                return self.error("expected `}` after the interpolated expression");
            };
            self.rest = rest;
            text = self.string_part('`')?;
            result.push_str(&format!("blasto_append_value(&mut blasto_text, &({value})); blasto_template_add(&mut blasto_text, {text:?});"));
        }
        self.expect("`")?;
        result.push_str("blasto_text }");
        Ok(result)
    }

    fn string_part(&mut self, quote: char) -> Parsed<String> {
        let mut value = String::new();
        while let Some(ch) = self.rest.chars().next() {
            if ch == quote || quote == '`' && self.rest.starts_with("${") {
                return Ok(value);
            }
            match ch {
                '\\' => {
                    let escape = match self.rest.as_bytes().get(1) {
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'"') => '"',
                        Some(b'\'') => '\'',
                        Some(b'`') => '`',
                        Some(b'$') => '$',
                        Some(b'\\') => '\\',
                        _ => return self.error("unsupported string escape"),
                    };
                    value.push(escape);
                    self.rest = &self.rest[2..];
                }
                '\n' | '\r' if quote != '`' => return self.error("unterminated string"),
                '\r' if self.rest.starts_with("\r\n") => {
                    value.push('\n');
                    self.rest = &self.rest[2..];
                }
                c => {
                    value.push(c);
                    self.rest = &self.rest[c.len_utf8()..];
                }
            }
        }
        self.error("unterminated string")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_keeps_namespaces_and_evaluates_each_bound_once() {
        let code = translate_docs(
            r#"function main(): void {
    const end = menu.slice(1, 2, 3);
    const menu = ["Tea", "Milk"];
    console.log(menu.slice(begin(), stop(end)).join(", "));
}
function menu.slice(a: u32, b: u32, c: u32): u32 { return b; }
function begin(): u32 { return 0; }
function stop(n: u32): u32 { return n; }"#,
        )
        .unwrap();
        assert_eq!(code.declarations[0].calls, ["menu.slice", "begin", "stop"]);
        assert_eq!(code.rust.matches("f_begin()").count(), 2); // definition and call
        assert_eq!(code.rust.matches("f_stop(v_end").count(), 1);
        assert_eq!(code.rust.matches(".blasto_slice(").count(), 1);
        assert!(code.uses_loop_budget);
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn slice_markers_stay_out_of_rust_and_quoted_text_stays_literal() {
        let code =
            translate("function main(): void { console.log(\"\0fake\0\", \"Tea\".slice(-1, 3)); }")
                .unwrap();
        assert!(!code.rust.contains('\0'));
        assert!(code.rust.contains(r#"\0fake\0"#));
        assert!(code.rust.contains(".blasto_slice(- 1, 3)"));
    }

    #[test]
    fn text_slice_does_not_change_repair_scope() {
        let code = translate(
            r#"function initial(name: string): string { return name.slice(0, 1); }
function main(): void { console.log(initial("Tea")); }"#,
        )
        .unwrap();
        assert!(!code.has_loops);
        assert!(crate::replay::require_expression_scope(&code).is_ok());
    }

    #[test]
    fn callback_calls_and_template_calls_have_precise_spans() {
        let source = r#"function show(values: u32[]): string {
    const prices = values.map(n => price(n)).filter(n => valid(n));
    return `Total ${prices.reduce((sum, n) => sum + n, 0)}: ${title()}`;
}
function price(n: u32): u32 { return n * 2; }
function valid(n: u32): boolean { return n > 0; }
function title(): string { return 'Food'; }
function main(): void { console.log(show([3, 4])); }"#;
        let code = translate_docs(source).unwrap();
        assert!(code.has_loops);
        assert_eq!(code.declarations[0].calls, ["price", "valid", "title"]);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        assert_eq!(
            &source[code.functions[0].body.clone()],
            "`Total ${prices.reduce((sum, n) => sum + n, 0)}: ${title()}`"
        );
        assert_eq!(code.rust.matches("blasto_items(").count(), 3);
        assert!(crate::replay::require_expression_scope(&code).is_err());
    }

    #[test]
    fn searches_keep_calls_scoped_and_evaluate_the_receiver_once() {
        let code = translate_docs(
            r#"function main(): void {
    console.log(menu.find(3).toString());
    if (true) {
        const menu = [2, 4];
        if (const found = menu.map(n => double(n)).find(n => ok(n))) {
            console.log(found);
        } else { console.log("None"); }
    }
    console.log(menu.every());
}
function menu.find(id: u32): u32 { return id; }
function menu.every(): boolean { return true; }
function double(n: u32): u32 { return n * 2; }
function ok(n: u32): boolean { return n > 4; }"#,
        )
        .unwrap();
        assert_eq!(
            code.declarations[0].calls,
            ["menu.find", "double", "ok", "menu.every"]
        );
        assert_eq!(code.rust.matches("blasto_items(").count(), 2);
        assert!(code.has_loops && code.handles_failure);
        assert!(crate::replay::require_expression_scope(&code).is_err());
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn method_names_do_not_restrict_namespace_arity_or_void_calls() {
        let code = translate_docs(
            r#"function main(): void {
    console.log(menu.toString(1, 2, 3));
    display.toString();
}
function menu.toString(a: u32, b: u32, c: u32): u32 { return a + b + c; }
function display.toString(): void { console.log("done"); }"#,
        )
        .unwrap();
        assert_eq!(
            code.declarations[0].calls,
            ["menu.toString", "display.toString"]
        );
    }

    #[test]
    fn find_last_checks_helper_visibility_and_preserves_call_order() {
        let source = r#"export function last(values: u32[]): u32 {
    if (const found = values.map(n => price(n)).findLast(n => available(n))) {
        return found;
    } else { return 0; }
}
export function price(n: u32): u32 { return n * 2; }
function available(n: u32): boolean { return n > 0; }
function main(): void { console.log(last([2, 3])); }"#;
        let error = translate(source).unwrap_err();
        assert_eq!(error.line, 2);
        assert_eq!(
            error.column,
            source.lines().nth(1).unwrap().find("available").unwrap() + 1
        );
        assert!(error.message.contains("`available` is not"));

        let public = source.replace("function available", "export function available");
        let code = translate_docs(&public).unwrap();
        assert!(code.has_loops && code.handles_failure);
        assert_eq!(code.declarations[0].calls, ["price", "available"]);
        assert_eq!(code.rust.matches("blasto_map(").count(), 1);
        assert_eq!(code.rust.matches("blasto_find(").count(), 1);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        assert!(crate::replay::require_expression_scope(&code).is_err());
    }

    #[test]
    fn find_last_does_not_reserve_a_dotted_function_name() {
        let code = translate_docs(
            r#"function main(): void {
    console.log(menu.findLast(1));
    const menu = [2, 4];
    console.log(menu.findLast(n => n > 1) ?? 0);
}
function menu.findLast(id: u32): u32 { return id; }"#,
        )
        .unwrap();
        assert_eq!(code.declarations[0].calls, ["menu.findLast"]);
        assert!(code.rust.contains("ns_4_menu_findLast(1)"));
    }

    #[test]
    fn namespaces_can_use_method_names_when_no_local_has_the_prefix() {
        let code = translate_docs(
            r#"function main(): void { console.log(menu.trim()); }
function menu.trim(): string { return "Tea"; }"#,
        )
        .unwrap();
        assert_eq!(code.declarations[0].calls, ["menu.trim"]);
        assert!(code.rust.contains("ns_4_menu_trim()"));
    }

    #[test]
    fn method_calls_prefer_local_values_over_namespaces_only_within_scope() {
        let source = r#"function clean(city: string): string {return city.trim();}
function show(): string { const city = "  Lima  "; return city.trim(); }
function main(): void {
    const places = ["  Boston  "];
    if (const city = places[0]) { console.log(city.trim()); }
    else { console.log(city.trim()); }
    if (true) { const city = "  Rome  "; console.log(city.trim()); }
    for (const city of places) console.log(city.trim());
    console.log(places.map(city => city.trim()).join(","));
    console.log(city.trim());
}
function city.trim(): string { return "Elsewhere"; }
test(city.trim() === "Elsewhere");"#;
        let docs = translate_docs(source).unwrap();
        assert!(docs.declarations[0].calls.is_empty());
        assert!(docs.declarations[1].calls.is_empty());
        assert_eq!(docs.declarations[2].calls, ["city.trim", "city.trim"]);
        assert_eq!(docs.tests[0].calls, ["city.trim"]);
        assert_eq!(docs.rust.matches("blasto_text_trim(v_city").count(), 6);
    }

    #[test]
    fn errors_point_to_the_method_after_multibyte_text() {
        for (expression, method) in [
            (r#""é".length()"#, "length"),
            (r#""🍵".trim().upper()"#, "upper"),
            (r#""é".trim(2)"#, "trim"),
            (r#"["🍵"].findLast(x => true)"#, "findLast"),
            (r#"["🍵"].at(-1)"#, "at"),
        ] {
            let line = format!("  console.log({expression});");
            let code = format!("function main(): void {{\n{line}\n}}");
            let err = translate(&code).unwrap_err();
            let start = line.find(method).unwrap();
            assert_eq!(
                (err.line, err.column),
                (2, line[..start].chars().count() + 1)
            );
        }
    }

    #[test]
    fn list_at_keeps_dotted_helpers_and_reads_each_operand_once() {
        let source = r#"function main(): void {
    const menu = [3, 4];
    const notes = [1];
    notes.at();
    console.log(menu.at(before(), after()));
    if (const item = menu.at(position())) { console.log(item); } else { console.log("Empty"); }
    console.log([price()].at(position()) ?? other());
}
function notes.at(): void {}
function menu.at(a: u32, b: u32): u32 { return a + b; }
function before(): u32 { return 1; }
function after(): u32 { return 2; }
function price(): u32 { return 3; }
function other(): u32 { return 4; }
function position(): i64 { return -1; }"#;
        let docs = translate_docs(source).unwrap();
        assert_eq!(
            docs.declarations[0].calls,
            ["notes.at", "menu.at", "before", "after", "position", "price", "position", "other"]
        );
        assert_eq!(docs.rust.matches("blasto_list_at(").count(), 2);
        assert_eq!(docs.rust.matches("f_position()").count(), 3);
        assert_eq!(docs.rust.matches("f_price()").count(), 2);
        assert!(docs.handles_failure);
        assert!(crate::replay::require_expression_scope(&docs).is_err());
    }

    #[test]
    fn guarded_reads_compile_the_index_once_and_require_explicit_grouping() {
        let code = translate_docs(
            r#"function main(name: string): void {
    if (const item = name.charAt(position())) { console.log(item); } else { console.log("Empty"); }
    console.log([0][position()] ?? 5);
}
function position(): u32 { return 0; }"#,
        )
        .unwrap();
        assert_eq!(code.declarations[0].calls, ["position", "position"]);
        assert!(code.handles_failure);
        assert_eq!(code.rust.matches("f_position()").count(), 3);
        for expr in [
            "1 + items[0] ?? 2",
            "false && flags[0] ?? true",
            "flags[0] ?? true || false",
            "flags[0] ??",
            "name.charAt(0) ??",
            "x--y",
        ] {
            let bad = format!("function main(): void {{ console.log({expr}); }}");
            assert!(translate(&bad).is_err(), "{expr}");
        }
    }

    #[test]
    fn guarded_split_walks_the_whole_receiver_and_only_guards_the_last_call() {
        let source = r#"interface Receipt { saved: string; }
function main(saved: string): void {
    const receipt: Receipt = { saved };
    const lines = [saved];
    if (const parts: string[] = saved.trim().split(',')) {} else {}
    if (const parts: string[] = lines[position()].split(separator())) {} else {}
    if (const parts: string[] = receipt.saved.trim().toLowerCase().split(',')) {} else {}
    if (const parts: string[] = saved.split(';')[0].split(',')) {} else {}
}
function position(): u32 { return 0; }
function separator(): string { return ","; }"#;
        let code = translate_docs(source).unwrap();
        assert!(code.handles_failure);
        assert_eq!(code.declarations[0].calls, ["position", "separator"]);
        let guards: Vec<_> = code
            .rust
            .lines()
            .filter(|line| line.contains("if let Some(ref mut v_parts)"))
            .collect();
        assert_eq!(guards.len(), 4);
        assert!(guards
            .iter()
            .all(|line| line.contains(" = blasto_text_split(") && line.ends_with(".ok() {")));
        assert!(guards[0].contains("blasto_text_trim(v_saved.blasto_read())"));
        assert!(guards[1].contains("blasto_at(v_lines.blasto_read(), f_position())"));
        assert!(guards[2].contains("blasto_text_lower(blasto_text_trim("));
        assert!(guards[2].contains(".field_saved"));
        assert!(guards[3].contains("blasto_require(blasto_text_split("));
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn guarded_split_requires_the_outer_call_and_the_normal_depth_budget() {
        for receiver in [
            "saved.trim()",
            "saved.split(',').join('')",
            "saved.trim().split()",
            "saved.trim().split(',', 'extra')",
            "saved.split(',')[0]",
        ] {
            let source = format!("function main(saved: string): void {{ if (const parts: string[] = {receiver}) {{}} else {{}} }}");
            assert!(translate(&source).is_err(), "{receiver}");
        }
        let source = format!("function main(saved: string): void {{ if (const parts: string[] = saved{}.split(',')) {{}} else {{}} }}", ".trim()".repeat(260));
        assert!(translate(&source)
            .unwrap_err()
            .message
            .contains("expression too complex"));
    }

    #[test]
    fn replacement_mode_rejects_callbacks_fallbacks_and_interpolation() {
        for reply in [
            "name.charAt(0)",
            "items[0] ?? 0",
            "items.map(x => x)",
            "items.map(double)",
            "items.filter(shop.ready)",
            "items.reduce(add, 0)",
            "items.some(x => x)",
            "items.every(x => x)",
            "items.find(x => x) ?? false",
            "item.toString()",
            "items.findLast(x => x > 1) ?? 0",
            "`${test()}`",
            "a ? b : c",
            "++x",
            "x--",
        ] {
            assert!(validate_replacement(reply).is_err(), "{reply}");
        }
    }
}
