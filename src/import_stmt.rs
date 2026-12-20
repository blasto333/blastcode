//! Lower a PHP function to straight-line bindings and explicit returns.
use crate::import_expr::expression;
use crate::import_php::{children, error, field, variable, Context, Ty};
use std::fmt::Write;
use tree_sitter::Node;

pub(crate) fn body(ctx: &mut Context<'_>, node: Node<'_>, expected: Ty) -> Result<String, String> {
    let statements = children(node);
    let mut rest = statements.as_slice();
    let mut output = String::new();
    let mut revision = 0;
    while let Some((stmt, tail)) = rest.split_first() {
        if stmt.kind() != "expression_statement" {
            break;
        }
        let nodes = children(*stmt);
        let [assignment] = nodes.as_slice() else {
            return Err(error(*stmt, "expected one local assignment"));
        };
        if assignment.kind() != "assignment_expression" {
            return Err(error(
                *assignment,
                "only simple local assignments are supported",
            ));
        }
        let left = field(*assignment, "left")?;
        let name = variable(ctx, left)?;
        // Evaluate against the old bindings. PHP's $x = $x + 1 then has
        // the same meaning in a fresh immutable local, including parameters.
        let value = expression(ctx, field(*assignment, "right")?)?;
        if ctx.vars.get(&name).is_some_and(|ty| *ty != value.ty) {
            return Err(error(
                left,
                format!("reassignment changes the type of {name}"),
            ));
        }
        let binding = if ctx.vars.contains_key(&name) {
            // Never collide with a PHP parameter or a user-defined variable.
            loop {
                revision += 1;
                let alias = format!("{name}_{revision}");
                if !ctx.source.contains(&alias) {
                    ctx.bindings.insert(name.clone(), alias.clone());
                    break alias;
                }
            }
        } else {
            name.clone()
        };
        writeln!(output, "const {binding} = {};", value.text).unwrap();
        ctx.vars.insert(name, value.ty);
        rest = tail;
    }
    let mut lower = Lower { ctx, expected };
    output.push_str(&lower.sequence(node, rest, None, 0)?);
    Ok(output)
}

struct Lower<'a, 'src> {
    ctx: &'a mut Context<'src>,
    expected: Ty,
}

// Only a single terminal return can be shared by several falling-through
// paths. Never recursively expand a list of statements in multiple arms.
struct Fallback {
    value: String,
    used: bool,
}

impl Lower<'_, '_> {
    fn returned(&mut self, stmt: Node<'_>) -> Result<String, String> {
        let nodes = children(stmt);
        let [value] = nodes.as_slice() else {
            return Err(error(stmt, "return needs one value"));
        };
        let result = expression(self.ctx, *value)?;
        if result.ty != self.expected {
            return Err(error(
                stmt,
                format!(
                    "expected a {} return value, got {}",
                    self.expected, result.ty
                ),
            ));
        }
        Ok(format!("return {};", result.text))
    }

