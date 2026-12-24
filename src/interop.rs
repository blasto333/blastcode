//! Rust crates and prebuilt Rust libraries, imported with a `rust:` path.
//!
//! Every part of a path is checked before it can reach a Cargo.toml file, the
//! generated Rust or a command. Error messages never repeat a rejected path.
use crate::backend::{self, Emit, Failure, Scratch};
use crate::frontend::Translation;
use crate::Options;
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub(crate) const PREFIX: &str = "rust:";
const DYLIB: &str = "dylib:";

/// Converts values for direct calls to an imported function.
pub(crate) const RUNTIME: &str = include_str!("interop.rs.template");

const CRATE_HELP: &str =
    "name one Rust crate, as in \"rust:slug@0.1\". Use letters, digits, - and _ in the name";
const DYLIB_HELP: &str =
    "name one Rust library, as in \"rust:dylib:prices\". Use letters, digits and _ in the name";
const VERSION_HELP: &str =
    "write a crate version such as 1, 0.1 or 1.2.3 after the @. It can start with =, ^ or ~";
const FEATURE_HELP: &str =
    "list crate features after the version, as in \"rust:serde_json@1?features=preserve_order\"";
const BUILT_IN_HELP: &str =
    "Rust's own library needs no import. Write its full path in a Rust block, as in `std::cmp::max`";

const KEYWORDS: &[&str] = &[
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Names that generated Rust relies on. An import must not hide them.
const GENERATED: &[&str] = &[
    "AsRef",
    "Box",
    "Clone",
    "Copy",
    "Default",
    "Drop",
    "Err",
    "Fn",
    "FnMut",
    "FnOnce",
    "From",
    "Into",
    "IntoIterator",
    "Iterator",
    "None",
    "Ok",
    "Option",
    "PartialEq",
    "Result",
    "Sized",
    "Some",
    "String",
    "ToOwned",
    "ToString",
    "TryFrom",
    "TryInto",
    "Vec",
    "alloc",
    "core",
    "std",
];

const GENERATED_PREFIXES: &[&str] = &["BLASTO_", "Blasto", "Record_", "blasto_", "f_", "v_"];

/// One crate or prebuilt library, taken from a checked import path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Crate {
    pub name: String,
    pub version: Option<String>,
    pub features: Vec<String>,
    /// A shared library that is already built, instead of a Cargo package.
    pub dylib: bool,
}

/// One inline `rust { ... }` block, kept so a target can inspect the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InlineRust {
    /// Combined-source line and column of the first body character.
    pub line: usize,
    pub column: usize,
    pub text: String,
}

/// What a program needs beyond the Rust that Blasto generates.
#[derive(Debug, Default)]
pub(crate) struct Usage {
    pub crates: Vec<Crate>,
    /// Where the first crate is imported, for target diagnostics.
    crate_at: Option<(usize, usize)>,
    /// Where the first `rust { ... }` block starts.
    pub block_at: Option<(usize, usize)>,
    /// Every inline Rust block, in source order.
    pub blocks: Vec<InlineRust>,
    /// The program has Rust items of its own at the top level.
    pub items: bool,
}

/// A prebuilt Rust library that exists on this computer.
#[derive(Debug)]
pub(crate) struct Library {
    name: String,
    path: PathBuf,
}

fn crate_name(name: &str) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_');
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.len() <= 64
        && name.bytes().all(allowed)
        && !KEYWORDS.contains(&name)
}

fn library_name(name: &str) -> bool {
    crate_name(name) && !name.contains('-')
}

fn version_number(text: &str) -> bool {
    let zero = text.len() > 1 && text.starts_with('0');
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    digits && !zero && text.parse::<u64>().is_ok()
}

fn version_spec(spec: &str) -> bool {
    let version = spec.strip_prefix(['=', '^', '~']).unwrap_or(spec);
    let (numbers, pre) = match version.split_once('-') {
        Some((numbers, pre)) => (numbers, Some(pre)),
        None => (version, None),
    };
    let count = numbers.split('.').count();
    let label = |part: &str| {
        let allowed = part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let number = part.bytes().all(|b| b.is_ascii_digit());
        !part.is_empty() && allowed && (!number || version_number(part))
    };
    spec.len() <= 64
        && count <= 3
        && numbers.split('.').all(version_number)
        && pre.is_none_or(|pre| count == 3 && pre.split('.').all(label))
}

fn features(query: &str) -> Option<Vec<String>> {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'+' | b'.');
    let mut names: Vec<String> = Vec::new();
    for name in query.strip_prefix("features=")?.split(',') {
        let first = name.starts_with(|c: char| c == '_' || c.is_ascii_alphanumeric());
        if !first || name.len() > 64 || !name.bytes().all(allowed) {
            return None;
        }
        if !names.iter().any(|other| other == name) {
            names.push(name.to_owned());
        }
    }
    Some(names)
}

