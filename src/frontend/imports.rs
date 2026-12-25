//! A module is one independently parsed file. The shared byte and line space is
//! for source mapping only. No token, comment or declaration spans two files.
use super::{generate_with_text, Hint, Mode, Parsed, Parser, Translation};
use crate::backend::Failure;
use crate::interop::{self, Crate};
use crate::modules::{Project, Unit};
use crate::stdlib;
use std::collections::{HashMap, HashSet};
use std::path::Path;

const NO_PACKAGES: &str = "Name a local export, as in `import { total } from \"./prices.blasto\";`, a package, as in `import { total } from \"pkg:owner/repo@v1\";`, or a Rust crate, as in `import { slugify } from \"rust:slug@0.1\";`";

#[derive(Debug)]
pub(crate) struct Import {
    pub path: String,
    pub names: Vec<String>,
    /// Local name to catalog name for renamed standard library functions.
    pub aliases: HashMap<String, String>,
    /// The checked crate or library in a `rust:` path.
    pub rust: Option<Crate>,
    /// `* as name` gives the whole crate one name.
    pub namespace: bool,
    name_offsets: Vec<usize>,
    pub line: usize,
    pub column: usize,
    pub end: usize,
}

pub(crate) fn imports(source: &str) -> Parsed<Vec<Import>> {
    if !source.contains("import") {
        return Ok(Vec::new());
    }
    let mut parser = Parser::new(source, Mode::Program);
    let mut seen = HashSet::new();
    let mut imports = Vec::new();
    while parser.at_word("import") {
        let (line, column) = parser.location(parser.offset());
        parser.expect("import")?;
        let bindings = parser.rest;
        let namespace = parser.take("*");
        if !parser.take(if namespace { "as" } else { "{" }) {
            parser.rest = bindings;
            return parser.error(NO_PACKAGES);
        }
        let mut names = Vec::new();
        let mut aliases = HashMap::new();
        let mut name_offsets = Vec::new();
        loop {
            name_offsets.push(parser.offset());
            let mut start = parser.rest;
            let mut name = parser.name()?;
            if !namespace && parser.at_word("as") {
                parser.expect("as")?;
                start = parser.rest;
                let alias = parser.name()?;
                if crate::builtins::is_namespace(alias)
                    || crate::builtins::static_function(alias).is_some()
                {
                    parser.rest = start;
                    return parser.error(format!("reserved name `{alias}`"));
                }
                aliases.insert(alias.to_owned(), name.to_owned());
                name = alias;
            }
            if !seen.insert(name) {
                parser.rest = start;
                return parser
                    .error_with_hint(format!("duplicate import `{name}`"), Hint::ImportConflict);
            }
            names.push(name.to_owned());
            if namespace || !parser.take(",") || parser.rest.starts_with('}') {
                break;
            }
        }
        if !namespace {
            parser.expect("}")?;
        }
        parser.expect("from")?;
        let path_start = parser.rest;
        let Some((path, rest)) = parser
            .rest
            .strip_prefix('"')
            .and_then(|s| s.split_once('"'))
        else {
            return parser.error("use a double-quoted relative path such as \"./prices.blasto\"");
        };
        if namespace && !path.starts_with(interop::PREFIX) {
            parser.rest = bindings;
            return parser.error(
                "only a rust: path accepts import * as name. Import named exports from a local file or a pkg: package",
            );
        }
        if path.starts_with(stdlib::PREFIX) {
            let Some(module) = stdlib::module(path) else {
                parser.rest = path_start;
                return parser.error(stdlib::unknown_module(path));
            };
            for (name, &offset) in names.iter().zip(&name_offsets) {
                let name = aliases.get(name).unwrap_or(name);
                if module.function(name).is_none() {
                    parser.rest = &source[offset..];
                    return parser.error(stdlib::unknown_function(module, name));
                }
            }
        } else if !aliases.is_empty() {
            parser.rest = bindings;
            return parser.error("only blasto: imports support renaming individual functions");
        }
        if path.starts_with(crate::packages::PREFIX) {
            if let Err(problem) = crate::packages::Spec::parse(path) {
                parser.rest = path_start;
                return parser.error_with_hint(problem, Hint::Package);
            }
        }
        let rust = if path.starts_with(interop::PREFIX) {
            let item = Crate::parse(path).or_else(|problem| {
                parser.rest = path_start;
                parser.error(problem)
            })?;
            for (name, &offset) in names.iter().zip(&name_offsets) {
                if interop::reserved(name) || crate::builtins::is_namespace(name) {
                    parser.rest = &source[offset..];
                    return parser.error(format!(
                        "`{name}` already has a meaning here. Import the whole crate under another name, as in `import * as tools from \"{}\";`",
                        item.label()
                    ));
                }
            }
            Some(item)
        } else if namespace {
            parser.rest = bindings;
            return parser.error(
                "only a rust: path accepts import * as name. Import named exports from a local file or a pkg: package",
            );
        } else {
            None
        };
        parser.rest = rest;
        parser.skip();
        parser.expect(";")?;
        imports.push(Import {
            path: path.into(),
            names,
            aliases,
            rust,
            namespace,
            name_offsets,
            line,
            column,
            end: parser.token_end,
        });
    }
    Ok(imports)
}

