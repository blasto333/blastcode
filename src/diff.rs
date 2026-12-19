//! Compare two checked snapshots. Never run either program or print its body.
use crate::backend::{self, quoted, Failure, Scratch};
use crate::frontend::{self, Declaration, Translation};
use crate::Options;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

struct Snapshot {
    source: String,
    code: Translation,
}

impl Snapshot {
    fn read(path: &Path) -> Result<Self, Failure> {
        let source = std::fs::read_to_string(path)?;
        let code = frontend::translate_docs(&source)?;
        let scratch = Scratch::new(&std::env::temp_dir())?;
        backend::compile(&scratch, &code, &Options::default(), true)?;
        Ok(Self { source, code })
    }

    fn paths(&self) -> BTreeSet<&str> {
        self.code.routes.iter().map(|r| r.path.as_str()).collect()
    }

    fn tests(&self) -> impl Iterator<Item = (&str, &str)> {
        self.code
            .tests
            .iter()
            .map(|t| (t.expr.as_str(), t.want.as_str()))
    }

    fn doc_tests(&self) -> Vec<(&str, &str)> {
        self.code
            .declarations
            .iter()
            .flat_map(|f| {
                f.doc_examples
                    .iter()
                    .map(|example| (f.name.as_str(), example.as_str()))
            })
            .collect()
    }

    // A repair has a narrower scope than a function's full implementation.
    // Split each file independently at the parser's final-expression range.
    fn split(&self, name: &str) -> Option<(&str, &str, &str)> {
        let expr = &self
            .code
            .functions
            .iter()
            .find(|f| f.name == name && f.pure)?
            .body;
        Some((
            &self.source[..expr.start],
            &self.source[expr.clone()],
            &self.source[expr.end..],
        ))
    }

    fn permits(&self, after: &Self, name: &str) -> bool {
        let (Some((left, old, right)), Some((prefix, new, suffix))) =
            (self.split(name), after.split(name))
        else {
            return false;
        };
        crate::replay::require_expression_scope(&self.code).is_ok()
            && crate::replay::require_expression_scope(&after.code).is_ok()
            && left == prefix
            && right == suffix
            && old != new
            && frontend::validate_replacement(new).is_ok()
    }
}

fn describe(f: &Declaration, json: bool) -> String {
    if json {
        let route = f.route.as_ref().map_or_else(|| "null".into(), |r| r.json());
        return format!(
            r#"{{"line":{},"signature":{},"pure":{},"route":{route}}}"#,
            f.line,
            quoted(&f.signature),
            f.pure
        );
    }
    let mut text = f.signature.clone();
    if let Some(r) = &f.route {
        text.push_str(&format!("  GET {} -> {}", r.path, r.field));
        for (name, max) in &r.params {
            text.push_str(&format!("  {name} <= {max}"));
        }
    }
    text
}

