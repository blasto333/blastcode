//! Convert a conservative subset of PHP 8. Only declarations can enter the module.
//! Index signatures before lowering bodies, so callers may precede their callees.
use crate::import::{Definition, Function};
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use tree_sitter::Node;

pub(crate) use crate::builtins::Ty;

pub(crate) struct Expr {
    pub text: String,
    pub ty: Ty,
}

pub(crate) struct Signature {
    pub params: Vec<(String, Ty)>,
    pub result: Ty,
}

pub(crate) struct Context<'a> {
    pub source: &'a str,
    pub vars: HashMap<String, Ty>,
    pub bindings: HashMap<String, String>,
    pub signatures: &'a HashMap<String, Signature>,
    pub calls: Vec<String>,
    pub terms: usize,
}

impl<'a> Context<'a> {
    pub fn text(&self, node: Node<'_>) -> &'a str {
        &self.source[node.byte_range()]
    }
}

pub(crate) fn error(node: Node<'_>, message: impl Display) -> String {
    format!("PHP line {}: {message}", node.start_position().row + 1)
}

pub(crate) fn field<'tree>(node: Node<'tree>, name: &str) -> Result<Node<'tree>, String> {
    node.child_by_field_name(name)
        .ok_or_else(|| error(node, format!("expected an explicit {name}")))
}

pub(crate) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn identifier(node: Node<'_>, name: &str) -> Result<(), String> {
    if name.len() > 128
        || !name.starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
        || !name.bytes().all(|c| c == b'_' || c.is_ascii_alphanumeric())
    {
        return Err(error(
            node,
            "use a simple ASCII name of at most 128 characters",
        ));
    }
    if crate::frontend::reserved(name) {
        return Err(error(node, format!("rename `{name}`, reserved by Blasto")));
    }
    Ok(())
}

fn variable_name(source: &str, node: Node<'_>) -> Result<String, String> {
    if node.kind() != "variable_name" {
        return Err(error(node, "use a simple local variable"));
    }
    let name = source[node.byte_range()]
        .strip_prefix('$')
        .ok_or_else(|| error(node, "expected a variable"))?;
    identifier(node, name)?;
    if matches!(
        name,
        "this"
            | "GLOBALS"
            | "_GET"
            | "_POST"
            | "_COOKIE"
            | "_FILES"
            | "_SESSION"
            | "_REQUEST"
            | "_SERVER"
            | "_ENV"
    ) {
        return Err(error(node, "special PHP variables are unsupported"));
    }
    Ok(name.to_owned())
}

pub(crate) fn variable(ctx: &Context<'_>, node: Node<'_>) -> Result<String, String> {
    variable_name(ctx.source, node)
}

fn ty(source: &str, node: Node<'_>) -> Result<Ty, String> {
    match &source[node.byte_range()] {
        "int" => Ok(Ty::Int),
        "bool" => Ok(Ty::Bool),
        "string" => Ok(Ty::Str),
        _ => Err(error(node, "use int, bool or string")),
    }
}

fn signature(source: &str, node: Node<'_>, name: &str) -> Result<Signature, String> {
    identifier(node, name)?;
    if crate::import_expr::builtin(&name.to_ascii_lowercase()).is_some()
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "intdiv"
                | "__halt_compiler"
                | "die"
                | "empty"
                | "eval"
                | "exit"
                | "isset"
                | "list"
                | "unset"
                | "array"
                | "__class__"
                | "__dir__"
                | "__file__"
                | "__function__"
                | "__line__"
                | "__method__"
                | "__namespace__"
                | "__trait__"
        )
    {
        return Err(error(node, "reserved PHP function name"));
    }
    if children(node).len() != 4 {
        return Err(error(
            node,
            "use a plain function with typed inputs and an explicit return type",
        ));
    }
    let mut params = Vec::new();
    let mut seen = HashSet::new();
    for parameter in children(field(node, "parameters")?) {
        if parameter.kind() != "simple_parameter" || children(parameter).len() != 2 {
            return Err(error(
                parameter,
                "use a typed parameter passed by value without a default",
            ));
        }
        let ty = ty(source, field(parameter, "type")?)?;
        let var = variable_name(source, field(parameter, "name")?)?;
        if !seen.insert(var.clone()) {
            return Err(error(parameter, "duplicate parameter"));
        }
        if params.len() >= 32 {
            return Err(error(parameter, "at most 32 parameters per function"));
        }
        params.push((var, ty));
    }
    Ok(Signature {
        params,
        result: ty(source, field(node, "return_type")?)?,
    })
}

fn definition(
    source: &str,
    signatures: &HashMap<String, Signature>,
    node: Node<'_>,
    name: &str,
) -> Result<Definition, String> {
    let sig = &signatures[name];
    let mut ctx = Context {
        source,
        bindings: HashMap::new(),
        vars: sig.params.iter().cloned().collect(),
        signatures,
        calls: Vec::new(),
        terms: 0,
    };
    let body = crate::import_stmt::body(&mut ctx, field(node, "body")?, sig.result)?;
    let params = sig
        .params
        .iter()
        .map(|(n, t)| format!("{n}: {t}"))
        .collect::<Vec<_>>()
        .join(", ");
    let body = body
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(Definition {
        source: format!("function {name}({params}): {} {{\n{body}\n}}", sig.result),
        calls: ctx.calls,
    })
}

