//! An offline directory of declarations. No source paths come from the cache.
mod cache;
mod export;
mod graph;
mod notes;
mod symbols;

use crate::backend::Failure;
use crate::modules::{linked, read_source, Project, MAX_FILE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SCHEMA: &str = "blasto.map.v1";
const USAGE: &str =
    "usage: blasto map [directory] [--find name [--file path] [--source] [--notes] | --save | --check] [--json]";
const MAX_IMPORTS: usize = 64 * 1024 * 1024;
const MAX_PROJECT: usize = 32 * 1024 * 1024;
const LIMIT: &str = "choose a smaller directory (up to 4096 Blasto files, 32 MiB total)";

#[derive(Default)]
struct Query {
    root: PathBuf,
    name: Option<String>,
    file: Option<String>,
    source: bool,
    notes: bool,
    export: Option<bool>,
}

fn arguments(args: Vec<String>) -> Result<Query, String> {
    let mut query = Query::default();
    let mut json = false;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let value = |v: Option<String>| {
            v.filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or(USAGE)
        };
        match flag.as_str() {
            "--find" if query.name.is_none() => query.name = Some(value(args.next())?),
            "--file" if query.file.is_none() => {
                let key = value(args.next())?;
                if key.contains('\\')
                    || key.contains(':')
                    || key.split('/').any(|s| matches!(s, "" | "." | ".."))
                    || !crate::is_source(Path::new(&key))
                {
                    return Err("use a relative .blasto file path with / separators".into());
                }
                query.file = Some(key);
            }
            "--json" if !json => json = true,
            "--save" | "--check" if query.export.is_none() => {
                query.export = Some(flag == "--check")
            }
            "--source" if !query.source => query.source = true,
            "--notes" if !query.notes => query.notes = true,
            _ if !flag.starts_with('-')
                && !flag.is_empty()
                && query.root.as_os_str().is_empty() =>
            {
                query.root = PathBuf::from(flag);
            }
            _ => return Err(USAGE.into()),
        }
    }
    if query.export.is_some() && query.name.is_some()
        || query.name.is_none() && (query.source || query.file.is_some() || query.notes)
    {
        return Err(USAGE.into());
    }
    if query.root.as_os_str().is_empty() {
        query.root = PathBuf::from(".");
    }
    // Strip a trailing slash or "/." before checking the final directory itself.
    query.root = query.root.components().collect();
    let meta = query
        .root
        .symlink_metadata()
        .map_err(|_| "cannot open project directory")?;
    if !meta.is_dir() || linked(&meta) {
        return Err("choose a project directory without a symbolic link".into());
    }
    query.root = query
        .root
        .canonicalize()
        .map_err(|_| "cannot resolve project directory")?;
    Ok(query)
}

#[derive(Serialize, Deserialize)]
struct Entry {
    fingerprint: u64,
    dependencies: Dependencies,
    symbols: Result<symbols::Symbols, usize>,
}

type Files = BTreeMap<String, Entry>;
// A missing import must trigger a refresh if it appears later.
type Dependencies = BTreeMap<String, Option<u64>>;
type Sources = BTreeMap<String, Source>;

struct Source {
    bytes: Vec<u8>,
    fingerprint: u64,
}

fn key_for(path: &Path) -> String {
    path.iter()
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn discover(root: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut pending = vec![root.to_owned()];
    let mut files = BTreeMap::new();
    let mut visited = 0;
    while let Some(dir) = pending.pop() {
        for child in fs::read_dir(&dir).map_err(|_| "cannot list project directory")? {
            visited += 1;
            if visited > 100_000 {
                return Err("over 100000 entries, choose a smaller directory".into());
            }
            let entry = child.map_err(|_| "cannot list project entry")?;
            let kind = entry
                .file_type()
                .map_err(|_| "cannot inspect project entry")?;
            if !(kind.is_dir() || kind.is_file() && crate::is_source(Path::new(&entry.file_name())))
            {
                continue;
            }
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                return Err("map needs UTF-8 file names".into());
            };
            if name.starts_with('.')
                || matches!(
                    name,
                    "target" | "dist" | "build" | "vendor" | "node_modules"
                )
            {
                continue;
            }
            #[cfg(windows)]
            if linked(
                &path
                    .symlink_metadata()
                    .map_err(|_| "cannot inspect project entry")?,
            ) {
                continue;
            }
            if kind.is_dir() {
                pending.push(path);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .map_err(|_| "path outside project")?;
                let key = key_for(rel);
                if key.contains(['\\', ':']) || key.chars().any(char::is_control) {
                    return Err("unsupported file name in project".into());
                }
                if files.len() >= 4096 {
                    return Err(LIMIT.into());
                }
                files.insert(key, path);
            }
        }
    }
    Ok(files)
}