#[derive(Clone, Copy, Default)]
pub(super) struct Layout<'a> {
    pub files: &'a [Unit],
    pub map: bool,
}

pub(crate) fn translate_map(project: &Project) -> Parsed<Translation> {
    generate_with_text(
        &project.source,
        Mode::Documentation,
        None,
        false,
        None,
        None,
        Layout {
            files: &project.files,
            map: true,
        },
    )
}

pub(crate) fn translate_project(
    project: &Project,
    mode: Mode,
    doc_tests: bool,
) -> Result<Translation, Failure> {
    let layout = Layout {
        files: &project.files,
        map: false,
    };
    generate_with_text(&project.source, mode, None, doc_tests, None, None, layout).map_err(
        |mut error| {
            let unit = project
                .files
                .iter()
                .rev()
                .find(|unit| unit.line <= error.line)
                .expect("entry file");
            error.line -= unit.line - 1;
            Failure::from(error).at_file(&unit.path)
        },
    )
}

impl Translation {
    pub(crate) fn source_location(&self, line: usize) -> (Option<&Path>, usize) {
        match self.files.iter().rev().find(|(start, _)| *start <= line) {
            Some((start, path)) => (Some(path), line - start + 1),
            None => (None, line),
        }
    }

    pub(crate) fn in_entry(&self, line: usize) -> bool {
        self.files.get(1).is_none_or(|(start, _)| line < *start)
    }
}

impl<'a> Parser<'a> {
    pub(super) fn enter_file(&mut self, source: &'a str, unit: &'a Unit) {
        self.source = &source[..unit.end];
        let start = unit.start + unit.import_end;
        self.rest = &self.source[start..];
        self.unit = Some(unit);
        // Resolve once per file. Hidden shapes must not affect inference
        // or appear in suggestions for an unrelated object literal.
        let last_line = self.newlines.partition_point(|&n| n < unit.end) + 1;
        self.visible_records.clear();
        self.visible_records
            .extend(self.record_types.iter().filter(|r| {
                (unit.line..=last_line).contains(&r.line)
                    || (r.exported && unit.imports.iter().any(|i| i.names.contains(&r.name)))
            }));
        self.skip();
    }

    pub(super) fn in_library(&self) -> bool {
        self.unit.is_some_and(|unit| unit.start != 0)
    }

    pub(super) fn use_type(&mut self, name: &str, offset: usize) {
        if let Some(types) = &mut self.export_types {
            types.push((name.to_owned(), offset));
        }
        if self.unit.is_some() {
            self.type_refs.push((name.to_owned(), offset));
        }
    }

    pub(super) fn check_imports(&mut self, files: &[Unit], code: &Translation) -> Parsed<()> {
        if files.len() < 2 {
            return Ok(());
        }
        // Helper and interface names are unique across the graph. An export
        // from a transitive dependency never becomes an implicit import.
        let mut owners = HashMap::new();
        for (name, line) in code
            .functions
            .iter()
            .map(|f| (&f.name, f.line))
            .chain(code.records.iter().map(|r| (&r.name, r.line)))
            .chain(code.enums.iter().map(|e| (&e.name, e.line)))
        {
            let owner = files.partition_point(|unit| unit.line <= line) - 1;
            owners.insert(name.as_str(), owner);
        }
        let mut scopes = Vec::new();
        for unit in files {
            let mut scope = HashSet::new();
            for (import, target) in unit.imports.iter().zip(&unit.targets) {
                for (name, &offset) in import.names.iter().zip(&import.name_offsets) {
                    if owners.get(name.as_str()) != Some(target) || !code.is_export(name) {
                        self.rest = &self.source[unit.start + offset..];
                        return self.error_with_hint(
                            format!("`{}` does not export `{name}`", import.path),
                            Hint::MissingImport,
                        );
                    }
                    scope.insert(name.as_str());
                }
            }
            scopes.push(scope);
        }
        for (name, offset) in self
            .helper_refs
            .iter()
            .chain(&self.void_calls)
            .chain(&self.type_refs)
        {
            let current = files.partition_point(|unit| unit.start <= *offset) - 1;
            if owners
                .get(name.as_str())
                .is_some_and(|&owner| owner != current)
                && !scopes[current].contains(name.as_str())
            {
                self.rest = &self.source[*offset..];
                let message = if code.is_export(name) {
                    format!("import `{name}` directly from the file that exports it")
                } else {
                    format!("`{name}` is private to another file")
                };
                return self.error_with_hint(message, Hint::MissingImport);
            }
        }
        Ok(())
    }
}
