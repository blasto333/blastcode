//! Translate only typed, side-effect-free PHP expressions. The tree supplies
//! structure, never executable text. Operators and generated syntax are fixed.
use crate::import_php::{children, error, field, variable, Context, Expr, Ty};
use tree_sitter::Node;

type ResultExpr = Result<Expr, String>;

pub(crate) fn expression(ctx: &mut Context<'_>, node: Node<'_>) -> ResultExpr {
    // A declared return or argument type supplies integer width. Local
    // initializers and comparisons need an i64 anchor to avoid defaulting
    // literal-only calculations to i32 in the Blasto backend.
    let anchor = node.parent().is_none_or(|p| p.kind() != "return_statement");
    lower(ctx, node, 0, anchor)
}

fn only(node: Node<'_>) -> Result<Node<'_>, String> {
    match children(node).as_slice() {
        [inner] => Ok(*inner),
        _ => Err(error(node, "expected exactly one expression")),
    }
}

fn lower(ctx: &mut Context<'_>, node: Node<'_>, depth: usize, anchor: bool) -> ResultExpr {
    // Lowered conditions and intdiv add parentheses. Leave room for them
    // inside the Blasto frontend's own nesting and expression limits.
    if depth >= 32 || ctx.terms >= 128 {
        return Err(error(
            node,
            "expression too complex, split it into local values",
        ));
    }
    ctx.terms += 1;
    let next = depth + 1;
    let raw = ctx.text(node);
    let (ty, text) = match node.kind() {
        "variable_name" => {
            let name = variable(ctx, node)?;
            let ty = ctx
                .vars
                .get(&name)
                .ok_or_else(|| error(node, "unknown local or parameter"))?;
            (*ty, name)
        }
        "integer" => {
            if !raw.bytes().all(|c| c.is_ascii_digit()) || raw.len() > 1 && raw.starts_with('0') {
                return Err(error(
                    node,
                    "use decimal integers without separators or leading zeros",
                ));
            }
            let n = raw
                .parse::<i64>()
                .map_err(|_| error(node, "integer literal exceeds signed 64-bit range"))?;
            (
                Ty::Int,
                if anchor {
                    format!("i64({n})")
                } else {
                    n.to_string()
                },
            )
        }
        "boolean" => (Ty::Bool, raw.eq_ignore_ascii_case("true").to_string()),
        "string" | "encapsed_string" => {
            let quote = if node.kind() == "string" { '\'' } else { '"' };
            let value = raw
                .strip_prefix(quote)
                .and_then(|s| s.strip_suffix(quote))
                .ok_or_else(|| error(node, "use a plain quoted string"))?;
            // A literal dollar sign is valid. Interpolation has its own child
            // node in PHP's grammar, even inside a complex expression.
            if children(node).iter().any(|n| n.kind() != "string_content")
                || value.contains('\\')
                || value.chars().any(char::is_control)
            {
                return Err(error(
                    node,
                    "use plain UTF-8 text without escapes or interpolation",
                ));
            }
            (Ty::Str, format!("\"{}\"", value.replace('"', "\\\"")))
        }
        "parenthesized_expression" => {
            let inner = lower(ctx, only(node)?, next, anchor)?;
            (inner.ty, format!("({})", inner.text))
        }
        "unary_op_expression" => {
            let op = field(node, "operator")?.kind();
            let value = lower(ctx, field(node, "argument")?, next, anchor)?;
            match (op, value.ty) {
                ("-", Ty::Int) => (Ty::Int, format!("-{}", value.text)),
                ("+", Ty::Int) => return Ok(value),
                ("!", Ty::Bool) => (
                    Ty::Bool,
                    format!("(if {} {{ false }} else {{ true }})", value.text),
                ),
                _ => {
                    return Err(error(
                        node,
                        "use unary + or - on an integer, or ! on a boolean",
                    ))
                }
            }
        }
        "conditional_expression" => {
            let condition = field(node, "condition")?;
            let yes = node
                .child_by_field_name("body")
                .ok_or_else(|| error(node, "both ternary branches are required"))?;
            let no = field(node, "alternative")?;
            if condition.kind() == "conditional_expression" || no.kind() == "conditional_expression"
            {
                return Err(error(node, "parenthesize nested ternary expressions"));
            }
            let test = lower(ctx, condition, next, false)?;
            let a = lower(ctx, yes, next, anchor)?;
            let b = lower(ctx, no, next, false)?;
            if test.ty != Ty::Bool || a.ty != b.ty {
                return Err(error(
                    node,
                    "use a boolean condition and matching ternary branch types",
                ));
            }
            (
                a.ty,
                format!("(if {} {{ {} }} else {{ {} }})", test.text, a.text, b.text),
            )
        }
        "binary_expression" => return binary(ctx, node, next, anchor),
        "function_call_expression" => return call(ctx, node, next, anchor),
        _ => {
            return Err(error(
                node,
                format!("unsupported PHP expression ({})", node.kind()),
            ))
        }
    };
    Ok(Expr { text, ty })
}

fn binary(ctx: &mut Context<'_>, node: Node<'_>, depth: usize, anchor: bool) -> ResultExpr {
    let op = field(node, "operator")?.kind();
    let left = field(node, "left")?;
    let right = field(node, "right")?;
    if matches!(op, "===" | "!==")
        && [left, right].iter().any(|n| {
            n.kind() == "binary_expression"
                && n.child_by_field_name("operator")
                    .is_some_and(|op| matches!(op.kind(), "===" | "!=="))
        })
    {
        return Err(error(node, "parenthesize chained comparisons"));
    }
    let arithmetic = matches!(op, "+" | "-" | "*" | "%");
    let a = lower(ctx, left, depth, anchor || !arithmetic)?;
    let b = lower(ctx, right, depth, false)?;
    if a.ty != b.ty {
        return Err(error(node, "both operands must have the same type"));
    }
    let (x, y) = (a.text, b.text);
    let text = match op {
        // Blasto and PHP agree on the precedence and associativity of these
        // arithmetic operators. Explicit groups are preserved above.
        "+" | "-" | "*" | "%" if a.ty == Ty::Int => {
            return Ok(Expr {
                text: format!("{x} {op} {y}"),
                ty: Ty::Int,
            })
        }
        "<" | ">" | "<=" | ">=" if a.ty == Ty::Int => format!("({x} {op} {y})"),
        "===" => format!("({x} == {y})"),
        "!==" => format!("({x} != {y})"),
        "&&" if a.ty == Ty::Bool => format!("(if {x} {{ {y} }} else {{ false }})"),
        "||" if a.ty == Ty::Bool => format!("(if {x} {{ true }} else {{ {y} }})"),
        "." if a.ty == Ty::Str => {
            return Ok(Expr {
                text: format!("text.join([{x}, {y}])"),
                ty: Ty::Str,
            })
        }
        "/" => {
            return Err(error(
                node,
                "PHP / can produce a float, use intdiv for integer division",
            ))
        }
        "==" | "!=" | "<>" => return Err(error(node, "use strict equality === or !==")),
        _ => return Err(error(node, "unsupported PHP operator or operand type")),
    };
    Ok(Expr { text, ty: Ty::Bool })
}

// A PHP spelling is recognized only when its complete contract is known.
// Every emitted name must also pass the ordinary Blasto library lookup.
pub(crate) fn builtin(name: &str) -> Option<&'static crate::builtins::Builtin> {
    crate::builtins::find(match name {
        "json_encode" => "json.encode",
        "strlen" => "text.bytes",
        "strtolower" => "text.lower",
        "strtoupper" => "text.upper",
        "trim" => "text.trim",
        "str_contains" => "text.contains",
        "str_starts_with" => "text.starts_with",
        "str_ends_with" => "text.ends_with",
        "str_repeat" => "text.repeat",
        "str_replace" => "text.replace",
        "abs" => "math.abs",
        "min" => "math.min",
        "max" => "math.max",
        _ => return None,
    })
}

