//! Compare two checked snapshots. Never run either program or print its body.
use crate::backend::{self, quoted, Failure, Scratch};
use crate::frontend::{self, Declaration, Enum, Record, Translation};
use crate::Options;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

struct Snapshot {
    source: String,
    code: Translation,
}

impl Snapshot {
    fn read(path: &Path, replacement: Option<&str>) -> Result<Self, Failure> {
        let source = std::fs::read_to_string(path)?;
        let code = match replacement {
            Some(name) => frontend::translate_review(&source, name)?,
            None => frontend::translate_docs(&source)?,
        };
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
            .find(|f| f.name == name && f.pure && !f.body.is_empty())?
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
        let export = if f.exported {
            r#","exported":true"#
        } else {
            ""
        };
        return format!(
            r#"{{"line":{},"signature":{},"pure":{},"route":{route}{export}}}"#,
            f.line,
            quoted(&f.signature),
            f.pure
        );
    }
    let mut text = f.signature.clone();
    if f.exported {
        text.insert_str(0, "export ");
    }
    if let Some(r) = &f.route {
        text.push_str(&format!("  GET {} -> {}", r.path, r.field));
        for param in &r.params {
            if param.min > 0 {
                text.push_str(&format!(
                    "  {0} >= {1} && {0} <= {2}",
                    param.name, param.min, param.max
                ));
            } else {
                text.push_str(&format!("  {} <= {}", param.name, param.max));
            }
        }
    }
    text
}

// Compare ordered field declarations, ignoring record locations and formatting.
fn record_changes<'a>(before: &'a [Record], after: &'a [Record]) -> Vec<(&'a str, &'static str)> {
    let shape = |r: &'a Record| (r.name.as_str(), (r.exported, &r.params, &r.fields));
    changes(before.iter().map(shape), after.iter().map(shape))
}

// The order of variants does not matter to a match, but it is part of the source.
fn enum_changes<'a>(before: &'a [Enum], after: &'a [Enum]) -> Vec<(&'a str, &'static str)> {
    let shape = |e: &'a Enum| (e.name.as_str(), (e.exported, &e.variants));
    changes(before.iter().map(shape), after.iter().map(shape))
}

fn changes<'a, T: PartialEq + Copy>(
    before: impl Iterator<Item = (&'a str, T)>,
    after: impl Iterator<Item = (&'a str, T)>,
) -> Vec<(&'a str, &'static str)> {
    let mut pairs: BTreeMap<&str, (Option<T>, Option<T>)> = BTreeMap::new();
    for (name, shape) in before {
        pairs.insert(name, (Some(shape), None));
    }
    for (name, shape) in after {
        pairs.entry(name).or_insert((None, None)).1 = Some(shape);
    }
    pairs
        .into_iter()
        .filter_map(|(name, (old, new))| {
            let kind = match (old, new) {
                (None, _) => "added",
                (_, None) => "removed",
                _ if old == new => return None,
                _ => "changed",
            };
            Some((name, kind))
        })
        .collect()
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
    let has_records = !a.code.records.is_empty() || !b.code.records.is_empty();
    let records = record_changes(&a.code.records, &b.code.records);
    let has_enums = !a.code.enums.is_empty() || !b.code.enums.is_empty();
    let enums = enum_changes(&a.code.enums, &b.code.enums);
    let mut api_changed = !records.is_empty() || !enums.is_empty();
    for (name, (before, after)) in pairs {
        let signature =
            before.map(|f| (f.exported, &f.signature)) != after.map(|f| (f.exported, &f.signature));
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
    let scope = || {
        let limits = if has_records {
            "loops, mutable locals or records"
        } else {
            "loops or mutable locals"
        };
        format!("Change only the final expression of the selected pure helper using a valid repair expression. Files with {limits} are out of scope.")
    };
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
            format!(r#","code":"scope","message":{}"#, quoted(&scope()))
        };
        let list = |used: bool, key: &str, changes: &[(&str, &str)]| {
            if !used {
                return String::new();
            }
            let changes = changes
                .iter()
                .map(|(name, kind)| format!(r#"{{"name":{},"kind":"{kind}"}}"#, quoted(name)))
                .collect::<Vec<_>>()
                .join(",");
            format!(r#","{key}":[{changes}]"#)
        };
        let records = list(has_records, "records", &records) + &list(has_enums, "enums", &enums);
        println!(
            r#"{{"ok":{ok},"schema":"blasto.diff.v1"{error},"only_body":{},"source_changed":{source_changed},"api_changed":{api_changed},"get_added":[{}],"get_removed":[{}],"tests_changed":{tests_changed},"tests_before":{tests_before},"tests_after":{tests_after},"doc_tests_changed":{doc_tests_changed},"doc_tests_before":{doc_tests_before},"doc_tests_after":{doc_tests_after},"functions":[{}]{records}}}"#,
            only.map_or_else(|| "null".into(), quoted),
            paths(&new, &old),
            paths(&old, &new),
            functions.join(",")
        );
    } else {
        let status = |changed| if changed { "changed" } else { "unchanged" };
        for (name, kind) in records {
            println!("Record {name} {kind}");
        }
        for (name, kind) in enums {
            println!("Enum {name} {kind}");
        }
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
            eprintln!("blasto: scope: {}", scope());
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
    let a = match Snapshot::read(Path::new(before), None) {
        Ok(s) => s,
        Err(e) => return error(e, Path::new(before)),
    };
    let b = match Snapshot::read(Path::new(after), only) {
        Ok(s) => s,
        Err(e) => return error(e, Path::new(after)),
    };
    Ok(if review(&a, &b, only, json) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_compare_field_names_types_and_order_but_ignore_line_numbers() {
        let before = frontend::translate_docs(
            "interface Product { name: string; price: u32; }
             interface Stock { count: u8; }
             interface Guest { first: string; }
             interface Ticket { seat: u8; }
             interface Old { id: u8; }
             function main(): void {}",
        )
        .unwrap();
        let after = frontend::translate_docs(
            "interface Ticket {seat:u8;}
             interface Guest { last: string; }
             interface Product { price: u32; name: string; }
             interface Stock { count: u16; }
             interface New { id: u8; }
             function main(): void {}",
        )
        .unwrap();
        assert_eq!(
            record_changes(&before.records, &after.records),
            [
                ("Guest", "changed"),
                ("New", "added"),
                ("Old", "removed"),
                ("Product", "changed"),
                ("Stock", "changed"),
            ]
        );
    }
}
