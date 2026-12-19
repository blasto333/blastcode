//! Render the declarations from a successfully type-checked program.
use crate::backend::{quoted, Failure};
use crate::frontend::{Declaration, Translation};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

pub fn print(code: &Translation, json: bool) {
    if json {
        println!("{}", as_json(code));
    } else {
        print!("{}", markdown(code));
    }
}

// Mirror main's Rust FromStr conversions. Normalize numbers so signs and
// leading zeros do not become ambiguous in a reading prompt.
fn reading_value(ty: &str, value: &str) -> Option<String> {
    macro_rules! scalar {
        ($($t:ty),*) => {
            match ty {
                "str" => Some(quoted(value)),
                $(stringify!($t) => value.parse::<$t>().ok().map(|n| n.to_string()),)*
                _ => None,
            }
        };
    }
    scalar!(bool, u8, u16, u32, u64, i8, i16, i32, i64)
}

pub fn read_prompt(code: &Translation, source: &str, args: &[String]) -> Result<(), Failure> {
    if code.reads_stdin {
        return Err(Failure::new(
            "inputs",
            "reading prompts require command-line inputs only",
        ));
    }
    if args.len() != code.main_inputs.len() {
        return Err(Failure::new(
            "inputs",
            format!("expected {} arguments after --", code.main_inputs.len()),
        ));
    }
    let mut question = source.trim_end().to_owned();
    for ((name, ty), value) in code.main_inputs.iter().zip(args) {
        let literal = reading_value(ty, value)
            .ok_or_else(|| Failure::new("inputs", format!("expected argument {name}: {ty}")))?;
        write!(question, "\n{name} = {literal}").unwrap();
    }
    question.push_str("\nOutput:");
    let prompt = serde_json::json!({
        "ok": true,
        "schema": "blasto.read-prompt.v1",
        "messages": [
            {"role": "system", "content": crate::READING_GUIDE},
            {"role": "user", "content": question}
        ]
    });
    println!("{prompt}");
    Ok(())
}

