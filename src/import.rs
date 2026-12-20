//! Shared import driver. A language adapter sees a complete syntax tree, never a process.
use crate::backend::{self, quoted, Failure, Scratch};
use crate::{frontend, import_php, Options};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::io::Read;
use std::ops::ControlFlow;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use tree_sitter::{Language, Node, ParseOptions, Parser};

const LIMIT: usize = 256 * 1024;
const USAGE: &str = "usage: blasto import php <file.php> [--list | --function name] [--json]";

// Keep grammar choice and language-specific rules together. Never load a library
// or command named by the input file, an environment variable or an argument.
struct Adapter {
    name: &'static str,
    extension: &'static str,
    grammar: fn() -> Language,
    lower: fn(&str, Node<'_>) -> Result<Vec<Function>, String>,
}

const ADAPTERS: &[Adapter] = &[Adapter {
    name: "php",
    extension: "php",
    grammar: || tree_sitter_php::LANGUAGE_PHP_ONLY.into(),
    lower: import_php::lower,
}];

pub(crate) struct Function {
    pub name: String,
    pub line: usize,
    pub converted: Result<Definition, String>,
}

pub(crate) struct Definition {
    pub source: String,
    pub calls: Vec<String>,
}

struct Module {
    functions: Vec<Function>,
    index: HashMap<String, usize>,
}

fn parse(adapter: &Adapter, source: &str) -> Result<Module, String> {
    if source.len() > LIMIT {
        return Err("import accepts at most 256 KiB per file".into());
    }
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut parser = Parser::new();
    parser
        .set_language(&(adapter.grammar)())
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut deadline = |_: &tree_sitter::ParseState| {
        if start.elapsed() >= Duration::from_secs(3) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let tree = parser
        .parse_with_options(
            &mut |offset, _| source.as_bytes().get(offset..).unwrap_or_default(),
            None,
            Some(ParseOptions::new().progress_callback(&mut deadline)),
        )
        .ok_or_else(|| "import parser stopped before reaching the end of the file".to_owned())?;
    // Tree-sitter recovers from invalid syntax. Never emit a partial conversion
    // from a recovered tree. Walk iteratively before entering any recursive rule.
    let root = tree.root_node();
    let mut cursor = root.walk();
    let mut previous = 0;
    loop {
        let node = cursor.node();
        let problem = if node.is_missing() || node.is_error() {
            Some("invalid or incomplete syntax")
        } else if cursor.depth() > 96 {
            Some("source nesting exceeds the import limit")
        } else {
            None
        };
        if let Some(message) = problem {
            return Err(format!(
                "{} line {}: {message}",
                adapter.name.to_ascii_uppercase(),
                node.start_position().row + 1
            ));
        }
        if cursor.goto_first_child() {
            continue;
        }
        // The grammar may treat invisible Unicode characters as whitespace
        // even when the source language considers them part of an identifier.
        if source[previous..node.start_byte()]
            .bytes()
            .any(|b| !matches!(b, b' ' | b'\t' | b'\n'))
        {
            return Err(format!(
                "{} line {}: unexpected characters between tokens",
                adapter.name.to_ascii_uppercase(),
                node.start_position().row + 1
            ));
        }
        previous = node.end_byte();
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                if source[previous..]
                    .bytes()
                    .any(|b| !matches!(b, b' ' | b'\t' | b'\n'))
                {
                    return Err("unexpected trailing characters".into());
                }
                let functions = (adapter.lower)(&source, root)?;
                let index = functions
                    .iter()
                    .enumerate()
                    .map(|(i, f)| (f.name.clone(), i))
                    .collect();
                return Ok(Module { functions, index });
            }
        }
    }
}

impl Module {
    fn select(
        &self,
        name: &str,
        visiting: &mut HashSet<usize>,
        keep: &mut HashSet<usize>,
    ) -> Result<(), String> {
        let &i = self
            .index
            .get(name)
            .ok_or_else(|| format!("unknown function `{name}`"))?;
        if keep.contains(&i) {
            return Ok(());
        }
        let f = &self.functions[i];
        if !visiting.insert(i) {
            return Err(format!(
                "line {}: recursive call to `{name}` is unsupported",
                f.line
            ));
        }
        let definition = f.converted.as_ref().map_err(Clone::clone)?;
        for callee in &definition.calls {
            self.select(callee, visiting, keep)?;
        }
        visiting.remove(&i);
        keep.insert(i);
        Ok(())
    }

