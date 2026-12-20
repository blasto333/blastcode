//! Project metadata comes only from the parser. Read the source again for snippets.
use crate::frontend;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Symbols {
    pub(super) functions: Vec<Function>,
    pub(super) records: Vec<Record>,
    pub(super) tests: Vec<Test>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Function {
    pub(super) name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exported: bool,
    pub(super) line: usize,
    pub(super) signature: String,
    pub(super) calls: Vec<String>,
    pub(super) route: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Record {
    pub(super) name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exported: bool,
    pub(super) line: usize,
    pub(super) fields: Vec<(String, String)>,
}

// Live lookups and portable snapshots show the same declaration metadata.
impl Function {
    pub(super) fn item(&self, file: &str) -> Value {
        let mut item = json!({"kind":"function","file":file,"line":self.line,
                              "name":self.name,"signature":self.signature});
        if self.exported {
            item["exported"] = Value::Bool(true);
        }
        item
    }
}

impl Record {
    pub(super) fn item(&self, file: &str) -> Value {
        let fields: Vec<_> = self
            .fields
            .iter()
            .map(|(name, ty)| json!({"name":name,"type":ty}))
            .collect();
        let mut item = json!({"kind":"record","file":file,"line":self.line,
                              "name":self.name,"fields":fields});
        if self.exported {
            item["exported"] = Value::Bool(true);
        }
        item
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Test {
    pub(super) line: usize,
    pub(super) calls: Vec<String>,
}

fn declarations(source: &str) -> Result<(frontend::Translation, HashSet<String>), usize> {
    let docs = frontend::translate_docs(source).map_err(|e| e.line)?;
    // A parse-only pass can accept duplicate helpers. Never guess which one to show.
    let mut names = HashSet::new();
    for f in &docs.declarations {
        if !names.insert(f.name.clone()) {
            return Err(f.line);
        }
    }
    Ok((docs, names))
}

pub(super) fn parse(source: &str) -> Result<Symbols, usize> {
    let (docs, names) = declarations(source)?;
    // Retain only same-file declarations, in order of first call.
    let local = |mut calls: Vec<String>| {
        let mut seen = HashSet::new();
        calls.retain(|call| names.get(call).is_some_and(|name| seen.insert(name)));
        calls
    };
    Ok(Symbols {
        functions: docs
            .declarations
            .into_iter()
            .map(|f| Function {
                name: f.name,
                exported: f.exported,
                line: f.line,
                signature: f.signature,
                calls: local(f.calls),
                route: f.route.map(|r| r.path),
            })
            .collect(),
        records: docs
            .records
            .into_iter()
            .map(|r| Record {
                name: r.name,
                exported: r.exported,
                line: r.line,
                fields: r.fields,
            })
            .collect(),
        tests: docs
            .tests
            .into_iter()
            .map(|t| Test {
                line: t.line,
                calls: local(t.calls),
            })
            .collect(),
    })
}

pub(super) fn snippet(source: &str, name: &str) -> Option<String> {
    let (docs, _) = declarations(source).ok()?;
    if let Some(f) = docs.declarations.into_iter().find(|f| f.name == name) {
        let prefix = if f.exported { "export " } else { "" };
        return Some(format!("{prefix}{} {}", f.signature, source.get(f.body)?));
    }
    let record = docs.records.into_iter().find(|r| r.name == name)?;
    let fields = record
        .fields
        .iter()
        .map(|(key, ty)| format!("{key}: {ty}"))
        .collect::<Vec<_>>()
        .join("; ");
    let prefix = if record.exported { "export " } else { "" };
    Some(format!("{prefix}interface {name} {{ {fields}; }}"))
}

impl Symbols {
    pub(super) fn related(&self, name: &str) -> Value {
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut calls: &[String] = &[];
        for f in &self.functions {
            if f.name == name {
                calls = &f.calls;
            }
            for call in &f.calls {
                parents.entry(call).or_default().push(&f.name);
            }
        }

        // Walk reverse edges once, then report the matches in source order.
        let mut reached = HashSet::from([name]);
        let mut pending = vec![name];
        while let Some(callee) = pending.pop() {
            if let Some(direct) = parents.get(callee) {
                for &caller in direct {
                    if reached.insert(caller) {
                        pending.push(caller);
                    }
                }
            }
        }
        let affected = self
            .functions
            .iter()
            .filter(|f| reached.contains(f.name.as_str()));
        let callers: Vec<_> = affected
            .clone()
            .filter(|f| f.name != name)
            .map(|f| &f.name)
            .collect();
        let routes: Vec<_> = affected.filter_map(|f| f.route.as_deref()).collect();
        let mut tests: Vec<_> = self
            .tests
            .iter()
            .filter(|t| t.calls.iter().any(|call| reached.contains(call.as_str())))
            .map(|t| t.line)
            .collect();
        // A test range expands to several cases on a single source line.
        tests.dedup();
        json!({"calls": calls, "callers": callers, "tests": tests, "routes": routes})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_helpers_lead_to_routes_and_tests_through_array_methods() {
        let symbols = parse(concat!(
            "function shop.open(seats: u32): boolean { return seats > 0; }\n",
            "function available(): boolean { return [0, 2].some(shop.open); }\n",
            "@GET(\"/seats\") function seats(): string { return available() ? \"Open\" : \"Full\"; }\n",
            "test(available() === true);\n",
            "test([0].every(shop.open) === false);\n",
            "function main(): void {}",
        ))
        .unwrap();
        assert_eq!(
            symbols.related("shop.open"),
            json!({"calls": [], "callers": ["available", "seats"], "tests": [4, 5], "routes": ["/seats"]})
        );
    }

    #[test]
    fn follows_local_calls_through_cycles_and_test_ranges() {
        let symbols = parse(concat!(
            "function cart.total(n:u32):u32 { return next(n) + next(n); }\n",
            "function next(n:u32):u32 { return cart.total(n); }\n",
            "@GET(\"/price\") function price(n:u32):u32 { return next(n); }\n",
            "test.each(1, 3, n => price(n) === n);\n",
            "test(1 === cart.total(2));\n",
            "function main(): void { console.log(price(5)); console.log([1].length); }",
        ))
        .unwrap();
        assert_eq!(
            symbols.related("cart.total"),
            json!({
                "calls": ["next"], "callers": ["next", "price", "main"],
                "tests": [4, 5], "routes": ["/price"]
            })
        );
        assert_eq!(symbols.related("price")["routes"], json!(["/price"]));
        assert_eq!(symbols.related("main")["calls"], json!(["price"]));
    }

    #[test]
    fn index_excludes_private_text_and_snippets_stop_at_the_closing_brace() {
        let source = concat!(
            "interface Item { count:u32; label:string; }\n",
            "/// outside\nfunction echo(// outside\ns:string):string ",
            "{ // inside }\r\n const label = s; return label; } test(echo(\"input\") === \"want\");\n",
            "function main(): void { console.log(\"private\"); }",
        );
        let data = serde_json::to_string(&parse(source).unwrap()).unwrap();
        for text in ["outside", "inside", "input", "want", "private"] {
            assert!(!data.contains(text));
        }
        let restored: Symbols = serde_json::from_str(&data).unwrap();
        assert_eq!(restored.related("echo")["tests"], json!([5]));
        assert_eq!(
            snippet(source, "echo").unwrap(),
            "function echo(s: string): string { // inside }\r\n const label = s; return label; }"
        );
        assert_eq!(
            snippet(source, "Item").unwrap(),
            "interface Item { count: u32; label: string; }"
        );
        assert_eq!(snippet(source, "missing"), None);
    }

    #[test]
    fn reports_only_the_line_for_invalid_or_ambiguous_source() {
        let duplicate = "function x():u8 { return 1; }\nfunction x():u8 { return 2; }\nfunction main(): void {}";
        assert_eq!(parse(duplicate).unwrap_err(), 2);
        assert_eq!(snippet(duplicate, "x"), None);
        assert_eq!(parse("function main(): void {}\n?").unwrap_err(), 2);
    }
}
