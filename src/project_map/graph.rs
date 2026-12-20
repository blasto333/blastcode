//! Keep bare names local to the declaring file. A named import is the only
//! edge that can join two files, even when the project contains many mains.
use super::symbols::Symbols;
use super::Entry;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

type Key<'a> = (&'a str, &'a str);

#[derive(Default)]
pub(super) struct Graph<'a> {
    files: BTreeMap<&'a str, &'a Symbols>,
    parents: HashMap<Key<'a>, Vec<Key<'a>>>,
    calls: HashMap<Key<'a>, Vec<Key<'a>>>,
    tests: HashMap<Key<'a>, Vec<(&'a str, usize)>>,
}

#[derive(Default, Serialize)]
struct Related<'a> {
    calls: Vec<&'a str>,
    callers: Vec<&'a str>,
    tests: BTreeSet<usize>,
    routes: Vec<&'a str>,
}

impl<'a> Graph<'a> {
    pub(super) fn new(files: &'a BTreeMap<String, Entry>) -> Self {
        let mut graph = Self::default();
        for (file, entry) in files {
            if let Ok(data) = &entry.symbols {
                graph.add(file, data);
            }
        }
        graph
    }

    pub(super) fn add(&mut self, file: &'a str, data: &'a Symbols) {
        self.files.insert(file, data);
        let mut imports = HashMap::new();
        for import in &data.imports {
            for name in &import.names {
                imports.insert(name.as_str(), import.from.as_str());
            }
        }
        let target = |name: &'a str| (imports.get(name).copied().unwrap_or(file), name);
        for f in &data.functions {
            let caller = (file, f.name.as_str());
            for call in &f.calls {
                let callee = target(call);
                self.parents.entry(callee).or_default().push(caller);
                self.calls.entry(caller).or_default().push(callee);
            }
        }
        for test in &data.tests {
            for call in &test.calls {
                self.tests
                    .entry(target(call))
                    .or_default()
                    .push((file, test.line));
            }
        }
    }

    pub(super) fn related(&self, file: &'a str, name: &'a str) -> Value {
        let start = (file, name);
        let mut by_file: BTreeMap<&str, Related> = BTreeMap::new();
        by_file.entry(file).or_default();
        for &(source, call) in self.calls.get(&start).into_iter().flatten() {
            by_file.entry(source).or_default().calls.push(call);
        }

        // Follow callers transitively. Grouping by file keeps line numbers
        // unambiguous, including test.each cases that share a source line.
        let mut reached = HashSet::from([start]);
        let mut pending = vec![start];
        while let Some(key) = pending.pop() {
            for &parent in self.parents.get(&key).into_iter().flatten() {
                if reached.insert(parent) {
                    by_file.entry(parent.0).or_default();
                    pending.push(parent);
                }
            }
            for &(source, line) in self.tests.get(&key).into_iter().flatten() {
                by_file.entry(source).or_default().tests.insert(line);
            }
        }

        for (&source, related) in &mut by_file {
            let Some(data) = self.files.get(source) else {
                continue;
            };
            for f in &data.functions {
                let key = (source, f.name.as_str());
                if reached.contains(&key) {
                    if key != start {
                        related.callers.push(&f.name);
                    }
                    if let Some(path) = &f.route {
                        related.routes.push(path);
                    }
                }
            }
        }
        let mut result = json!(by_file.remove(file).unwrap());
        if !by_file.is_empty() {
            result["modules"] = Value::Array(
                by_file
                    .into_iter()
                    .map(|(file, related)| {
                        let mut item = json!(related);
                        item["file"] = json!(file);
                        item
                    })
                    .collect(),
            );
        }
        result
    }
}