/// A name that Rust itself or the generated program already uses.
pub(crate) fn reserved(name: &str) -> bool {
    KEYWORDS.contains(&name)
        || GENERATED.contains(&name)
        || GENERATED_PREFIXES.iter().any(|p| name.starts_with(*p))
}

impl Crate {
    pub fn parse(path: &str) -> Result<Self, &'static str> {
        let spec = path.strip_prefix(PREFIX).ok_or(CRATE_HELP)?;
        if let Some(name) = spec.strip_prefix(DYLIB) {
            if !library_name(name) {
                return Err(DYLIB_HELP);
            }
            return Ok(Self {
                name: name.to_owned(),
                version: None,
                features: Vec::new(),
                dylib: true,
            });
        }
        let (spec, query) = match spec.split_once('?') {
            Some((spec, query)) => (spec, Some(query)),
            None => (spec, None),
        };
        let (name, version) = match spec.split_once('@') {
            Some((name, version)) => (name, Some(version)),
            None => (spec, None),
        };
        if !crate_name(name) {
            return Err(CRATE_HELP);
        }
        if matches!(name, "alloc" | "core" | "std") {
            return Err(BUILT_IN_HELP);
        }
        if version.is_some_and(|version| !version_spec(version)) {
            return Err(VERSION_HELP);
        }
        let features = match query {
            Some(query) => features(query).ok_or(FEATURE_HELP)?,
            None => Vec::new(),
        };
        Ok(Self {
            name: name.to_owned(),
            version: version.map(str::to_owned),
            features,
            dylib: false,
        })
    }

    /// The name used in Rust code, where a dash becomes an underscore.
    pub fn ident(&self) -> String {
        self.name.replace('-', "_")
    }

    /// The import path without a version or features, for messages.
    pub fn label(&self) -> String {
        let kind = if self.dylib { DYLIB } else { "" };
        format!("{PREFIX}{kind}{}", self.name)
    }

    /// One line for the `[dependencies]` part of Cargo.toml.
    pub fn dependency(&self) -> String {
        let name = &self.name;
        let version = self.version.as_deref().unwrap_or("*");
        if self.features.is_empty() {
            return format!("{name} = \"{version}\"");
        }
        let features = self.quoted_features().join(", ");
        format!("{name} = {{ version = \"{version}\", features = [{features}] }}")
    }

    fn quoted_features(&self) -> Vec<String> {
        self.features.iter().map(|f| format!("\"{f}\"")).collect()
    }
}

impl Usage {
    /// Several files can import the same crate. Cargo needs one combined entry.
    pub fn add(&mut self, item: &Crate, at: (usize, usize)) -> Result<(), String> {
        self.crate_at.get_or_insert(at);
        let ident = item.ident();
        let Some(known) = self.crates.iter_mut().find(|c| c.ident() == ident) else {
            self.crates.push(item.clone());
            return Ok(());
        };
        if known.dylib != item.dylib {
            return Err(format!(
                "`{ident}` is both a crate and a prebuilt library here. Choose one"
            ));
        }
        if known.version.is_none() {
            known.version.clone_from(&item.version);
        } else if item.version.is_some() && known.version != item.version {
            let label = known.label();
            return Err(format!("use the same version of `{label}` in every import"));
        }
        for feature in &item.features {
            if !known.features.contains(feature) {
                known.features.push(feature.clone());
            }
        }
        Ok(())
    }

    /// Prebuilt libraries link without Cargo. Crates need it.
    pub fn needs_cargo(&self) -> bool {
        self.crates.iter().any(|item| !item.dylib)
    }

    /// User-written names share the top level with the generated program.
    pub fn shares_top_level(&self) -> bool {
        self.items || !self.crates.is_empty()
    }
}

// A module may already list the crate. Keep its settings, then add the
// requested version and features. Cargo reports versions that cannot agree.
fn merge(line: &str, item: &Crate) -> String {
    let (name, value) = line.split_once('=').unwrap_or((line, ""));
    let (name, value) = (name.trim(), value.trim());
    let mut table = if value.starts_with('"') {
        format!("{{ version = {value} }}")
    } else {
        value.to_owned()
    };
    if let Some(version) = &item.version {
        let both = format!("version = \"{version}, ");
        table = table.replacen("version = \"", &both, 1);
    }
    let wanted = item.quoted_features();
    if let Some((start, listed)) = table.split_once("features = [") {
        let added: String = wanted
            .iter()
            .filter(|feature| !listed.contains(feature.as_str()))
            .map(|feature| format!("{feature}, "))
            .collect();
        return format!("{name} = {start}features = [{added}{listed}");
    }
    if wanted.is_empty() {
        return format!("{name} = {table}");
    }
    let start = table.trim_end_matches('}').trim_end();
    format!("{name} = {start}, features = [{}] }}", wanted.join(", "))
}