// A literal positional PHP array with one element type is a Blasto list.
// Never silently turn a keyed array into a JSON array or discard a key.
fn json_list(ctx: &mut Context<'_>, node: Node<'_>, depth: usize) -> Result<String, String> {
    let items = children(node);
    if !(1..=64).contains(&items.len()) {
        return Err(error(node, "JSON lists need 1 to 64 items"));
    }
    let mut kind = None;
    let mut values = Vec::new();
    for item in items {
        if item.kind() != "array_element_initializer" || item.child_count() != 1 {
            return Err(error(
                item,
                "use a list without explicit keys or references",
            ));
        }
        let value = lower(ctx, only(item)?, depth + 1, true)?;
        if kind.is_some_and(|ty| ty != value.ty) {
            return Err(error(item, "use one item type per JSON list"));
        }
        kind = Some(value.ty);
        values.push(value.text);
    }
    Ok(format!("[{}]", values.join(", ")))
}

fn call(ctx: &mut Context<'_>, node: Node<'_>, depth: usize, anchor: bool) -> ResultExpr {
    let function = field(node, "function")?;
    if function.kind() != "name" {
        return Err(error(node, "use a direct function call"));
    }
    let name = ctx.text(function);
    let args = children(field(node, "arguments")?);
    let library = builtin(name);
    let signature = if name == "intdiv" || library.is_some() {
        None
    } else {
        Some(ctx.signatures.get(name).ok_or_else(|| {
            error(
                node,
                format!("unsupported function {name}, check its spelling and case"),
            )
        })?)
    };
    let arity = library.map_or_else(
        || signature.map_or(2, |s| s.params.len()),
        |b| b.inputs.len(),
    );
    if args.len() != arity {
        if name == "json_encode" {
            return Err(error(
                node,
                "json_encode supports one value without options",
            ));
        }
        return Err(error(node, "incorrect argument count"));
    }
    let mut values = Vec::new();
    for (i, &arg) in args.iter().enumerate() {
        if arg.kind() != "argument"
            || arg.child_by_field_name("name").is_some()
            || arg.child_by_field_name("reference_modifier").is_some()
        {
            return Err(error(arg, "use positional arguments passed by value"));
        }
        let argument = only(arg)?;
        if name == "json_encode" && argument.kind() == "array_creation_expression" {
            values.push(json_list(ctx, argument, depth)?);
            continue;
        }
        let value = lower(
            ctx,
            argument,
            depth,
            (name == "intdiv" && anchor && i == 0) || name == "json_encode",
        )?;
        let expected = library.map_or_else(
            || Some(signature.map_or(Ty::Int, |s| s.params[i].1)),
            |b| b.inputs[i],
        );
        if let Some(expected) = expected.filter(|ty| *ty != value.ty) {
            return Err(error(arg, format!("expected {expected} argument")));
        }
        values.push(value.text);
    }
    if let Some(b) = library {
        if name == "str_replace" {
            // PHP takes (search, replacement, subject). Move the subject to
            // the front only when this preserves the order of computations
            // that could fail, including calls nested inside a conditional.
            let simple = |arg| {
                only(arg).is_ok_and(|n| {
                    matches!(n.kind(), "variable_name" | "string" | "encapsed_string")
                })
            };
            if !(simple(args[2]) || simple(args[0]) && simple(args[1])) {
                return Err(error(
                    node,
                    "save the str_replace arguments in local variables first",
                ));
            }
            values.rotate_right(1);
        }
        Ok(Expr {
            text: format!("{}({})", b.name, values.join(", ")),
            ty: b.result,
        })
    } else if let Some(sig) = signature {
        ctx.calls.push(name.to_owned());
        Ok(Expr {
            text: format!("{name}({})", values.join(", ")),
            ty: sig.result,
        })
    } else {
        Ok(Expr {
            text: format!("(({}) / ({}))", values[0], values[1]),
            ty: Ty::Int,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(text: &str) -> Result<String, String> {
        let source = format!("return {text};");
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_php::LANGUAGE_PHP_ONLY.into())
            .unwrap();
        let tree = parser.parse(&source, None).unwrap();
        let node = only(only(tree.root_node())?)?;
        let mut ctx = Context {
            source: &source,
            vars: Default::default(),
            signatures: &Default::default(),
            calls: Vec::new(),
            terms: 0,
        };
        Ok(expression(&mut ctx, node)?.text)
    }

    #[test]
    fn literal_comparisons_and_strings_keep_their_meaning() {
        assert_eq!(
            convert("40000 * 60000 === 2400000000").unwrap(),
            "(i64(40000) * 60000 == 2400000000)"
        );
        assert_eq!(convert(r#""Cost $5""#).unwrap(), r#""Cost $5""#);
        assert_eq!(
            convert(r#"'Zoë says "yes"'"#).unwrap(),
            r#""Zoë says \"yes\"""#
        );
    }

    #[test]
    fn map_php_replacement_order_without_reordering_nested_calls() {
        assert_eq!(
            convert("str_replace('a', 'b', str_repeat('a', 3))").unwrap(),
            r#"text.replace(text.repeat("a", 3), "a", "b")"#
        );
        assert_eq!(
            convert("str_replace(trim(' a '), strtoupper('b'), 'abc')").unwrap(),
            r#"text.replace("abc", text.trim(" a "), text.upper("b"))"#
        );
        assert!(convert("str_replace(trim('a'), 'b', str_repeat('a', 2))")
            .unwrap_err()
            .contains("local variables"));
    }

    #[test]
    fn reject_ambiguous_or_dynamic_expressions() {
        for expr in [
            "true ? 1 : false ? 2 : 3",
            "1 === 2 === false",
            "true ?: false",
            "1 && true",
            "true !== 1",
            r#""Hello {$name}""#,
            r#""\n""#,
            "intdiv(num1: 1, num2: 2)",
        ] {
            assert!(convert(expr).is_err(), "{expr}");
        }
    }
}