fn review(a: &Snapshot, b: &Snapshot, only: Option<&str>, json: bool) -> bool {
    let ok = only.is_none_or(|name| a.permits(b, name));
    let mut pairs = BTreeMap::new();
    for f in &a.code.declarations {
        pairs.insert(&f.name, (Some(f), None));
    }
    for f in &b.code.declarations {
        pairs.entry(&f.name).or_default().1 = Some(f);
    }

    let mut functions = Vec::new();
    let mut api_changed = false;
    for (name, (before, after)) in pairs {
        let signature = before.map(|f| &f.signature) != after.map(|f| &f.signature);
        // Compare effective HTTP contracts. A line number shift is not a route change.
        let route = |f: &Declaration| f.route.as_ref().map(|r| r.json());
        let get = before.and_then(route) != after.and_then(route);
        let body =
            before.map(|f| &a.source[f.body.clone()]) != after.map(|f| &b.source[f.body.clone()]);
        if !signature && !get && !body {
            continue;
        }
        api_changed |= signature || get;
        let kind = match (before, after) {
            (None, _) => "added",
            (_, None) => "removed",
            _ => "changed",
        };
        if json {
            let side = |f: Option<&Declaration>| {
                f.map_or_else(|| String::from("null"), |d| describe(d, true))
            };
            functions.push(format!(
                r#"{{"name":{},"kind":"{kind}","signature_changed":{signature},"get_changed":{get},"body_changed":{body},"before":{},"after":{}}}"#,
                quoted(name), side(before), side(after)
            ));
        } else {
            println!("{name} {kind}");
            if signature || get {
                if let Some(f) = before {
                    println!("  - {}", describe(f, false));
                }
                if let Some(f) = after {
                    println!("  + {}", describe(f, false));
                }
            }
            if body && kind == "changed" {
                println!("  Body changed");
            }
        }
    }

    let (old, new) = (a.paths(), b.paths());
    let source_changed = a.source != b.source;
    let tests_changed = !a.tests().eq(b.tests());
    let (tests_before, tests_after) = (a.code.tests.len(), b.code.tests.len());
    let (old_docs, new_docs) = (a.doc_tests(), b.doc_tests());
    let doc_tests_changed = old_docs != new_docs;
    let (doc_tests_before, doc_tests_after) = (old_docs.len(), new_docs.len());
    const SCOPE: &str = "Change only the final expression of the selected !pure helper using a valid repair expression. Files with loops or mutable locals are out of scope.";
    if json {
        let paths = |x: &BTreeSet<&str>, y: &BTreeSet<&str>| {
            x.difference(y)
                .map(|s| quoted(s))
                .collect::<Vec<_>>()
                .join(",")
        };
        let error = if ok {
            String::new()
        } else {
            format!(r#","code":"scope","message":{}"#, quoted(SCOPE))
        };
        println!(
            r#"{{"ok":{ok},"schema":"blasto.diff.v1"{error},"only_body":{},"source_changed":{source_changed},"api_changed":{api_changed},"get_added":[{}],"get_removed":[{}],"tests_changed":{tests_changed},"tests_before":{tests_before},"tests_after":{tests_after},"doc_tests_changed":{doc_tests_changed},"doc_tests_before":{doc_tests_before},"doc_tests_after":{doc_tests_after},"functions":[{}]}}"#,
            only.map_or_else(|| "null".into(), quoted),
            paths(&new, &old),
            paths(&old, &new),
            functions.join(",")
        );
    } else {
        let status = |changed| if changed { "changed" } else { "unchanged" };
        println!(
            "Source {}. API {}.",
            status(source_changed),
            status(api_changed)
        );
        for path in new.difference(&old) {
            println!("Added GET {path}");
        }
        for path in old.difference(&new) {
            println!("Removed GET {path}");
        }
        println!(
            "Tests {} ({tests_before} before, {tests_after} after).",
            status(tests_changed)
        );
        if doc_tests_before != 0 || doc_tests_after != 0 {
            println!(
                "Documentation tests {} ({doc_tests_before} before, {doc_tests_after} after).",
                status(doc_tests_changed)
            );
        }
        if !ok {
            eprintln!("blasto: scope: {SCOPE}");
        } else if let Some(name) = only {
            println!("Only the final expression of {name} changed.");
        }
    }
    ok
}

pub fn execute(mut args: Vec<String>) -> Result<ExitCode, String> {
    let json = args.iter().position(|a| a == "--json");
    if let Some(index) = json {
        args.remove(index);
    }
    let json = json.is_some();
    let error = |e: Failure, path: &Path| {
        if json {
            println!("{}", e.json(path));
            Ok(ExitCode::FAILURE)
        } else {
            Err(e.display(path))
        }
    };
    let valid = |s: &String| !s.starts_with('-') && crate::is_source(Path::new(s));
    let (before, after, only) = match args.as_slice() {
        [a, b] if valid(a) && valid(b) => (a, b, None),
        [a, b, flag, name]
            if valid(a)
                && valid(b)
                && flag == "--only-body"
                && name.starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
                && name.bytes().all(|c| c == b'_' || c.is_ascii_alphanumeric()) =>
        {
            (a, b, Some(name.as_str()))
        }
        _ => {
            return error(
                Failure::new(
                    "usage",
                    "blasto diff before.blasto after.blasto [--only-body name] [--json]",
                ),
                Path::new("diff"),
            )
        }
    };
    let a = match Snapshot::read(Path::new(before)) {
        Ok(s) => s,
        Err(e) => return error(e, Path::new(before)),
    };
    let b = match Snapshot::read(Path::new(after)) {
        Ok(s) => s,
        Err(e) => return error(e, Path::new(after)),
    };
    Ok(if review(&a, &b, only, json) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