/// Add imported crates to a generated Cargo.toml. Each crate appears once.
pub(crate) fn manifest(base: &str, crates: &[Crate]) -> String {
    if crates.iter().all(|item| item.dylib) {
        return base.to_owned();
    }
    let mut lines: Vec<String> = base.lines().map(str::to_owned).collect();
    let header = lines.iter().position(|line| line == "[dependencies]");
    let start = header.expect("dependency section") + 1;
    for item in crates.iter().filter(|item| !item.dylib) {
        let ident = item.ident();
        // Other sections have keys such as `name`, which are also crate names.
        let section = lines[start..].iter().take_while(|l| !l.starts_with('['));
        let listed = section
            .map(|line| line.split('=').next().unwrap_or_default().trim())
            .position(|name| name.replace('-', "_") == ident);
        match listed {
            Some(index) => {
                let line = &mut lines[start + index];
                *line = merge(line, item);
            }
            None => lines.insert(start, item.dependency()),
        }
    }
    lines.join("\n") + "\n"
}

/// Stop before rustc or Cargo when a target cannot use this Rust code.
pub(crate) fn check_target(code: &Translation, opt: &Options) -> Result<(), Failure> {
    let place = match opt.emit {
        Emit::Browser => "browser builds",
        Emit::Cgi => "CGI builds",
        Emit::Asm => "assembly listings",
        Emit::Worker => "Cloudflare Workers",
        _ if opt.target.as_deref().is_some_and(|t| {
            !backend::desktop_target(t)
                || !opt.rust_dylibs.is_empty()
                || code.interop.crates.iter().any(|item| item.dylib)
        }) =>
        {
            "builds with --target"
        }
        Emit::Bin | Emit::Rust | Emit::Server => return Ok(()),
    };
    let native = "Use a native program or a native server";
    let usage = &code.interop;
    let (message, at) = if let Some(item) = usage.crates.first() {
        let message = format!("`{}` does not support {place}. {native}", item.label());
        (message, usage.crate_at)
    } else if !opt.rust_dylibs.is_empty() {
        let message = format!("--link-rust-dylib does not support {place}. {native}");
        (message, None)
    } else if matches!(opt.emit, Emit::Browser) && usage.block_at.is_some() {
        let message = "a Rust block does not support browser builds. \
                       Use a native program, a native server or a Cloudflare Worker";
        (message.to_owned(), usage.block_at)
    } else if matches!(opt.emit, Emit::Worker) {
        if let Some((api, at)) = worker_rust_problem(&usage.blocks) {
            let message = format!("`{api}` in a Rust block does not support {place}. {native}");
            (message, Some(at))
        } else {
            return Ok(());
        }
    } else {
        return Ok(());
    };
    Err(located(code, Failure::new("target", message), at))
}

/// Modules a Cloudflare Worker cannot use from an inline Rust block.
const WORKER_MODULES: &[&str] = &["fs", "net", "process", "thread", "os"];

/// Types that open files, sockets or processes when used as a path.
const WORKER_TYPES: &[(&str, &str)] = &[
    ("File", "std::fs"),
    ("OpenOptions", "std::fs"),
    ("TcpStream", "std::net"),
    ("TcpListener", "std::net"),
    ("UdpSocket", "std::net"),
    ("Command", "std::process"),
];

fn worker_rust_problem(blocks: &[InlineRust]) -> Option<(String, (usize, usize))> {
    for block in blocks {
        if let Some(found) = scan_worker_rust(block) {
            return Some(found);
        }
    }
    None
}

fn scan_worker_rust(block: &InlineRust) -> Option<(String, (usize, usize))> {
    let text = block.text.as_str();
    let mut at = 0;
    while let Some(&byte) = text.as_bytes().get(at) {
        let rest = &text[at..];
        if let Some(len) = skip_rust_noise(rest) {
            at += len.max(1);
            continue;
        }
        if ident_start(byte) {
            if let Some(raw) = raw_string_len(rest) {
                at += raw.max(1);
                continue;
            }
            if let Some(api) = worker_api(rest) {
                return Some((api, locate_in_block(block, at)));
            }
            at += ident_len(rest);
            continue;
        }
        if let Some(path) = rest.strip_prefix("::") {
            if let Some(api) = worker_api(path) {
                return Some((api, locate_in_block(block, at)));
            }
            at += 2;
            continue;
        }
        at += rest.chars().next().map_or(1, char::len_utf8);
    }
    None
}

