//! Project metadata comes only from the parser. Read the source again for snippets.
use crate::{frontend, modules::Project};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Symbols {
    pub(super) functions: Vec<Function>,
    pub(super) records: Vec<Record>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) enums: Vec<Enum>,
    pub(super) tests: Vec<Test>,
    pub(super) imports: Vec<Import>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Import {
    pub(super) line: usize,
    pub(super) from: String,
    pub(super) names: Vec<String>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    type_parameters: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Enum {
    pub(super) name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exported: bool,
    pub(super) line: usize,
    variants: Vec<String>,
}

impl Enum {
    pub(super) fn item(&self, file: &str) -> Value {
        let mut item = json!({"kind":"enum","file":file,"line":self.line,
                              "name":self.name,"variants":self.variants});
        if self.exported {
            item["exported"] = Value::Bool(true);
        }
        item
    }
}

// Live lookups and portable snapshots show the same declaration metadata.
impl Import {
    pub(super) fn item(&self, file: &str) -> Value {
        json!({"file":file,"line":self.line,"from":self.from,"names":self.names})
    }
}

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
        if !self.type_parameters.is_empty() {
            item["type_parameters"] = json!(self.type_parameters);
        }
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

fn declarations(project: &Project) -> Result<(frontend::Translation, HashSet<String>), usize> {
    let end = project.files.get(1).map_or(usize::MAX, |file| file.line);
    let skip_line = |line| {
        if line < end {
            return line;
        }
        // Files are in depth-first order. Point at the entry import that
        // introduced this dependency. It also has its own local skip location.
        let entry = &project.files[0];
        let index = project.files.partition_point(|file| file.line <= line) - 1;
        entry
            .imports
            .iter()
            .zip(&entry.targets)
            .filter(|(_, target)| **target <= index)
            .max_by_key(|(_, target)| *target)
            .map_or(1, |(import, _)| import.line)
    };
    let mut docs = frontend::translate_map(project).map_err(|error| skip_line(error.line))?;
    // Resolve calls against the whole program, but index each declaration
    // only under its own file, with the original one-based line number.
    let mut names = HashSet::new();
    for f in &docs.declarations {
        if !names.insert(f.name.clone()) {
            return Err(skip_line(f.line));
        }
    }
    docs.declarations.retain(|f| f.line < end);
    docs.records.retain(|r| r.line < end);
    docs.enums.retain(|e| e.line < end);
    docs.tests.retain(|test| test.line < end);
    Ok((docs, names))
}

pub(super) fn parse(project: &Project) -> Result<Symbols, usize> {
    let (docs, names) = declarations(project)?;
    let entry = &project.files[0];
    let imports = entry
        .imports
        .iter()
        .zip(&entry.targets)
        .map(|(import, &index)| Import {
            line: import.line,
            from: super::key_for(&project.files[index].path),
            names: import.names.clone(),
        })
        .collect();
    // Keep only resolved helpers, in order of first call.
    let local = |mut calls: Vec<String>| {
        let mut seen = HashSet::new();
        calls.retain(|call| names.get(call).is_some_and(|name| seen.insert(name)));
        calls
    };
    Ok(Symbols {
        imports,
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
                type_parameters: r.params,
            })
            .collect(),
        enums: docs
            .enums
            .into_iter()
            .map(|e| Enum {
                variants: e.variants.iter().map(|v| v.label()).collect(),
                name: e.name,
                exported: e.exported,
                line: e.line,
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

pub(super) fn snippet(project: &Project, name: &str) -> Option<String> {
    let (docs, _) = declarations(project).ok()?;
    let source = &project.source[..project.files[0].end];
    if let Some(f) = docs.declarations.into_iter().find(|f| f.name == name) {
        let prefix = if f.exported { "export " } else { "" };
        return Some(format!("{prefix}{} {}", f.signature, source.get(f.body)?));
    }
    if let Some(choice) = docs.enums.iter().find(|e| e.name == name) {
        return Some(choice.source());
    }
    let record = docs.records.into_iter().find(|r| r.name == name)?;
    let fields = record
        .fields
        .iter()
        .map(|(key, ty)| format!("{key}: {ty}"))
        .collect::<Vec<_>>()
        .join("; ");
    let prefix = if record.exported { "export " } else { "" };
    let title = record.title();
    Some(format!("{prefix}interface {title} {{ {fields}; }}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_map::graph::Graph;

    fn project(source: &str) -> Project {
        Project::load_with("source.blasto".as_ref(), source.into(), |_| unreachable!()).unwrap()
    }

    fn parse(source: &str) -> Result<Symbols, usize> {
        super::parse(&project(source))
    }

    fn snippet(source: &str, name: &str) -> Option<String> {
        super::snippet(&project(source), name)
    }

    impl Symbols {
        fn related(&self, name: &str) -> Value {
            let mut graph = Graph::default();
            graph.add("source.blasto", self);
            graph.related("source.blasto", name)
        }
    }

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