pub(crate) fn lower(source: &str, root: Node<'_>) -> Result<Vec<Function>, String> {
    if let Some((before, _)) = source.split_once("?>") {
        return Err(format!(
            "PHP line {}: closing tags are unsupported",
            before.matches('\n').count() + 1
        ));
    }
    let mut seen = HashSet::new();
    let mut declarations = Vec::new();
    let mut signatures = HashMap::new();
    let mut strict = false;
    for node in children(root) {
        match node.kind() {
            "php_tag"
                if node.start_byte() == 0
                    && &source[node.byte_range()] == "<?php"
                    && source[node.end_byte()..].starts_with([' ', '\t', '\n']) => {}
            "declare_statement" if !strict && declarations.is_empty() => {
                let text = source[node.byte_range()]
                    .split_ascii_whitespace()
                    .collect::<String>();
                if text != "declare(strict_types=1);" {
                    return Err(error(node, "only declare(strict_types=1) is supported"));
                }
                strict = true;
            }
            "function_definition" => {
                if declarations.len() >= 128 {
                    return Err(error(node, "import at most 128 functions at a time"));
                }
                let name = source[field(node, "name")?.byte_range()].to_owned();
                if !seen.insert(name.to_ascii_lowercase()) {
                    return Err(error(node, "duplicate PHP function name, ignoring case"));
                }
                let problem = match signature(source, node, &name) {
                    Ok(sig) => {
                        signatures.insert(name.clone(), sig);
                        None
                    }
                    Err(e) => Some(e),
                };
                declarations.push((name, node, problem));
            }
            _ => {
                return Err(error(
                    node,
                    format!("expected named functions only, found {}", node.kind()),
                ))
            }
        }
    }
    if declarations.is_empty() {
        return Err(error(root, "no PHP functions found"));
    }
    Ok(declarations
        .into_iter()
        .map(|(name, node, problem)| {
            let converted = match problem {
                Some(e) => Err(e),
                None => definition(source, &signatures, node, &name),
            };
            Function {
                name,
                line: node.start_position().row + 1,
                converted,
            }
        })
        .collect())
}
#[cfg(test)]
mod tests {
    use crate::import::convert_php as convert;

    #[test]
    fn translates_the_isolated_pricing_function() {
        let php = include_str!("../examples/migration/typed.php");
        assert_eq!(
            convert(php).unwrap(),
            "function due(cents: i64, pct: i64): i64 {\n    return ((cents * (100 - pct)) / (100));\n}\n\nfunction main(): void {}\n"
        );
    }

    #[test]
    fn preserves_division_grouping_and_unary_minus() {
        let php = "function f(int $n): int { return 3 * intdiv(-$n + 1, 2 * 4) - 5; }";
        assert!(convert(php)
            .unwrap()
            .contains("3 * ((-n + 1) / (2 * 4)) - 5"));
        assert!(convert("function f():int{return // comment\n+42;}").is_ok());
    }

    #[test]
    fn rejects_dynamic_operations_and_ambiguous_numbers() {
        for expr in [
            "$$x",
            "$missing",
            "strlen($x)",
            "$x()",
            "1 / 2",
            "1.5",
            "1e3",
            "010",
            "0xf",
            "9223372036854775808",
            "$x++",
            "--$x",
            "$x--1",
            "$x ** 2",
            "intdiv($x)",
            "$x; echo 1",
            "$x + 1; return 2",
            "1 // ?>output",
        ] {
            let php = format!("<?php\r\nfunction f(int $x): int {{\r\nreturn {expr};\r\n}}");
            let err = convert(&php).expect_err(expr);
            assert!(err.starts_with("PHP line 3:"), "{expr}: {err}");
        }
    }

    #[test]
    fn consumes_the_whole_file() {
        for php in [
            "function main():int{return 1;}",
            "function Eval(int $a):int{return 1;}",
            "function x(int $cost):int{return $cost\u{a0}+1;}",
            "function x(int $cost):int{return $cost\u{200b}+1;}",
            "function x():int{return 1;} // ??><b>hello</b>",
            "function f():int{return 1;} function F():int{return 2;}",
            "function f():int{return g();} function g():int{return f();}",
            "function f(int $const):int{return $const;}",
            "function f(int $_GET):int{return $_GET;}",
            "function f(int $x,int $x):int{return $x;}",
            "function f(int $ x):int{return $x;}",
            "function f(float $x):int{return 1;}",
            "function f():int{return 1;} echo 2;",
            "declare(strict_types=0);function f():int{return 1;}",
            "functionf():int{return 1;}",
        ] {
            assert!(convert(php).is_err(), "{php}");
        }
        let deep = "(".repeat(10000);
        assert!(convert(&format!("function f():int{{return {deep}")).is_err());
    }
}