fn worker_api(rest: &str) -> Option<String> {
    let (first, after_first) = take_ident(rest)?;
    let mut path = first.to_owned();
    let mut cursor = after_first;
    loop {
        let trimmed = cursor.trim_start();
        let Some(next) = trimmed.strip_prefix("::") else {
            break;
        };
        let next = next.trim_start();
        if next.starts_with('{') {
            if path == "std" {
                return group_worker_import(next);
            }
            break;
        }
        let Some((name, after)) = take_ident(next) else {
            break;
        };
        path.push_str("::");
        path.push_str(name);
        cursor = after;
        if path == "std" {
            continue;
        }
        if let Some(module) = path.strip_prefix("std::") {
            let module = module.split("::").next().unwrap_or(module);
            if WORKER_MODULES.contains(&module) {
                return Some(format!("std::{module}"));
            }
        }
    }
    if rest[first.len()..].trim_start().starts_with("::") {
        if let Some((_, api)) = WORKER_TYPES.iter().find(|(name, _)| *name == first) {
            return Some((*api).to_owned());
        }
    }
    None
}

fn group_worker_import(group: &str) -> Option<String> {
    let body = group.strip_prefix('{')?;
    let end = body.find('}')?;
    for part in body[..end].split(',') {
        let name = part
            .trim()
            .split("::")
            .next()
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if WORKER_MODULES.contains(&name) {
            return Some(format!("std::{name}"));
        }
    }
    None
}

fn locate_in_block(block: &InlineRust, offset: usize) -> (usize, usize) {
    let before = &block.text[..offset];
    let extra = before.bytes().filter(|&b| b == b'\n').count();
    if extra == 0 {
        (block.line, block.column + before.chars().count())
    } else {
        let last = before.rsplit('\n').next().unwrap_or("");
        let last = last.strip_suffix('\r').unwrap_or(last);
        (block.line + extra, last.chars().count() + 1)
    }
}

fn ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn ident_len(text: &str) -> usize {
    text.bytes()
        .take_while(|b| ident_continue(*b))
        .count()
        .max(1)
}

fn take_ident(text: &str) -> Option<(&str, &str)> {
    let bytes = text.as_bytes();
    if bytes.is_empty() || !ident_start(bytes[0]) {
        return None;
    }
    let len = bytes.iter().take_while(|b| ident_continue(**b)).count();
    Some((&text[..len], &text[len..]))
}

fn skip_rust_noise(text: &str) -> Option<usize> {
    if text.starts_with("//") {
        return Some(text.find('\n').unwrap_or(text.len()));
    }
    if text.starts_with("/*") {
        return Some(skip_comment(text).unwrap_or(text.len()));
    }
    if text.starts_with('"') {
        return Some(skip_string(text).unwrap_or(text.len()));
    }
    if text.starts_with('\'') {
        return Some(skip_quote(text));
    }
    None
}

fn raw_string_len(text: &str) -> Option<usize> {
    let (prefix, rest) = ["br", "cr", "r"]
        .into_iter()
        .find_map(|prefix| text.strip_prefix(prefix).map(|rest| (prefix, rest)))?;
    if !rest.starts_with(['"', '#']) {
        return None;
    }
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    let body = rest.get(hashes..)?.strip_prefix('"')?;
    let close = format!("\"{}", "#".repeat(hashes));
    let end = body.find(&close)?;
    Some(prefix.len() + hashes + 1 + end + close.len())
}