    fn source(&self, selected: Option<&str>) -> Result<String, String> {
        let mut keep = HashSet::new();
        let mut visiting = HashSet::new();
        if let Some(name) = selected {
            self.select(name, &mut visiting, &mut keep)?;
        } else {
            for f in &self.functions {
                self.select(&f.name, &mut visiting, &mut keep)?;
            }
        }
        let mut output = String::new();
        for (i, f) in self.functions.iter().enumerate() {
            if keep.contains(&i) {
                let def = f.converted.as_ref().map_err(Clone::clone)?;
                output.push_str(&def.source);
                output.push_str("\n\n");
            }
        }
        output.push_str("function main(): void {}\n");
        Ok(output)
    }

    // A cheap inventory. Only actual imports invoke the Blasto compiler.
    fn inventory(&self, language: &str, json: bool) -> String {
        let mut lines = Vec::new();
        for f in &self.functions {
            let result = self.select(&f.name, &mut HashSet::new(), &mut HashSet::new());
            let status = if result.is_ok() {
                "candidate"
            } else {
                "blocked"
            };
            let mut line = String::new();
            if json {
                let reason = result
                    .err()
                    .map_or_else(|| "null".into(), |text| quoted(&text));
                write!(
                    line,
                    r#"{{"name":{},"line":{},"status":"{status}","reason":{reason}}}"#,
                    quoted(&f.name),
                    f.line
                )
                .unwrap();
            } else {
                write!(line, "{}  {}  {status}", f.line, f.name).unwrap();
                if let Err(reason) = result {
                    write!(line, "  {reason}").unwrap();
                }
            }
            lines.push(line);
        }
        if json {
            format!(
                r#"{{"ok":true,"schema":"blasto.import.list.v1","language":{},"functions":[{}]}}"#,
                quoted(language),
                lines.join(",")
            )
        } else {
            lines.join("\n")
        }
    }
}

fn run(args: &[String], path: &Path, json: bool) -> Result<String, Failure> {
    let usage = || Failure::new("usage", USAGE);
    let adapter = ADAPTERS
        .iter()
        .find(|a| {
            args.first().is_some_and(|s| s == a.name)
                && path.extension().is_some_and(|ext| ext == a.extension)
        })
        .ok_or_else(usage)?;
    let (list, selection) = match args {
        [_, _] => (false, None),
        [_, _, flag] if flag == "--list" => (true, None),
        [_, _, flag, name]
            if flag == "--function" && !name.is_empty() && !name.starts_with('-') =>
        {
            (false, Some(name.as_str()))
        }
        _ => return Err(usage()),
    };
    let mut input = String::new();
    if !std::fs::metadata(path)?.is_file() {
        return Err(Failure::new("import", "expected a regular file"));
    }
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Failure::new("import", "expected a regular file"));
    }
    file.take((LIMIT + 1) as u64).read_to_string(&mut input)?;
    let failed = |message| Failure::new("import", message);
    let module = parse(adapter, &input).map_err(failed)?;
    if list {
        return Ok(module.inventory(adapter.name, json));
    }
    let source = module.source(selection).map_err(failed)?;
    let code = frontend::translate(&source)?;
    let scratch = Scratch::new(&std::env::temp_dir())?;
    backend::compile(&scratch, &code, &Options::default(), true)?;
    if json {
        Ok(format!(
            r#"{{"ok":true,"schema":"blasto.import.v1","language":{},"source":{}}}"#,
            quoted(adapter.name),
            quoted(&source)
        ))
    } else {
        Ok(source)
    }
}

pub fn execute(mut args: Vec<String>) -> Result<ExitCode, String> {
    let json = args.last().is_some_and(|arg| arg == "--json");
    if json {
        args.pop();
    }
    let path = Path::new(args.get(1).map(String::as_str).unwrap_or_default());
    match run(&args, path, json) {
        Ok(text) => {
            println!("{}", text.trim_end());
            Ok(ExitCode::SUCCESS)
        }
        Err(err) if json => {
            println!("{}", err.json(path));
            Ok(ExitCode::FAILURE)
        }
        Err(err) => Err(err.display(path)),
    }
}

#[cfg(test)]
pub(crate) fn convert_php(source: &str) -> Result<String, String> {
    parse(&ADAPTERS[0], source)?.source(None)
}
