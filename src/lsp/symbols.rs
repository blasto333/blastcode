//! Editor lookups also need to work with a half-written declaration or import.
use super::{file_path, file_uri, range};
use crate::{frontend, modules, packages};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::OnceLock};

fn library() -> &'static [Value] {
    crate::stdlib::lsp_modules().as_array().unwrap()
}

fn builtins() -> &'static [Value] {
    static BUILTINS: OnceLock<Vec<Value>> = OnceLock::new();
    BUILTINS.get_or_init(|| serde_json::from_str(&crate::builtins::catalog_json()).unwrap())
}

fn field<'a>(item: &'a Value, key: &str) -> &'a str {
    item[key].as_str().unwrap_or_default()
}

fn module(path: &str) -> Option<&'static Value> {
    library().iter().find(|m| m["name"] == path)
}

fn signature(f: &Value) -> String {
    if let Some(sig) = f["signature"].as_str() {
        return sig.into();
    }
    let inputs = f["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{}({inputs}): {}", field(f, "name"), field(f, "result"))
}

fn completion(f: &Value, name: &str) -> Value {
    json!({"label":name,"kind":3,"detail":signature(f),"documentation":field(f,"description")})
}

fn hover(text: String, span: Value) -> Value {
    // Source comments must remain inert even in clients that support Markdown.
    json!({"contents":{"kind":"plaintext","value":text},"range":span})
}

fn identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

// Helpers can be named `cart.total`. Keep the two parts only when they sit
// next to the dot, matching the language rule for a namespaced name.
fn qualified_name<'a>(source: &'a str, words: &[Token<'a>], index: usize) -> Option<Token<'a>> {
    let first = *words.get(index)?;
    if !first.text.starts_with(identifier) {
        return None;
    }
    if let (Some(dot), Some(second)) = (words.get(index + 1), words.get(index + 2)) {
        if dot.text == "."
            && second.text.starts_with(identifier)
            && first.end() == dot.start
            && dot.end() == second.start
        {
            return Some(Token {
                text: &source[first.start..second.end()],
                start: first.start,
            });
        }
    }
    Some(first)
}

fn name_at<'a>(source: &'a str, words: &[Token<'a>], current: Token<'a>) -> Option<Token<'a>> {
    let index = words
        .iter()
        .position(|token| token.start == current.start)?;
    if index >= 2
        && words[index - 1].text == "."
        && words[index - 2].end() == words[index - 1].start
        && words[index - 1].end() == current.start
    {
        return qualified_name(source, words, index - 2);
    }
    qualified_name(source, words, index)
}

#[derive(Clone, Copy)]
struct Token<'a> {
    text: &'a str,
    start: usize,
}

impl Token<'_> {
    fn end(self) -> usize {
        self.start + self.text.len()
    }
}

// Keep byte spans for navigation, skipping comments and grouping literals so
// that names inside them cannot become declarations or references.
fn tokens(source: &str) -> Vec<Token<'_>> {
    let mut result = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |(_, r)| r);
            continue;
        }
        if rest.starts_with("/*") {
            rest = rest[2..].split_once("*/").map_or("", |(_, r)| r);
            continue;
        }
        let first = rest.chars().next().unwrap();
        let len = if matches!(first, '"' | '\'' | '`') {
            let mut chars = rest.char_indices().skip(1);
            let mut len = rest.len();
            while let Some((i, ch)) = chars.next() {
                if ch == first {
                    len = i + 1;
                    break;
                }
                if ch == '\\' {
                    chars.next();
                }
                if ch == '\n' && first != '`' {
                    len = i;
                    break;
                }
            }
            len
        } else if identifier(first) {
            rest.find(|c| !identifier(c)).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        if !first.is_whitespace() {
            result.push(Token {
                text: &rest[..len],
                start: source.len() - rest.len(),
            });
        }
        rest = &rest[len..];
    }
    result
}

// The compiler delegates general value checks to rustc. Catch unambiguous
// literal assignments and returns without building or executing a project.
pub(super) fn literal_mismatch(source: &str) -> Option<Value> {
    let words = tokens(source);
    let mut result_type = None;
    for (i, token) in words.iter().enumerate() {
        let at = |n: usize| words.get(i + n).map(|t| t.text);
        let (expected, value) = match token.text {
            "function" => {
                result_type = None;
                continue;
            }
            ")" if at(1) == Some(":") && at(3) == Some("{") => {
                result_type = at(2);
                continue;
            }
            "return" if at(2) == Some(";") => (result_type, words[i + 1]),
            "const" | "let" if at(2) == Some(":") && at(4) == Some("=") && at(6) == Some(";") => {
                (at(3), words[i + 5])
            }
            _ => continue,
        };
        let Some(expected) = expected else { continue };
        let category = match expected {
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "float" => "number",
            "boolean" | "string" => expected,
            _ => continue,
        };
        let found = match value.text {
            "true" | "false" => "boolean",
            s if s.starts_with(['"', '`']) => "string",
            s if s.bytes().all(|b| b.is_ascii_digit()) => "number",
            _ => continue,
        };
        if category != found {
            return Some(
                json!({"range":range(source,value.start,value.end()),"severity":1,"source":"Blasto",
                "message":format!("mismatched types: expected `{expected}`, found `{found}`")}),
            );
        }
    }
    None
}