// A change detector for local metadata, never an identity or authorization check.
fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

// This is the only source of files for the loader, even for imports.
// Never use an import path or cached dependency as a filesystem path.
fn sources(paths: &BTreeMap<String, PathBuf>) -> Result<Sources, String> {
    let mut sources = Sources::new();
    let mut total = 0;
    for (key, path) in paths {
        let bytes = read_source(path).map_err(|e| format!("cannot read {key}: {e}"))?;
        total += bytes.len();
        if total > MAX_PROJECT {
            return Err(LIMIT.into());
        }
        sources.insert(
            key.clone(),
            Source {
                fingerprint: fingerprint(&bytes),
                bytes,
            },
        );
    }
    Ok(sources)
}

fn project(key: &str, sources: &Sources, deps: &mut Dependencies) -> Result<Project, usize> {
    let source = std::str::from_utf8(&sources[key].bytes).map_err(|_| 1usize)?;
    let path = Path::new(key);
    Project::load_with(path, source.to_owned(), |candidate| {
        let name = key_for(candidate);
        let dep = sources.get(&name);
        deps.insert(name, dep.map(|s| s.fingerprint));
        let dep = dep.ok_or_else(|| Failure::io("import not in map"))?;
        String::from_utf8(dep.bytes.clone()).map_err(|_| Failure::io("expected UTF-8"))
    })
    .map_err(|error| {
        if error.file().is_none_or(|file| file == path) {
            error.line().unwrap_or(1)
        } else {
            // Keep the skip location in this file, not a dependency.
            crate::frontend::imports(source)
                .ok()
                .and_then(|v| v.first().map(|i| i.line))
                .unwrap_or(1)
        }
    })
}

fn index(sources: &Sources, mut previous: Files) -> Result<(Files, usize, bool), String> {
    let mut files = Files::new();
    let mut refreshed = 0;
    let mut remaining = MAX_IMPORTS;
    for (key, source) in sources {
        let entry = previous
            .remove(key)
            .filter(|e| {
                e.fingerprint == source.fingerprint
                    && e.dependencies
                        .iter()
                        .all(|(name, prior)| sources.get(name).map(|s| s.fingerprint) == *prior)
            })
            .unwrap_or_else(|| {
                refreshed += 1;
                let mut dependencies = Dependencies::new();
                let symbols =
                    project(key, sources, &mut dependencies).and_then(|p| symbols::parse(&p));
                Entry {
                    fingerprint: source.fingerprint,
                    dependencies,
                    symbols,
                }
            });
        // Bound work when many small entries share one large dependency.
        // Count the same bytes on a warm cache as on a cold run.
        for dep in entry.dependencies.keys().filter_map(|k| sources.get(k)) {
            remaining = remaining
                .checked_sub(dep.bytes.len())
                .ok_or("choose a smaller directory (up to 64 MiB of imports across map entries)")?;
        }
        files.insert(key.clone(), entry);
    }
    Ok((files, refreshed, !previous.is_empty()))
}