fn skip_comment(text: &str) -> Option<usize> {
    let mut at = 0;
    let mut depth = 0;
    while let Some(pair) = text.as_bytes().get(at..at + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

fn skip_string(text: &str) -> Option<usize> {
    let mut at = 1;
    while let Some(byte) = text.as_bytes().get(at) {
        match byte {
            b'"' => return Some(at + 1),
            b'\\' => at += 2,
            _ => at += 1,
        }
    }
    None
}

fn skip_quote(text: &str) -> usize {
    let mut chars = text[1..].chars();
    match chars.next() {
        Some('\\') => {
            chars.next();
            let tail = chars.as_str();
            tail.find('\'')
                .map_or(1, |end| text.len() - tail.len() + end + 1)
        }
        Some(c) if c != '\'' && chars.as_str().starts_with('\'') => c.len_utf8() + 2,
        _ => 1,
    }
}

fn located(code: &Translation, error: Failure, at: Option<(usize, usize)>) -> Failure {
    let Some((line, column)) = at else {
        return error;
    };
    let (path, line) = code.source_location(line);
    let error = error.at_line(line).at_column(column);
    match path {
        Some(path) => error.at_file(path),
        None => error,
    }
}

fn library_file(name: &str) -> String {
    format!("{DLL_PREFIX}{name}{DLL_SUFFIX}")
}

// Cargo can add a dash and a hash after the library name.
fn library_in(path: &Path) -> Option<String> {
    let file = path.file_name()?.to_str()?;
    let stem = file.strip_prefix(DLL_PREFIX)?.strip_suffix(DLL_SUFFIX)?;
    let name = stem.split('-').next().filter(|name| library_name(name))?;
    Some(name.to_owned())
}

/// Find each prebuilt library named by a flag or an import.
pub(crate) fn libraries(code: &Translation, opt: &Options) -> Result<Vec<Library>, Failure> {
    let mut found: Vec<Library> = Vec::new();
    for path in &opt.rust_dylibs {
        let Some(name) = library_in(path) else {
            let file = library_file("prices");
            let message = format!("--link-rust-dylib needs a Rust library file such as {file}");
            return Err(Failure::new("import", message));
        };
        let clash = |item: &Crate| !item.dylib && item.ident() == name;
        if found.iter().any(|library| library.name == name) || code.interop.crates.iter().any(clash)
        {
            let message = format!("`{name}` is already linked. Remove one of the two");
            return Err(Failure::new("import", message));
        }
        if !path.is_file() {
            let message = format!("cannot find the Rust library {}", path.display());
            return Err(Failure::new("import", message));
        }
        let path = std::path::absolute(path)?;
        found.push(Library { name, path });
    }
    for item in code.interop.crates.iter().filter(|item| item.dylib) {
        if found.iter().any(|library| library.name == item.name) {
            continue;
        }
        let file = library_file(&item.name);
        let folder = opt.source.parent().unwrap_or(Path::new(""));
        let path = std::path::absolute(folder.join(&file))?;
        if !path.is_file() {
            let message = format!(
                "cannot find {file} beside the entry file. Put it there or add --link-rust-dylib with its path"
            );
            let error = Failure::new("import", message);
            return Err(located(code, error, code.interop.crate_at));
        }
        let name = item.name.clone();
        found.push(Library { name, path });
    }
    if cfg!(feature = "bundled-sdk") && !found.is_empty() {
        return Err(Failure::new(
            "toolchain",
            "the offline SDK cannot link a prebuilt Rust library. Use standard Blasto",
        ));
    }
    Ok(found)
}

// The program also needs Rust's own shared library when it starts.
fn folders(libraries: &[Library]) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if libraries.is_empty() {
        return folders;
    }
    let parents = libraries.iter().filter_map(|l| l.path.parent());
    let parents = parents.map(Path::to_owned);
    for folder in parents.chain(backend::rust_library_folder()) {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

/// Arguments for the rustc call that builds the program itself.
pub(crate) fn link_args(libraries: &[Library]) -> Vec<OsString> {
    let mut args = Vec::new();
    let mut add = |flag: &str, name: &str, path: &Path| {
        let mut value = OsString::from(name);
        value.push(path);
        args.extend([OsString::from(flag), value]);
    };
    for Library { name, path } in libraries {
        add("--extern", &format!("{name}="), path);
        if let Some(folder) = path.parent() {
            add("-L", "dependency=", folder);
        }
    }
    if cfg!(unix) {
        // Remember where the libraries are. Pass each part by itself, so a
        // folder name with a comma or a space stays in one piece.
        for folder in folders(libraries) {
            for part in ["-Xlinker", "-rpath", "-Xlinker"] {
                add("-C", "link-arg=", Path::new(part));
            }
            add("-C", "link-arg=", &folder);
        }
    }
    args
}

/// Help a program started by Blasto find its shared libraries.
pub(crate) fn find_libraries(program: &mut Command, libraries: &[Library]) {
    if libraries.is_empty() {
        return;
    }
    let key = if cfg!(windows) {
        "PATH"
    } else if cfg!(target_os = "macos") {
        "DYLD_LIBRARY_PATH"
    } else {
        "LD_LIBRARY_PATH"
    };
    let mut paths = folders(libraries);
    if let Some(current) = std::env::var_os(key) {
        paths.extend(std::env::split_paths(&current));
    }
    if let Ok(value) = std::env::join_paths(paths) {
        program.env(key, value);
    }
}

/// Cargo prints these while it works. They are not part of an error.
const PROGRESS: &[&str] = &[
    "Adding",
    "Checking",
    "Compiling",
    "Downloaded",
    "Downloading",
    "Finished",
    "Locking",
    "Updating",
];

/// Build or check a command-line program that imports crates.
pub(crate) fn compile(
    scratch: &Scratch,
    code: &Translation,
    opt: &Options,
    check: bool,
) -> Result<PathBuf, Failure> {
    if cfg!(feature = "bundled-sdk") {
        return Err(Failure::new(
            "toolchain",
            "the offline SDK cannot download Rust crates. Use standard Blasto",
        ));
    }
    let link = link_args(&libraries(code, opt)?);
    let dir = scratch.0.join("interop");
    fs::create_dir_all(&dir)?;
    // The same file name as a direct rustc call, so errors map to the source.
    fs::write(dir.join("input.rs"), &code.rust)?;
    let mut text = manifest(crate::stdlib::MANIFEST, &code.interop.crates);
    text.push_str("\n[[bin]]\nname = \"blasto-program\"\npath = \"input.rs\"\n");
    fs::write(dir.join("Cargo.toml"), text)?;

    let mut cargo = backend::cargo_command(&dir);
    cargo.arg(match (link.is_empty(), check) {
        (false, _) => "rustc",
        (true, true) => "check",
        (true, false) => "build",
    });
    cargo.args(["--message-format", "short", "--target-dir", "../target"]);
    if let Some(target) = &opt.target {
        cargo.arg("--target").arg(target);
    }
    if check && !link.is_empty() {
        cargo.args(["--profile", "check"]);
    } else if opt.release && !check {
        cargo.arg("--release");
    }
    if !link.is_empty() {
        cargo.arg("--").args(link);
    }
    let mut child = cargo
        .env("CARGO_TERM_COLOR", "never")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Failure::new("toolchain", format!("cannot start Cargo: {e}")))?;
    let stderr = BufReader::new(child.stderr.take().expect("piped stderr"));
    let mut report = String::new();
    for line in stderr.split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line);
        let line = line.trim_end();
        let word = line.split_whitespace().next().unwrap_or_default();
        if PROGRESS.contains(&word) {
            // The first build can take minutes. Show that it is moving.
            eprintln!("{line}");
        } else {
            report.push_str(line);
            report.push('\n');
        }
    }
    if !child.wait()?.success() {
        return Err(Failure::compiler(&report, code));
    }
    Ok(backend::cargo_binary(
        scratch.0.join("target"),
        "program",
        opt,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::{translate_project, Mode};
    use crate::modules::Project;

    fn item(path: &str) -> Crate {
        Crate::parse(path).unwrap()
    }

    fn translate(source: &str) -> Translation {
        let path = Path::new("main.blasto");
        let project = Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        translate_project(&project, Mode::Program, false).unwrap()
    }

    #[test]
    fn a_path_names_one_crate_with_its_version_and_features() {
        for (path, line) in [
            ("rust:slug", "slug = \"*\""),
            ("rust:slug@0.1", "slug = \"0.1\""),
            ("rust:slug@=0.1.6", "slug = \"=0.1.6\""),
            ("rust:slug@^1.0.0-beta.2", "slug = \"^1.0.0-beta.2\""),
            (
                "rust:serde_json@1?features=preserve_order",
                "serde_json = { version = \"1\", features = [\"preserve_order\"] }",
            ),
            (
                "rust:my-crate?features=a,b-c,a",
                "my-crate = { version = \"*\", features = [\"a\", \"b-c\"] }",
            ),
        ] {
            assert_eq!(item(path).dependency(), line, "{path}");
        }
        assert_eq!(item("rust:my-crate").ident(), "my_crate");
        let library = item("rust:dylib:prices");
        assert!(library.dylib);
        assert_eq!(library.label(), "rust:dylib:prices");
    }

    #[test]
    fn a_path_cannot_carry_toml_a_command_or_a_folder() {
        for path in [
            "rust:",
            "rust:@1",
            "rust:1slug",
            "rust:../slug",
            "rust:slug = \"1\"",
            "rust:slug\n[patch.crates-io]",
            "rust:slug\r",
            "rust:slug ",
            "rust:crate",
            "rust:std",
            "rust:r\u{e9}sum\u{e9}",
            "rust:slug@",
            "rust:slug@*",
            "rust:slug@01",
            "rust:slug@1.2.3.4",
            "rust:slug@1-beta",
            "rust:slug@>=1, <2",
            "rust:slug@1\", path = \"/tmp",
            "rust:slug@1\n",
            "rust:slug@99999999999999999999",
            "rust:slug@1?",
            "rust:slug@1?features=",
            "rust:slug@1?features=a,",
            "rust:slug@1?features=a\"]",
            "rust:slug@1?features=dep:a",
            "rust:slug@1?path=/tmp",
            "rust:dylib:",
            "rust:dylib:../prices",
            "rust:dylib:my-prices",
            "rust:dylib:prices@1",
        ] {
            let problem = Crate::parse(path).unwrap_err();
            assert!(!problem.contains("/tmp"), "{path}");
        }
        assert!(Crate::parse(&format!("rust:{}", "a".repeat(65))).is_err());
    }

    #[test]
    fn imports_of_the_same_crate_share_one_entry() {
        let mut usage = Usage::default();
        usage.add(&item("rust:slug?features=a"), (2, 1)).unwrap();
        usage.add(&item("rust:slug@1?features=b"), (4, 1)).unwrap();
        usage.add(&item("rust:slug"), (5, 1)).unwrap();
        assert_eq!(usage.crate_at, Some((2, 1)));
        assert_eq!(usage.crates, [item("rust:slug@1?features=a,b")]);
        assert!(usage.needs_cargo());
        let error = usage.add(&item("rust:slug@2"), (6, 1)).unwrap_err();
        assert!(error.contains("same version of `rust:slug`"));
        let error = usage.add(&item("rust:dylib:slug"), (7, 1)).unwrap_err();
        assert!(error.contains("both a crate and a prebuilt library"));
    }

    #[test]
    fn a_manifest_lists_each_crate_once_beside_the_blasto_modules() {
        let base = "[package]\nname = \"p\"\n\n[dependencies]\n\
                    serde_json = \"1\"\n\
                    tokio = { version = \"1.48\", features = [\"rt\", \"net\"] }\n\
                    sha2 = { version = \"0.10\", default-features = false }\n\n\
                    [profile.dev]\ndebug = 0\n";
        let crates = [
            item("rust:slug@0.1"),
            item("rust:serde_json@1.0?features=preserve_order"),
            item("rust:tokio@1?features=net,time"),
            item("rust:sha2?features=std"),
            item("rust:dylib:prices"),
        ];
        let expected = "[package]\nname = \"p\"\n\n[dependencies]\n\
                        slug = \"0.1\"\n\
                        serde_json = { version = \"1.0, 1\", features = [\"preserve_order\"] }\n\
                        tokio = { version = \"1, 1.48\", features = [\"time\", \"rt\", \"net\"] }\n\
                        sha2 = { version = \"0.10\", default-features = false, features = [\"std\"] }\n\n\
                        [profile.dev]\ndebug = 0\n";
        assert_eq!(manifest(base, &crates), expected);
        assert_eq!(manifest(&base.replace('\n', "\r\n"), &crates), expected);
        assert_eq!(manifest(base, &crates[4..]), base);
        assert_eq!(manifest(base, &[]), base);

        // `name` is a key in another section and also a possible crate name.
        let text = manifest(base, &[item("rust:name@1")]);
        assert!(text.contains("[dependencies]\nname = \"1\"\n"));
        assert!(text.contains("[package]\nname = \"p\"\n"));

        let server = include_str!("http.toml.template");
        let modules = crate::stdlib::module("blasto:http").unwrap();
        for base in [crate::stdlib::MANIFEST, server] {
            let base = crate::stdlib::manifest(base, &[modules]);
            let text = manifest(&base, &[item("rust:slug@0.1"), item("rust:reqwest@0.12")]);
            assert_eq!(text.matches("\nslug = \"0.1\"\n").count(), 1);
            assert_eq!(text.matches("\nreqwest = ").count(), 1);
        }
    }

    #[test]
    fn desktop_targets_accept_native_dependencies_and_use_the_target_suffix() {
        let code = translate(
            r#"import { args } from "blasto:process";
            import { slugify } from "rust:slug@0.1";
            function main(): void { console.log(slugify(args())); }"#,
        );
        for (target, suffix) in [
            ("x86_64-pc-windows-msvc", ".exe"),
            ("x86_64-pc-windows-gnu", ".exe"),
            ("aarch64-apple-darwin", ""),
            ("x86_64-unknown-linux-gnu", ""),
        ] {
            let opt = Options::parse(
                "build",
                ["--target", target, "--release"]
                    .map(String::from)
                    .into_iter(),
            )
            .unwrap();
            check_target(&code, &opt).unwrap();
            crate::stdlib::check_target(&code, &opt).unwrap();
            assert_eq!(
                backend::cargo_binary("target".into(), "program", &opt),
                Path::new("target")
                    .join(target)
                    .join("release")
                    .join(format!("blasto-program{suffix}"))
            );
        }
    }

    #[test]
    fn unsupported_targets_point_to_the_import_or_block() {
        let crates = translate(
            "\nimport { slugify } from \"rust:slug@0.1\";\n\
             function main(): void { console.log(slugify(\"Hot Tea\")); }",
        );
        let block = translate("function main(): void {\n    rust { println!(\"Tea\"); }\n}");
        let plain = translate("function main(): void { console.log(1); }");
        let options = |args: &[&str]| {
            let args = args.iter().map(|arg| arg.to_string());
            Options::parse("build", args).unwrap()
        };
        for args in [
            &["--emit=cgi"][..],
            &["--emit=asm"],
            &["--emit=worker"],
            &["--target", "wasm32-wasip1"],
            &["--emit=browser", "--function", "page"],
        ] {
            let opt = options(args);
            let error = check_target(&crates, &opt).unwrap_err();
            assert_eq!(error.line(), Some(2), "{args:?}");
            assert!(error.message().contains("`rust:slug` does not support"));
            assert_eq!(check_target(&block, &opt).is_err(), args.len() == 3);
            assert!(check_target(&plain, &opt).is_ok());
        }
        for emit in ["bin", "rust", "server"] {
            let opt = options(&[&format!("--emit={emit}")]);
            assert!(check_target(&crates, &opt).is_ok(), "{emit}");
            assert!(check_target(&block, &opt).is_ok(), "{emit}");
        }
        let opt = options(&["--emit=asm", "--link-rust-dylib", "libprices.so"]);
        assert!(check_target(&plain, &opt).is_err());
    }

    #[test]
    fn worker_builds_reject_host_apis_in_rust_blocks() {
        let options = |args: &[&str]| {
            let args = args.iter().map(|arg| arg.to_string());
            Options::parse("build", args).unwrap()
        };
        let worker = options(&["--emit=worker"]);
        for (source, api, line) in [
            (
                "function main(): void {\n    rust {\n        let _ = std::fs::read(\"menu.txt\");\n    }\n}",
                "std::fs",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        let _ = std::net::TcpStream::connect(\"127.0.0.1:80\");\n    }\n}",
                "std::net",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        let _ = std::process::Command::new(\"ls\");\n    }\n}",
                "std::process",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        std::thread::spawn(|| {});\n    }\n}",
                "std::thread",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        let _ = std::os::unix::fs::symlink(\"a\", \"b\");\n    }\n}",
                "std::os",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        use std::{fs, io};\n        let _ = fs::read(\"menu.txt\");\n    }\n}",
                "std::fs",
                3,
            ),
            (
                "function main(): void {\n    rust {\n        let _ = File::open(\"menu.txt\");\n    }\n}",
                "std::fs",
                3,
            ),
        ] {
            let code = translate(source);
            let error = check_target(&code, &worker).unwrap_err();
            assert_eq!(error.line(), Some(line), "{source}");
            assert!(
                error.message().contains(&format!("`{api}`")),
                "{}",
                error.message()
            );
            assert!(error.message().contains("Cloudflare Workers"));
        }

        let pure = translate(
            "function main(): void {\n    rust {\n        let total: u32 = [2, 3].iter().sum();\n        let label = \"std::fs\".to_uppercase();\n        // std::process::Command::new(\"ls\")\n        let _ = (total, label);\n    }\n}",
        );
        assert!(check_target(&pure, &worker).is_ok());
        let native = options(&["--emit=bin"]);
        let files = translate(
            "function main(): void {\n    rust {\n        let _ = std::fs::read(\"menu.txt\");\n    }\n}",
        );
        assert!(check_target(&files, &native).is_ok());
    }

    #[test]
    fn a_prebuilt_library_must_exist_under_its_own_name() {
        let code = translate(
            "import { total } from \"rust:dylib:prices\";\nfunction main(): void { total(); }",
        );
        assert!(!code.interop.needs_cargo());
        let folder = Scratch::new(&std::env::temp_dir()).unwrap();
        let mut opt = Options {
            source: folder.0.join("main.blasto"),
            ..Options::default()
        };
        let file = library_file("prices");
        let error = libraries(&code, &opt).unwrap_err();
        assert!(error.message().contains(&file), "{}", error.message());
        assert_eq!(error.line(), Some(1));

        fs::write(folder.0.join(&file), "").unwrap();
        let found = libraries(&code, &opt).unwrap();
        assert_eq!(found[0].name, "prices");
        assert!(found[0].path.is_absolute());

        // Cargo's own file names carry a hash. A flag replaces the default.
        let hashed = folder.0.join(library_file("prices-0123abcd"));
        fs::write(&hashed, "").unwrap();
        opt.rust_dylibs.push(hashed.clone());
        let found = libraries(&code, &opt).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, std::path::absolute(&hashed).unwrap());
        opt.rust_dylibs.push(hashed);
        assert!(libraries(&code, &opt).is_err());
        opt.rust_dylibs = vec![folder.0.join("prices.txt")];
        assert!(libraries(&code, &opt).is_err());
    }

    #[test]
    fn link_arguments_keep_a_folder_with_spaces_in_one_piece() {
        assert!(link_args(&[]).is_empty());
        let path = Path::new("my libraries").join(library_file("prices"));
        let library = Library {
            name: "prices".into(),
            path: path.clone(),
        };
        let args = link_args(&[library]);
        let mut wanted = OsString::from("prices=");
        wanted.push(&path);
        assert_eq!(args[..2], [OsString::from("--extern"), wanted]);
        assert_eq!(args[3], OsString::from("dependency=my libraries"));
        let linked = args.contains(&OsString::from("link-arg=my libraries"));
        assert_eq!(linked, cfg!(unix));
    }
}