pub fn affected(code: &Translation, name: &str, json: bool) -> Result<(), Failure> {
    let target = code
        .declarations
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| Failure::new("function", format!("unknown function {name:?}")))?;

    // Walk backwards from the selected function. Visit each name once even
    // when mutually recursive functions call each other.
    let mut callers: HashMap<&str, Vec<&str>> = HashMap::new();
    for f in &code.declarations {
        for call in &f.calls {
            callers.entry(call).or_default().push(&f.name);
        }
    }
    let mut affected = HashSet::from([name]);
    let mut pending = vec![name];
    while let Some(callee) = pending.pop() {
        if let Some(parents) = callers.get(callee) {
            for &caller in parents {
                if affected.insert(caller) {
                    pending.push(caller);
                }
            }
        }
    }

    // Report locations in file order without disclosing test inputs or answers.
    let functions = code
        .declarations
        .iter()
        .filter(|f| f.name != name && affected.contains(f.name.as_str()));
    let direct = |f: &Declaration| f.calls.iter().any(|call| call == name);
    // A handler can itself be the selected function, even with no callers.
    let routes = code
        .routes
        .iter()
        .filter(|r| affected.contains(r.helper.as_str()));
    let tests = code
        .tests
        .iter()
        .enumerate()
        .filter(|(_, t)| t.calls.iter().any(|call| affected.contains(call.as_str())));
    if json {
        // Preserve the v1 caller records for existing clients.
        let direct_callers = functions
            .clone()
            .filter(|f| direct(f))
            .map(|f| quoted(&f.name))
            .collect::<Vec<_>>()
            .join(",");
        let functions = functions
            .map(|f| format!(r#"{{"name":{},"line":{}}}"#, quoted(&f.name), f.line))
            .collect::<Vec<_>>()
            .join(",");
        let tests = tests
            .map(|(i, t)| format!(r#"{{"number":{},"line":{}}}"#, i + 1, t.line))
            .collect::<Vec<_>>()
            .join(",");
        let routes = routes
            .map(|r| {
                format!(
                    r#"{{"method":"GET","path":{},"handler":{},"line":{}}}"#,
                    quoted(&r.path),
                    quoted(&r.helper),
                    r.line
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        println!(
            r#"{{"ok":true,"schema":"blasto.affected.v1","function":{},"line":{},"callers":[{functions}],"tests":[{tests}],"direct_callers":[{direct_callers}],"routes":[{routes}]}}"#,
            quoted(name),
            target.line
        );
    } else {
        println!("Possible effects of changing {name} (line {})", target.line);
        if functions.clone().next().is_none()
            && routes.clone().next().is_none()
            && tests.clone().next().is_none()
        {
            println!("No callers, routes or related tests found in this file.");
        }
        for f in functions {
            let how = if direct(f) {
                "directly"
            } else {
                "through another function"
            };
            println!("- Function {} (line {}) calls {name} {how}", f.name, f.line);
        }
        for r in routes {
            println!("- GET {} uses {} (line {})", r.path, r.helper, r.line);
        }
        for (i, t) in tests {
            println!("- Test {} (line {})", i + 1, t.line);
        }
        println!("No tests ran. Use blasto test to run the full suite.");
    }
    Ok(())
}

fn as_json(code: &Translation) -> String {
    let mut out = String::from(r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#);
    for (i, f) in code.declarations.iter().enumerate() {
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
    out.push(']');
    // Keep existing reports byte-for-byte identical for files without records.
    if !code.records.is_empty() {
        out.push_str(r#","records":["#);
        for (i, record) in code.records.iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            let fields = record
                .fields
                .iter()
                .map(|(name, ty)| format!(r#"{{"name":{},"type":{}}}"#, quoted(name), quoted(ty)))
                .collect::<Vec<_>>()
                .join(",");
            write!(
                out,
                r#"{{"name":{},"line":{},"fields":[{fields}]}}"#,
                quoted(&record.name),
                record.line
            )
            .unwrap();
        }
        out.push(']');
    }
    out.push('}');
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

fn markdown(code: &Translation) -> String {
    let mut out = String::from("# Blasto API\n");
    for record in &code.records {
        let fields = record
            .fields
            .iter()
            .map(|(name, ty)| format!("{name}: {ty}"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            out,
            "\n## Record `{0}`\n\n`record {0} {{ {fields} }}`\n\nLine {1}",
            record.name, record.line
        )
        .unwrap();
    }
    for f in &code.declarations {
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
            as_json(&docs),
            concat!(
                r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#,
                r#"{"name":"echo","signature":"fn echo(text: str, n: u8) -> str !pure","line":3,"description":"Echo \"π\".\nSecond line.","pure":true},"#,
                r#"{"name":"main","signature":"fn main()","line":5,"description":"","pure":false},"#,
                r#"{"name":"count","signature":"fn count() -> u8","line":6,"description":"","pure":false}]}"#,
            )
        );
    }

    #[test]
    fn records_show_fields_in_order_without_constructor_values() {
        let docs = translate_docs(concat!(
            "record Product { name: str, price: u32 }\n",
            "record Gate { open: bool }\n",
            "fn main() { let tea = Product(name: \"private\", price: 4); print(tea.price) }\n",
        ))
        .unwrap();
        assert_eq!(
            as_json(&docs),
            concat!(
                r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#,
                r#"{"name":"main","signature":"fn main()","line":3,"description":"","pure":false}],"records":["#,
                r#"{"name":"Product","line":1,"fields":[{"name":"name","type":"str"},{"name":"price","type":"u32"}]},"#,
                r#"{"name":"Gate","line":2,"fields":[{"name":"open","type":"bool"}]}]}"#,
            )
        );
        assert_eq!(
            markdown(&docs),
            concat!(
                "# Blasto API\n\n## Record `Product`\n\n`record Product { name: str, price: u32 }`\n\nLine 1\n",
                "\n## Record `Gate`\n\n`record Gate { open: bool }`\n\nLine 2\n",
                "\n## `main`\n\n`fn main()`\n\nLine 3\n",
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
        assert_eq!(markdown(&docs), expected);
    }
}