fn search(query: Query) -> Result<Value, String> {
    if let Some(check) = query.export {
        return export::run(&query.root, check);
    }
    let paths = discover(&query.root)?;
    let sources = sources(&paths)?;
    let (cache_path, previous) = cache::load(&query.root)?;
    let (files, refreshed, removed) = index(&sources, previous)?;
    if refreshed > 0 || removed {
        cache::save(&cache_path, &query.root, &files)?;
    }
    let graph = query.name.as_ref().map(|_| graph::Graph::new(&files));
    let mut imports = Vec::new();
    let mut skipped = Vec::new();
    let mut matches = Vec::new();
    let selected = |name: &str| query.name.as_deref().is_none_or(|filter| filter == name);
    for (key, entry) in &files {
        if query.file.as_ref().is_some_and(|f| f != key) {
            continue;
        }
        let data = match &entry.symbols {
            Ok(data) => data,
            Err(line) => {
                skipped.push(json!({"file":key,"line":line}));
                continue;
            }
        };
        let before = matches.len();
        for record in data.records.iter().filter(|r| selected(&r.name)) {
            matches.push(record.item(key));
        }
        for choice in data.enums.iter().filter(|e| selected(&e.name)) {
            matches.push(choice.item(key));
        }
        for function in data.functions.iter().filter(|f| selected(&f.name)) {
            let mut item = function.item(key);
            if let Some(graph) = &graph {
                item["related"] = graph.related(key, &function.name);
            }
            matches.push(item);
        }
        if matches.len() > before {
            imports.extend(data.imports.iter().map(|import| import.item(key)));
        }
    }
    if query.source || query.notes {
        let [item] = matches.as_mut_slice() else {
            return Err(
                "expected one exact match. Check --find and use --file for duplicate names".into(),
            );
        };
        let file = item["file"].as_str().unwrap().to_owned();
        let name = query.name.as_deref().ok_or(USAGE)?;
        if query.source {
            // The key comes from fresh discovery. Reparse the current bytes and never
            // use a cached byte range to extract anything from the project.
            let program = project(&file, &sources, &mut Dependencies::new())
                .map_err(|_| "cannot locate the selected declaration")?;
            for unit in &program.files {
                let key = key_for(&unit.path);
                let bytes = read_source(&paths[&key]).map_err(|_| "cannot reopen selected file")?;
                if bytes != sources[&key].bytes {
                    return Err("file changed, repeat the lookup".into());
                }
            }
            let snippet =
                symbols::snippet(&program, name).ok_or("cannot locate the selected declaration")?;
            item["source"] = Value::String(snippet);
        }
        if query.notes {
            item["notes"] = notes::lookup(&query.root, &file, name)?;
        }
    }
    let mut report = json!({"schema":SCHEMA,"ok":true,"files":files.len(),"refreshed":refreshed});
    if !imports.is_empty() {
        report["imports"] = Value::Array(imports);
    }
    report["skipped"] = Value::Array(skipped);
    report["matches"] = Value::Array(matches);
    Ok(report)
}

fn display(report: &Value) {
    if let Some(check) = report["checked"].as_bool() {
        let status = if check { "is current" } else { "saved" };
        println!("{} {status} ({} files)", export::NAME, report["files"]);
        return;
    }
    println!(
        "{} files, {} refreshed",
        report["files"], report["refreshed"]
    );
    for skipped in report["skipped"].as_array().unwrap() {
        println!("Skipped {} at line {}", skipped["file"], skipped["line"]);
    }
    if let Some(imports) = report["imports"].as_array() {
        for import in imports {
            println!(
                "{}:{}  import {} from {}",
                import["file"], import["line"], import["names"], import["from"]
            );
        }
    }
    for item in report["matches"].as_array().unwrap() {
        let label = item["signature"]
            .as_str()
            .unwrap_or_else(|| item["name"].as_str().unwrap());
        let prefix = if item["exported"] == true {
            "export "
        } else {
            ""
        };
        println!(
            "{}:{}  {prefix}{label}",
            item["file"].as_str().unwrap(),
            item["line"]
        );
        for key in ["fields", "related", "notes"] {
            if let Some(value) = item.get(key) {
                println!("  {key} {value}");
            }
        }
        if let Some(source) = item["source"].as_str() {
            // Keep line breaks, but don't send terminal escapes from a literal or comment.
            let mut safe = String::with_capacity(source.len());
            for c in source.chars() {
                if c.is_control() && !matches!(c, '\n' | '\t') {
                    safe.extend(c.escape_default());
                } else {
                    safe.push(c);
                }
            }
            println!("{safe}");
        }
    }
    if report["matches"].as_array().unwrap().is_empty() {
        println!("No matches.");
    }
}

pub(crate) fn execute(args: Vec<String>) -> Result<ExitCode, String> {
    let json = args.iter().any(|s| s == "--json");
    match arguments(args).and_then(search) {
        Ok(report) => {
            if json {
                println!("{report}");
            } else {
                display(&report);
            }
            Ok(ExitCode::SUCCESS)
        }
        Err(error) if json => {
            println!(
                "{}",
                json!({"ok":false, "schema":SCHEMA, "code":"map", "message":error})
            );
            Ok(ExitCode::FAILURE)
        }
        Err(error) => Err(error),
    }
}