struct Declaration<'a> {
    name: Token<'a>,
    kind: u8,
    start: usize,
    signature: &'a str,
    exported: bool,
}

fn declarations<'a>(source: &'a str, words: &[Token<'a>]) -> Vec<Declaration<'a>> {
    let mut result = Vec::new();
    let mut depth = 0usize;
    for (i, &token) in words.iter().enumerate() {
        let kind = match token.text {
            "{" => {
                depth += 1;
                continue;
            }
            "}" => {
                depth = depth.saturating_sub(1);
                continue;
            }
            "function" => 3,
            "interface" => 8,
            "enum" => 13,
            "type" => 25,
            _ => continue,
        };
        if depth != 0 {
            continue;
        }
        if words.get(i + 1).is_none() {
            break;
        }
        let Some(name) = qualified_name(source, words, i + 1) else {
            continue;
        };
        let exported = i > 0 && words[i - 1].text == "export";
        let start = if exported {
            words[i - 1].start
        } else {
            token.start
        };
        let mut end = name.end();
        for part in &words[i + 2..] {
            if matches!(part.text, "function" | "interface" | "enum")
                || (kind == 3 && part.text == "{")
            {
                break;
            }
            end = part.end();
            if part.text == "}" || (kind == 25 && part.text == ";") {
                break;
            }
        }
        result.push(Declaration {
            name,
            kind,
            start,
            signature: source[token.start..end].trim(),
            exported,
        });
    }
    result
}

fn declaration_result(
    method: &str,
    uri: &str,
    source: &str,
    d: &Declaration,
    span: Value,
) -> Value {
    if method == "textDocument/definition" {
        return json!({"uri":uri,"range":range(source,d.name.start,d.name.end())});
    }
    let mut docs = Vec::new();
    for line in source[..d.start]
        .trim_end()
        .lines()
        .rev()
        .skip_while(|line| line.trim_start().starts_with("@GET"))
    {
        let Some(doc) = line.trim().strip_prefix("///") else {
            break;
        };
        docs.push(doc.trim())
    }
    docs.reverse();
    hover(
        format!("{}\n\n{}", d.signature, docs.join("\n"))
            .trim_end()
            .into(),
        span,
    )
}

fn local_file(
    uri: &str,
    path: &str,
    documents: &HashMap<String, String>,
) -> Option<(String, String)> {
    let owner = file_path(uri)?;
    if path.starts_with(packages::PREFIX) {
        let mut session = packages::Session::open(&owner).ok()?;
        let resolved = session.resolve(path).ok()?;
        let _ = session.finish();
        let uri = file_uri(&resolved.entry);
        let source = documents
            .get(&uri)
            .cloned()
            .or_else(|| packages::read_package_module(&resolved.root, &resolved.entry).ok())?;
        return Some((uri, source));
    }
    let root = owner.parent()?;
    let target = modules::resolve(&owner, path).ok()?;
    let uri = file_uri(&target);
    let source = documents.get(&uri).cloned().or_else(|| {
        modules::read_module(&root.canonicalize().ok()?, target.strip_prefix(root).ok()?).ok()
    })?;
    Some((uri, source))
}

pub(super) fn request(
    method: &str,
    uri: &str,
    source: &str,
    offset: usize,
    documents: &HashMap<String, String>,
) -> Value {
    let words = tokens(source);
    let completing = method == "textDocument/completion";
    let hovering = method == "textDocument/hover";
    let index = words.partition_point(|t| t.start <= offset);
    let current = words[..index].last().filter(|t| offset <= t.end());
    if index >= 2 && words[index - 2].text == "from" && words[index - 1].text.starts_with('"') {
        let token = words[index - 1];
        let start = token.start + 1;
        let end = token.end() - usize::from(token.text.len() > 1 && token.text.ends_with('"'));
        if (start..=end).contains(&offset) {
            let span = range(source, start, end);
            if completing {
                return Value::Array(library().iter().map(|m|json!({"label":m["name"],"kind":9,"detail":m["summary"],"textEdit":{"range":span,"newText":m["name"]}})).collect());
            }
            if hovering {
                if let Some(m) = module(&source[start..end]) {
                    let exports = m["functions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|f| {
                            format!(
                                "{}\n{}\nExample: {}",
                                signature(f),
                                field(f, "description"),
                                field(f, "example")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    return hover(
                        format!("{}\n{}\n\n{exports}", field(m, "name"), field(m, "summary")),
                        span,
                    );
                }
            }
        }
    }
    if completing {
        // Do this before parsing imports. An empty or partial name isn't valid yet.
        for (i, pair) in words.windows(2).enumerate() {
            if pair[0].text != "import" || pair[1].text != "{" || offset < pair[1].end() {
                continue;
            }
            let Some(close) = words[i + 2..]
                .iter()
                .position(|t| t.text == "}")
                .map(|n| n + i + 2)
            else {
                continue;
            };
            if offset > words[close].start {
                continue;
            }
            let Some(path) = words.get(close + 2).map(|t| t.text.trim_matches('"')) else {
                continue;
            };
            if let Some(m) = module(path) {
                return Value::Array(
                    m["functions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|f| completion(f, field(f, "name")))
                        .collect(),
                );
            }
            if let Some((_, other)) = local_file(uri, path, documents) {
                return Value::Array(
                    declarations(&other, &tokens(&other))
                        .iter()
                        .filter(|d| d.exported)
                        .map(|d| json!({"label":d.name.text,"kind":d.kind,"detail":d.signature}))
                        .collect(),
                );
            }
            return json!([]);
        }
    }
    let token_name = current.map_or("", |t| t.text);
    let selected = current.and_then(|token| name_at(source, &words, *token));
    let name = selected.map_or(token_name, |token| token.text);
    if !completing && !token_name.starts_with(identifier) {
        return Value::Null;
    }
    let token_span = current
        .map(|t| range(source, t.start, t.end()))
        .unwrap_or_default();
    let qualified_span = selected
        .or(current.copied())
        .map(|t| range(source, t.start, t.end()))
        .unwrap_or_default();
    // Prefer `cart.total` when that helper exists. Enum variants such as
    // `Light.Red` still resolve the enum name `Light`.
    let candidates = if name == token_name {
        [name, ""]
    } else {
        [name, token_name]
    };
    let mut items = Vec::new();
    let decls = declarations(source, &words);
    if completing {
        items.extend(
            decls
                .iter()
                .map(|d| json!({"label":d.name.text,"kind":d.kind,"detail":d.signature})),
        );
    } else {
        for candidate in candidates {
            if candidate.is_empty() {
                continue;
            }
            if let Some(d) = decls.iter().find(|d| d.name.text == candidate) {
                let span = if candidate == token_name {
                    token_span.clone()
                } else {
                    qualified_span.clone()
                };
                return declaration_result(method, uri, source, d, span);
            }
        }
    }
    for import in frontend::imports(source).unwrap_or_default() {
        if let Some(m) = module(&import.path) {
            for alias in &import.names {
                let original = import.aliases.get(alias).unwrap_or(alias);
                let Some(f) = m["functions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|f| f["name"] == *original)
                else {
                    continue;
                };
                if completing {
                    items.push(completion(f, alias))
                } else if hovering
                    && (candidates.contains(&alias.as_str())
                        || (offset < import.end && candidates.contains(&original.as_str())))
                {
                    return hover(
                        format!(
                            "{}\n{}\n\n{}\n\nExample: {}",
                            signature(f),
                            import.path,
                            field(f, "description"),
                            field(f, "example")
                        ),
                        token_span.clone(),
                    );
                }
            }
        } else if import.rust.is_none() {
            if completing {
                items.extend(
                    import
                        .names
                        .iter()
                        .map(|n| json!({"label":n,"detail":import.path})),
                );
            } else {
                for candidate in candidates {
                    if candidate.is_empty() || !import.names.iter().any(|n| n == candidate) {
                        continue;
                    }
                    if let Some((target, other)) = local_file(uri, &import.path, documents) {
                        for d in declarations(&other, &tokens(&other)) {
                            if d.exported && d.name.text == candidate {
                                let span = if candidate == token_name {
                                    token_span.clone()
                                } else {
                                    qualified_span.clone()
                                };
                                return declaration_result(method, &target, &other, &d, span);
                            }
                        }
                    }
                }
            }
        }
    }
    if completing {
        items.extend(builtins().iter().map(|f| completion(f, field(f, "name"))));
        // console.log is a statement in the grammar, outside the builtin catalog.
        items.push(json!({"label":"console.log","kind":3,"detail":"console.log(value): void"}));
        for word in [
            "function",
            "interface",
            "enum",
            "type",
            "export",
            "import",
            "from",
            "as",
            "const",
            "let",
            "return",
            "if",
            "else",
            "match",
            "for",
            "of",
            "while",
            "break",
            "continue",
            "true",
            "false",
            "test",
            "void",
            "string",
            "boolean",
            "i8",
            "i16",
            "i32",
            "i64",
            "u8",
            "u16",
            "u32",
            "u64",
            "float",
            "bytes",
            "Map",
            "Set",
            "new",
            "fail",
            "rust",
        ] {
            items.push(json!({"label":word,"kind":14}))
        }
        return Value::Array(items);
    }
    if hovering {
        for f in builtins() {
            let full = field(f, "name");
            if full == name
                || full == token_name
                || (index >= 3
                    && words[index - 2].text == "."
                    && full.split_once('.') == Some((words[index - 3].text, token_name)))
            {
                return hover(
                    format!(
                        "{}\n\n{}\n\nExample: {}",
                        signature(f),
                        field(f, "description"),
                        field(f, "example")
                    ),
                    qualified_span,
                );
            }
        }
    }
    Value::Null
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn hover_text(value: &Value) -> &str {
        value["contents"]["value"].as_str().unwrap_or("")
    }

    fn labels(value: &Value) -> Vec<&str> {
        value
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["label"].as_str())
            .collect()
    }

    #[test]
    fn enum_name_in_a_variant_still_resolves() {
        let source = concat!(
            "/// Traffic light.\n",
            "enum Light { Red, Green }\n",
            "function main(): void { console.log(Light.Red); }\n",
        );
        let offset = source.rfind("Light.Red").unwrap();
        let docs = HashMap::new();
        let hover = request(
            "textDocument/hover",
            "file:///light.blasto",
            source,
            offset,
            &docs,
        );
        assert!(
            hover_text(&hover).contains("enum Light { Red, Green }"),
            "{hover}"
        );
        assert!(hover_text(&hover).contains("Traffic light."), "{hover}");
        let definition = request(
            "textDocument/definition",
            "file:///light.blasto",
            source,
            offset,
            &docs,
        );
        assert_eq!(definition["range"]["start"]["line"], 1, "{definition}");
    }

    #[test]
    fn namespaced_helper_wins_over_the_prefix() {
        let source = concat!(
            "function cart(): u32 { return 1; }\n",
            "function cart.total(n: u32): u32 { return n; }\n",
            "function main(): void { console.log(cart.total(2)); }\n",
        );
        let offset = source.rfind("cart.total").unwrap();
        let hover = request(
            "textDocument/hover",
            "file:///cart.blasto",
            source,
            offset,
            &HashMap::new(),
        );
        assert!(
            hover_text(&hover).contains("function cart.total(n: u32): u32"),
            "{hover}"
        );
        assert!(
            !hover_text(&hover).contains("function cart(): u32"),
            "{hover}"
        );
    }

    #[test]
    fn imported_enum_name_in_a_variant_still_resolves() {
        let root = std::env::temp_dir().join(format!(
            "blasto-lsp-enum-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let lights = root.join("lights.blasto");
        let main = root.join("main.blasto");
        let library = "/// Traffic light.\nexport enum Light { Red, Green }\n";
        let source = concat!(
            "import { Light } from \"./lights.blasto\";\n",
            "function main(): void { console.log(Light.Red); }\n",
        );
        fs::write(&lights, library).unwrap();
        fs::write(&main, source).unwrap();
        let uri = super::file_uri(&main);
        let library_uri = super::file_uri(&lights);
        let mut docs = HashMap::new();
        docs.insert(library_uri, library.into());
        let offset = source.rfind("Light.Red").unwrap();
        let hover = request("textDocument/hover", &uri, source, offset, &docs);
        assert!(
            hover_text(&hover).contains("enum Light { Red, Green }"),
            "{hover}"
        );
        let definition = request("textDocument/definition", &uri, source, offset, &docs);
        assert!(
            definition["uri"]
                .as_str()
                .unwrap_or("")
                .ends_with("/lights.blasto"),
            "{definition}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn incomplete_declaration_keeps_later_names() {
        let source = concat!(
            "function (\n",
            "/// Price in cents.\n",
            "function price(): u32 { return 12; }\n",
            "function main(): void { console.log(price()); }\n",
        );
        let names: Vec<_> = declarations(source, &tokens(source))
            .into_iter()
            .map(|declaration| declaration.name.text)
            .collect();
        assert_eq!(names, ["price", "main"]);
        let docs = HashMap::new();
        let items = request(
            "textDocument/completion",
            "file:///shop.blasto",
            source,
            0,
            &docs,
        );
        let found = labels(&items);
        assert!(found.contains(&"price"), "{items}");
        assert!(found.contains(&"main"), "{items}");
        let offset = source.rfind("price()").unwrap();
        let hover = request(
            "textDocument/hover",
            "file:///shop.blasto",
            source,
            offset,
            &docs,
        );
        assert!(hover_text(&hover).contains("Price in cents."), "{hover}");
        let definition = request(
            "textDocument/definition",
            "file:///shop.blasto",
            source,
            offset,
            &docs,
        );
        assert_eq!(definition["range"]["start"]["line"], 2, "{definition}");
    }
}