    fn sequence(
        &mut self,
        block: Node<'_>,
        statements: &[Node<'_>],
        fallback: Option<&mut Fallback>,
        depth: usize,
    ) -> Result<String, String> {
        let Some((&stmt, tail)) = statements.split_first() else {
            let Some(last) = fallback else {
                return Err(error(block, "every path must return a value"));
            };
            last.used = true;
            return Ok(last.value.clone());
        };
        match stmt.kind() {
            "return_statement" => {
                if let Some(next) = tail.first() {
                    return Err(error(*next, "unexpected statement after return"));
                }
                self.returned(stmt)
            }
            "if_statement" => {
                if let [last] = tail {
                    if last.kind() == "return_statement" {
                        let mut end = Fallback {
                            value: self.returned(*last)?,
                            used: false,
                        };
                        let result = self.conditional(stmt, &[], Some(&mut end), depth)?;
                        if !end.used {
                            return Err(error(*last, "unreachable return after if"));
                        }
                        return Ok(result);
                    }
                }
                self.conditional(stmt, tail, fallback, depth)
            }
            "expression_statement" => {
                Err(error(stmt, "place local assignments before the first if"))
            }
            _ => Err(error(
                stmt,
                format!("unsupported PHP statement {}", stmt.kind()),
            )),
        }
    }

    fn arm(
        &mut self,
        node: Node<'_>,
        fallback: Option<&mut Fallback>,
        depth: usize,
    ) -> Result<String, String> {
        match node.kind() {
            "compound_statement" | "colon_block" => {
                self.sequence(node, &children(node), fallback, depth)
            }
            _ => self.sequence(node, &[node], fallback, depth),
        }
    }

    fn conditional(
        &mut self,
        stmt: Node<'_>,
        tail: &[Node<'_>],
        mut fallback: Option<&mut Fallback>,
        mut depth: usize,
    ) -> Result<String, String> {
        let nodes = children(stmt);
        let [_, _, clauses @ ..] = nodes.as_slice() else {
            return Err(error(stmt, "expected a condition and an if body"));
        };
        let mut arms = Vec::new();
        let mut otherwise = None;
        for clause in std::iter::once(stmt).chain(clauses.iter().copied()) {
            if otherwise.is_some() {
                return Err(error(clause, "unexpected clause after else"));
            }
            let body = field(clause, "body")?;
            match clause.kind() {
                "else_clause" => {
                    otherwise = Some(body);
                    continue;
                }
                "if_statement" | "else_if_clause" => {}
                _ => return Err(error(clause, "expected elseif or else")),
            }
            // PHP pairs an else with the nearest unmatched if. Tree-sitter
            // can attach it to the outer if instead. Require explicit scope
            // for nested true arms, while allowing ordinary "else if".
            if body.kind() == "if_statement" {
                return Err(error(
                    body,
                    "put braces around the nested if to make its scope explicit",
                ));
            }
            depth += 1;
            if depth > 32 {
                return Err(error(clause, "too many nested conditions"));
            }
            let condition = field(clause, "condition")?;
            let parts = children(condition);
            let [test] = parts.as_slice() else {
                return Err(error(condition, "expected one condition"));
            };
            let cond = expression(self.ctx, *test)?;
            if cond.ty != Ty::Bool {
                return Err(error(condition, "if needs a boolean condition"));
            }
            // If several statements follow, only the false path may reach
            // them. A single final return can also serve nested early exits.
            let shared = if tail.is_empty() {
                fallback.as_deref_mut()
            } else {
                None
            };
            let yes = self.arm(body, shared, depth)?;
            arms.push((cond.text, yes));
        }
        let mut result = if let Some(other) = otherwise {
            if let Some(next) = tail.first() {
                return Err(error(*next, "unsupported statements after if/else"));
            }
            self.arm(other, fallback, depth)?
        } else {
            self.sequence(stmt, tail, fallback, depth)?
        };
        for (condition, yes) in arms.into_iter().rev() {
            let yes = yes.replace('\n', "\n    ");
            let no = result.replace('\n', "\n    ");
            result = format!("if ({condition}) {{\n    {yes}\n}} else {{\n    {no}\n}}");
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use crate::import::convert_php;

    fn translate(statements: &str) -> Result<String, String> {
        convert_php(&format!(
            "function countSeats(int $n): int {{\n{statements}\n}}"
        ))
    }

    #[test]
    fn reads_the_old_binding_before_shadowing() {
        let output = translate(
            "$left = $n; $left = $left + 1; $small = $left < 3;
            if ($small) return $left; return 3;",
        )
        .unwrap();
        assert!(
            output.contains("const left = n;\n    const left_1 = left + 1;"),
            "{output}"
        );
        assert!(output.contains("const small = ") && output.contains("if (small) {"));
        assert!(translate("$left = $left + 1; return $left;").is_err());
        assert!(translate("$n = false; return 0;").is_err());
    }

    #[test]
    fn checks_each_exit_and_preserves_guard_order() {
        let output = translate(
            "if ($n < 0) return 1;
            if ($n < 2) { if ($n === 0) return 2; return 3; }
            elseif ($n < 4) return 4;
            else return 5;",
        )
        .unwrap();
        let values = output
            .lines()
            .map(str::trim)
            .filter_map(|s| {
                s.strip_prefix("return ")?
                    .strip_suffix(';')?
                    .parse::<u8>()
                    .ok()
            })
            .collect::<Vec<_>>();
        assert_eq!(values, [1, 2, 3, 4, 5]);

        let shared = translate("if ($n < 4) { if ($n > 1) return 1; } return 2;").unwrap();
        assert_eq!(
            shared.lines().filter(|s| s.trim() == "return 2;").count(),
            2
        );
    }

    #[test]
    fn requires_braces_to_disambiguate_nested_ifs() {
        let convert =
            |body: &str| convert_php(&format!("function f(bool $a,bool $b):int{{{body}}}"));
        for body in [
            "if ($a) if ($b) return 1; else return 2; return 3;",
            "if ($a) return 0; elseif ($b) if ($a) return 1; else return 2; return 3;",
        ] {
            let error = convert(body).expect_err(body);
            assert!(error.contains("braces around the nested if"), "{error}");
        }

        // The brace placement determines which branch receives the fallback.
        for (body, expected) in [
            (
                "if ($a) { if ($b) return 1; else return 2; } return 3;",
                "if (a) { if (b) { return 1; } else { return 2; } } else { return 3; }",
            ),
            (
                "if ($a) { if ($b) return 1; } else return 2; return 3;",
                "if (a) { if (b) { return 1; } else { return 3; } } else { return 2; }",
            ),
            (
                "if ($a) return 1; else if ($b) return 2; else return 3;",
                "if (a) { return 1; } else { if (b) { return 2; } else { return 3; } }",
            ),
        ] {
            let source = convert(body)
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(source.contains(expected), "{source}");
        }
    }

    #[test]
    fn shared_fallback_grows_linearly_and_locals_share_the_term_limit() {
        let nested = "if ($n < 1) { ".repeat(20) + "return 1;" + &" }".repeat(20) + " return 2;";
        let output = translate(&nested).unwrap();
        assert_eq!(
            output.lines().filter(|s| s.trim() == "return 2;").count(),
            20
        );

        // Each initializer consumes at least one of the function's 128 terms.
        let locals = (0..127).map(|i| format!("$v{i} = $n;")).collect::<String>();
        assert!(translate(&format!("{locals}return $n;")).is_ok());
        assert!(translate(&format!("{locals}$extra = $n; return $n;")).is_err());
    }

    #[test]
    fn rejects_incomplete_or_unsupported_control_flow_with_lines() {
        for statements in [
            "return;",
            "return false;",
            "if ($n) return 1; return 2;",
            "if ($n < 1) return 1;",
            "if ($n < 1) { if ($n < 0) return 1; } else return 2;",
            "if ($n < 1) return 1; else return false;",
            "if ($n < 1) return 1; else return 2; return 3;",
            "if ($n < 1) { $n = 2; } return $n;",
            "$n += 1; return $n;",
            "return 1; echo 2;",
            "while ($n < 1) return 1; return 2;",
        ] {
            let err = translate(statements).expect_err(statements);
            assert!(err.contains("PHP line 2:"), "{statements}: {err}");
        }
        let deep = "if ($n < 1) return 1; ".repeat(40) + "return 0;";
        assert!(translate(&deep).is_err());
    }
}
