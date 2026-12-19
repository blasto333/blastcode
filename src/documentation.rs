//! Render the declarations from a successfully type-checked program.
use crate::backend::quoted;
use crate::frontend::Declaration;
use std::fmt::Write;

pub fn print(functions: &[Declaration], json: bool) {
    if json {
        println!("{}", as_json(functions));
    } else {
        print!("{}", markdown(functions));
    }
}

fn as_json(functions: &[Declaration]) -> String {
    let mut out = String::from(r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#);
    for (i, f) in functions.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        write!(
            out,
            r#"{{"name":{},"signature":{},"line":{},"description":{},"pure":{}"#,
            quoted(&f.name),
            quoted(&f.signature),
            f.line,
            quoted(&f.description),
            f.pure
        )
        .unwrap();
        if let Some(route) = &f.route {
            out.push_str(",\"route\":");
            out.push_str(&route.json());
        }
        out.push('}');
    }
    out.push_str("]}");
    out
}

fn integer(max: u32) -> String {
    format!(r#"{{"type":"integer","minimum":0,"maximum":{max}}}"#)
}

// Every response is a JSON object with exactly one named field.
fn response(description: &str, field: &str, schema: &str) -> String {
    let field = quoted(field);
    let mut out = format!(
        r#"{{"description":{},"content":{{"application/json":{{"schema":{{"#,
        quoted(description)
    );
    write!(
        out,
        r#""type":"object","additionalProperties":false,"required":[{field}],"properties":{{{field}:{schema}}}"#
    ).unwrap();
    out.push_str("}}}}");
    out
}

pub fn openapi(functions: &[Declaration]) -> String {
    // 404 and 405 describe requests outside the documented GET operations.
    let mut out = String::from(concat!(
        r#"{"openapi":"3.1.0","info":{"title":"Blasto API","version":"unversioned","#,
        r#""description":"Send each listed query field once as decimal digits with no extra fields, escapes or request body. "#,
        r#"Unknown paths return 404. Other methods return 405."},"paths":{"#
    ));
    let invalid = response(
        "Invalid request",
        "error",
        r#"{"type":"string","const":"invalid_request"}"#,
    );
    let failed = response(
        "Calculation failed",
        "error",
        r#"{"type":"string","const":"calculation_failed"}"#,
    );
    for (i, (route, description)) in functions
        .iter()
        .filter_map(|f| Some((f.route.as_ref()?, &f.description)))
        .enumerate()
    {
        if i != 0 {
            out.push(',');
        }
        write!(
            out,
            r#"{}:{{"get":{{"operationId":{}"#,
            quoted(&route.path),
            quoted(&route.helper)
        )
        .unwrap();
        if !description.is_empty() {
            write!(out, r#","description":{}"#, quoted(&literal(description))).unwrap();
        }
        out.push_str(r#","parameters":["#);
        for (j, (name, max)) in route.params.iter().enumerate() {
            if j != 0 {
                out.push(',');
            }
            write!(
                out,
                r#"{{"name":{},"in":"query","required":true,"schema":{}}}"#,
                quoted(name),
                integer(*max)
            )
            .unwrap();
        }
        let result = route
            .result_max()
            .map(integer)
            .unwrap_or_else(|| r#"{"type":"string"}"#.into());
        let ok = response("Success", &route.field, &result);
        write!(
            out,
            r#"],"responses":{{"200":{ok},"400":{invalid},"500":{failed}"#
        )
        .unwrap();
        out.push_str("}}}");
    }
    out.push_str("}}");
    out
}

// Both Markdown and OpenAPI descriptions use CommonMark. Indented code
// keeps links, HTML and fences in source comments literal.
fn literal(description: &str) -> String {
    let mut out = String::new();
    for line in description.split('\n') {
        out.push_str("    ");
        for ch in line.chars() {
            if ch.is_control() {
                out.extend(ch.escape_default());
            } else {
                out.push(ch);
            }
        }
        out.push('\n');
    }
    out
}

fn markdown(functions: &[Declaration]) -> String {
    let mut out = String::from("# Blasto API\n");
    for f in functions {
        writeln!(
            out,
            "\n## `{}`\n\n`{}`\n\nLine {}",
            f.name, f.signature, f.line
        )
        .unwrap();
        if let Some(route) = &f.route {
            writeln!(
                out,
                "\n`GET {}` returns JSON field `{}`.",
                route.path, route.field
            )
            .unwrap();
            for (name, max) in &route.params {
                writeln!(out, "\n- `{name}` accepts 0 through {max}.").unwrap();
            }
        }
        if !f.description.is_empty() {
            out.push('\n');
            out.push_str(&literal(&f.description));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::translate_docs;

    #[test]
    fn contiguous_comments_and_normalized_signatures_in_source_order() {
        let source = concat!(
            "  /// Echo \"π\".\r\n",
            "  /// Second line.\r\n",
            "  fn echo( // private\r\n",
            "   text:str,n:u8) -> str !pure { text } /// trailing\r\n",
            "fn main() { print(\"implementation\") }\r\n",
            "fn count()->u8 { 123 }",
        );
        let docs = translate_docs(source).unwrap();
        assert_eq!(
            as_json(&docs.declarations),
            concat!(
                r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#,
                r#"{"name":"echo","signature":"fn echo(text: str, n: u8) -> str !pure","line":3,"description":"Echo \"π\".\nSecond line.","pure":true},"#,
                r#"{"name":"main","signature":"fn main()","line":5,"description":"","pure":false},"#,
                r#"{"name":"count","signature":"fn count() -> u8","line":6,"description":"","pure":false}]}"#,
            )
        );
    }

    #[test]
    fn comments_cannot_cross_intervening_lines_or_declarations() {
        let docs = translate_docs(concat!(
            "/// old\n\nfn a()->u8 { 0 }\n",
            "/// old\n// ordinary\nfn b()->u8 { 0 }\n",
            "/// old\ntest a() == b()\nfn c()->u8 { 0 }\n",
            "/// old\n//// divider\nfn d()->u8 { 0 }\n",
            "/// current\nfn main() {} fn last()->u8 { 0 }\n",
        ))
        .unwrap();
        let comments: Vec<_> = docs
            .declarations
            .iter()
            .map(|f| f.description.as_str())
            .collect();
        assert_eq!(comments, ["", "", "", "", "current", ""]);
    }

    #[test]
    fn markdown_keeps_comment_text_literal() {
        let docs = translate_docs(concat!(
            "/// ```\n/// # example\n/// <b>text</b>\n/// [link](path)\n",
            "/// control\r# heading\nfn main() {}",
        ))
        .unwrap();
        let expected = concat!(
            "# Blasto API\n\n## `main`\n\n`fn main()`\n\nLine 6\n\n",
            "    ```\n    # example\n    <b>text</b>\n    [link](path)\n    control\\r# heading\n",
        );
        assert_eq!(markdown(&docs.declarations), expected);
    }
}
