//! Invoke rustc directly, without a shell, Cargo project or dependency downloads.
use crate::error_help::Hint;
use crate::frontend::{Diagnostic, Translation};
use crate::Options;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub enum Emit {
    #[default]
    Bin,
    Asm,
    Rust,
    Server,
    Cgi,
    Worker,
    Browser,
}

// A fresh directory for every invocation also isolates failed and concurrent builds.
pub struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub fn new(parent: &Path) -> io::Result<Self> {
        Self::at_time(parent, SystemTime::now())
    }

    fn at_time(parent: &Path, time: SystemTime) -> io::Result<Self> {
        let tick = time
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        // Several builds on one clock tick can share a PID and timestamp.
        // Only own a path after exclusive creation succeeds. Never reuse it.
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        let mut attempt = 0;
        loop {
            let path = parent.join(format!(".blasto-{}-{tick}-{attempt}", std::process::id()));
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && attempt < 63 => attempt += 1,
                Err(e) => return Err(e),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug)]
pub struct Failure {
    file: Option<Box<Path>>,
    code: &'static str,
    line: Option<usize>,
    column: Option<usize>,
    message: String,
    hint: Hint,
}

impl From<Diagnostic> for Failure {
    fn from(d: Diagnostic) -> Self {
        Self {
            file: None,
            code: "parse",
            line: Some(d.line),
            column: Some(d.column),
            message: d.message,
            hint: d.hint,
        }
    }
}

impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        Self::io(&e.to_string())
    }
}

pub(crate) use crate::json::quoted;

impl Failure {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            file: None,
            code,
            line: None,
            column: None,
            message: message.into(),
            hint: Hint::None,
        }
    }
    pub(crate) fn with_hint(mut self, hint: Hint) -> Self {
        self.hint = hint;
        self
    }
    pub(crate) fn at_file(mut self, path: &Path) -> Self {
        self.file = Some(path.into());
        self
    }
    pub(crate) fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }
    pub(crate) fn message(&self) -> &str {
        &self.message
    }
    pub(crate) fn column(&self) -> Option<usize> {
        self.column
    }
    pub(crate) fn line(&self) -> Option<usize> {
        self.line
    }
    pub(crate) fn at_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
    pub(crate) fn at_column(mut self, column: usize) -> Self {
        self.column = Some(column);
        self
    }
    pub fn io(message: &str) -> Self {
        Self::new("io", message)
    }
    /// Map diagnostics from an appended test suite back to its own file.
    pub(crate) fn in_appended_file(&mut self, offset: usize) -> bool {
        if let Some(line) = self.line.as_mut().filter(|line| **line > offset) {
            *line -= offset;
            true
        } else {
            false
        }
    }

    pub fn json(&self, path: &Path) -> String {
        self.json_extra(path, "")
    }

    pub fn json_with_original(&self, path: &Path, original: &Self, source: &Path) -> String {
        self.json_extra(path, &format!(r#","original":{}"#, original.json(source)))
    }

    pub fn json_with_edits(
        &self,
        path: &Path,
        edits: Option<&[crate::frontend::Edit]>,
        saved_copy: Option<&Path>,
    ) -> String {
        let mut extra = edits.map_or_else(String::new, |edits| {
            let data =
                serde_json::to_string(edits).expect("edits contain only strings and offsets");
            format!(r#","edits":{data}"#)
        });
        if let Some(saved) = saved_copy {
            extra.push_str(&format!(
                r#","saved_copy":{}"#,
                quoted(&saved.to_string_lossy())
            ));
        }
        self.json_extra(path, &extra)
    }

    fn json_extra(&self, path: &Path, extra: &str) -> String {
        let path = self.file().unwrap_or(path);
        let num = |value: Option<usize>| value.map_or("null".into(), |v| v.to_string());
        format!(
            r#"{{"ok":false,"code":"{}","file":{},"line":{},"column":{},"message":{}{}{extra}}}"#,
            self.code,
            quoted(&path.to_string_lossy()),
            num(self.line),
            num(self.column),
            quoted(&self.message),
            self.hint.suffix(true)
        )
    }
    pub fn display(&self, path: &Path) -> String {
        let mut location = self.file().unwrap_or(path).display().to_string();
        if let Some(line) = self.line {
            location.push_str(&format!(":{line}"))
        }
        if let Some(col) = self.column {
            location.push_str(&format!(":{col}"))
        }
        format!(
            "{location}: {}: {}{}",
            self.code,
            self.message,
            self.hint.suffix(false)
        )
    }
    pub(crate) fn compiler(stderr: &str, code: &Translation) -> Self {
        // rustc --error-format=short uses input.rs:LINE:COLUMN: error[...].
        // Recover a column only when the offending token is unambiguous in the source.
        for msg in stderr.lines() {
            if let Some(raw) = msg.strip_prefix("input.rs:") {
                let mut pieces = raw.splitn(3, ':');
                let line = pieces.next().and_then(|s| s.parse::<usize>().ok());
                let col = pieces.next().and_then(|s| s.parse::<usize>().ok());
                if let Some(message) = pieces
                    .next()
                    .map(str::trim)
                    .filter(|s| s.starts_with("error"))
                {
                    let generated = line.and_then(|i| i.checked_sub(1));
                    if let Some((line, column)) = generated
                        .zip(col)
                        .and_then(|(i, col)| code.slice_site(i, col))
                    {
                        if let Some(problem) = slice_problem(message) {
                            let (file, line) = code.source_location(line);
                            return Self {
                                file: file.map(Box::from),
                                code: "compile",
                                line: Some(line),
                                column: Some(column),
                                message: problem.into(),
                                hint: Hint::Slice,
                            };
                        }
                    }
                    let restored = compiler_message(message);
                    let line = generated.and_then(|i| code.lines.get(i).copied());
                    let column = (|| {
                        let source = code.source_lines.get(line?.checked_sub(1)?)?;
                        let rust = code.rust.lines().nth(generated?)?;
                        // A line in a Rust block keeps its text and its column.
                        let text = rust.trim_start();
                        let copied = source
                            .get(rust.len() - text.len()..)
                            .is_some_and(|source| source.starts_with(text));
                        if code.interop.block_at.is_some() && copied && !text.is_empty() {
                            return col;
                        }
                        source_column(source, rust, col?)
                    })();
                    let (file, line) = match line {
                        Some(line) => {
                            let (file, line) = code.source_location(line);
                            (file.map(Box::from), Some(line))
                        }
                        None => (None, None),
                    };
                    return Self {
                        file,
                        code: "compile",
                        line,
                        column,
                        hint: Hint::compiler(message, &restored),
                        message: restored,
                    };
                }
            }
        }
        Self {
            file: None,
            code: "toolchain",
            line: None,
            column: None,
            message: stderr.trim().to_owned(),
            hint: Hint::None,
        }
    }
}

// The receiver determines the argument type. Only specialize errors at the
// method or the start of a position, never an unrelated u32 inside a helper.
fn slice_problem(message: &str) -> Option<&'static str> {
    if message.starts_with("error[E0600]: cannot apply unary operator `-` to type `u32`") {
        Some("a `u32` position in `.slice()` cannot be negative")
    } else if message.starts_with("error[E0308]: mismatched types: expected `u32`")
        || message.starts_with("error: literal out of range for `u32`")
    {
        Some("a list position in `.slice()` must be a `u32` from 0 to 4294967295")
    } else if message.starts_with("error[E0308]: mismatched types: expected `i64`")
        || message.starts_with("error: literal out of range for `i64`")
    {
        Some("a text position in `.slice()` must be an `i64`")
    } else if message.starts_with("error[E0308]: arguments to this method are incorrect") {
        Some("check both positions in `.slice(start, end)`")
    } else if (message.starts_with("error[E0599]") || message.starts_with("error[E0689]"))
        && message.contains("`blasto_slice`")
    {
        Some("`.slice()` requires a list or a string")
    } else {
        None
    }
}

/// Decode the length-prefixed namespace used by frontend::rust_helper.
fn qualified_name(part: &str) -> Option<(&str, &str)> {
    let (len, name) = part.strip_prefix("ns_")?.split_once('_')?;
    let (prefix, rest) = name.split_at_checked(len.parse().ok()?)?;
    let helper = rest.strip_prefix('_')?;
    Some((prefix, helper))
}

// A Rust diagnostic column describes generated code. Match only source
// identifiers or simple literals carried through the emitter, skipping
// comments and quoted text. Repeated occurrences leave the column unset.
fn source_column(source: &str, rust: &str, column: usize) -> Option<usize> {
    fn ident(ch: char) -> bool {
        ch == '_' || ch.is_ascii_alphanumeric()
    }
    let start = rust.char_indices().nth(column.checked_sub(1)?)?.0;
    let token = rust[start..].split(|ch| !ident(ch)).next()?;
    // A string literal may be borrowed or lowered to an owned String.
    // Match only the same simple literal. Escapes can change spellings.
    let tail = &rust[start..];
    let literal = tail
        .strip_prefix("String::from(")
        .unwrap_or(tail)
        .strip_prefix('"')
        .and_then(|text| text.split_once('"'))
        .map(|(text, _)| text)
        .filter(|text| !text.contains('\\'));
    let qualified = qualified_name(token);
    let spelling = if literal.is_some() {
        ""
    } else if let Some((prefix, _)) = qualified {
        prefix
    } else if let Some(name) = token
        .strip_prefix("v_")
        .or_else(|| token.strip_prefix("field_"))
        .or_else(|| token.strip_prefix("f_"))
    {
        name
    } else if matches!(token, "true" | "false") || token.bytes().all(|b| b.is_ascii_digit()) {
        token
    } else {
        return None;
    };
    if spelling.is_empty() && literal.is_none() {
        return None;
    }
    let mut found = None;
    let mut chars = source.char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '/' if chars.peek().is_some_and(|(_, c)| *c == '/') => break,
            '"' | '\'' | '`' => {
                // A backtick can contain multiline or nested interpolations.
                // Keep just the line when a complete token cannot be located.
                if ch == '`' {
                    return None;
                }
                loop {
                    let (end, next) = chars.next()?;
                    if next == ch {
                        if literal == Some(&source[offset + 1..end])
                            && found.replace(offset).is_some()
                        {
                            return None;
                        }
                        break;
                    }
                    if next == '\\' {
                        chars.next()?;
                    }
                }
            }
            ch if ident(ch) => {
                while chars.peek().is_some_and(|(_, c)| ident(*c)) {
                    chars.next();
                }
                let end = chars.peek().map_or(source.len(), |(i, _)| *i);
                if &source[offset..end] != spelling {
                    continue;
                }
                if let Some((_, method)) = qualified {
                    // Namespaces have a contiguous dot and a complete identifier.
                    let suffix = source[end..]
                        .strip_prefix('.')
                        .and_then(|s| s.strip_prefix(method));
                    if suffix.is_none_or(|rest| rest.starts_with(ident)) {
                        continue;
                    }
                }
                if found.replace(offset).is_some() {
                    return None;
                }
            }
            _ => {}
        }
    }
    found.map(|i| source[..i].chars().count() + 1)
}

// Keep the compiler's type information without rustc's repeated labels or
// implementation details of operations performed by generated helpers.
fn compiler_message(message: &str) -> String {
    if message.starts_with("error[E0689]") || message.starts_with("error[E0599]") {
        if message.contains("`blasto_length`") {
            return "`.length` requires a string or an array".into();
        }
        for (method, problem) in [
            ("set", "`.set()` requires a Map or an array"),
            ("size", "`.size` requires a Map or a Set"),
            ("get", "`.get()` requires a Map"),
            ("has", "`.has()` requires a Map or a Set"),
            ("delete", "`.delete()` requires a Map or a Set"),
            ("keys", "`.keys()` requires a Map"),
            ("values", "`.values()` requires a Map or a Set"),
            ("add", "`.add()` requires a Set"),
            (
                "view",
                "read a position or loop over an array or bytes, not this value",
            ),
        ] {
            if message.contains(&format!("`blasto_{method}`")) {
                return problem.into();
            }
        }
        if message.contains("`blasto_includes`") {
            return "`.includes()` requires a string or an array".into();
        }
    }
    if message.starts_with("error[E0277]") {
        if message.contains("`std::fmt::Display`") {
            return "cannot print this value directly. Use JSON.stringify(value) for arrays and objects".into();
        }
        if (message.contains("cannot add-assign") && message.contains("to `f64`"))
            || (message.contains("cannot subtract-assign") && message.contains("from `f64`"))
        {
            return "`++` and `--` need an integer. Change a float with `+= 1.0` or `-= 1.0`"
                .into();
        }
        if message.contains("the trait `Blasto") {
            if message.contains("is not implemented for `Param_") {
                return "a type parameter can stand for any type, so you can only copy, compare with `===` or store its value".into();
            }
            // Keep our own sentence and the type, without the Rust trait.
            if let Some((problem, rest)) = message.split_once(": the trait `Blasto") {
                if let Some((_, ty)) = rest.split_once("is not implemented for ") {
                    // An array type here would show Rust's own spelling.
                    if ty.contains(['[', '{']) {
                        return problem.to_owned();
                    }
                    if !problem.contains("the trait bound") {
                        return source_names(&format!("{problem}, not {ty}"));
                    }
                }
            }
        }
        if message.contains("cannot add `") {
            return "use + with two strings or two integers of the same type".into();
        }
    }
    if let Some((name, _)) = message
        .strip_prefix("error[E0596]: cannot borrow `*v_")
        .and_then(|rest| rest.split_once('`'))
    {
        return format!("a helper cannot change its parameter `{name}`. Make a copy with `let copy = {name};` and return it");
    }
    if message.starts_with("error[E0608]") && message.contains("Blasto") {
        return "loop over `.values()` or `.keys()`, or over a Map with `const [key, value] of map`"
            .into();
    }
    let mut text = source_names(message);
    for label in [
        ": cannot assign twice to immutable variable",
        ": cannot assign twice to immutable argument",
        ": cannot assign to immutable argument",
        ": cannot borrow as mutable",
        ": not found in this scope",
    ] {
        if text.ends_with(label) {
            text.truncate(text.len() - label.len());
            break;
        }
    }
    text
}

// Restore source names in rustc's quoted identifiers, including typos
// that never had a matching declaration. Leave unrelated diagnostics intact.
fn source_names(message: &str) -> String {
    let mut result = String::with_capacity(message.len());
    for (i, part) in message.split('`').enumerate() {
        if i != 0 {
            result.push('`');
        }
        if i % 2 == 0 {
            result.push_str(part);
            continue;
        }
        if let Some(name) = source_type(part) {
            result.push_str(&name);
        } else if let Some(name) = part
            .trim_start_matches('&')
            .strip_prefix("Record_")
            .or_else(|| part.strip_prefix("field_"))
            .or_else(|| part.strip_prefix("v_"))
            .or_else(|| part.strip_prefix("f_"))
        {
            result.push_str(name);
        } else if let Some((prefix, helper)) = qualified_name(part) {
            result.push_str(prefix);
            result.push('.');
            result.push_str(helper);
        } else {
            result.push_str(match part {
                "bool" => "boolean",
                "&str" | "str" | "String" | "std::string::String" => "string",
                "()" => "void",
                _ => part,
            });
        }
    }
    result
}

/// Write a generated type the way the program does, as in `Map<string, float>`.
/// Other types and names keep their existing spelling.
fn source_type(part: &str) -> Option<String> {
    let part = part.trim_start_matches('&');
    let generated = [
        "BlastoList<",
        "BlastoMap<",
        "BlastoSet<",
        "Param_",
        "Vec<u8>",
    ]
    .iter()
    .any(|name| part.contains(name));
    if part != "f64" && !generated && !(part.starts_with("Record_") && part.contains('<')) {
        return None;
    }
    let part = part
        .replace("std::string::String", "String")
        .replace("Vec<u8>", "bytes");
    // A list is written as its item type and brackets.
    if let Some((before, rest)) = part.split_once("BlastoList<") {
        let mut depth = 1;
        let end = rest.find(|c| {
            depth += i32::from(c == '<') - i32::from(c == '>');
            depth == 0
        })?;
        let item = source_type(&rest[..end]).unwrap_or_else(|| match &rest[..end] {
            "String" => "string".into(),
            "bool" => "boolean".into(),
            item => item.trim_start_matches("Record_").to_owned(),
        });
        let part = format!("{before}{item}[]{}", &rest[end + 1..]);
        return Some(source_type(&part).unwrap_or(part));
    }
    let mut result = String::with_capacity(part.len());
    let mut rest = part.as_str();
    while let Some(first) = rest.chars().next() {
        let after = rest.trim_start_matches(|c: char| c == '_' || c.is_ascii_alphanumeric());
        let word = &rest[..rest.len() - after.len()];
        if word.is_empty() {
            result.push(first);
            rest = &rest[first.len_utf8()..];
            continue;
        }
        result.push_str(match word {
            "BlastoMap" => "Map",
            "BlastoSet" => "Set",
            "String" => "string",
            "bool" => "boolean",
            "f64" => "float",
            _ => word
                .strip_prefix("Record_")
                .or_else(|| word.strip_prefix("Param_"))
                .unwrap_or(word),
        });
        rest = after;
    }
    Some(result)
}

fn rustc_error(e: io::Error) -> Failure {
    Failure {
        file: None,
        code: "toolchain",
        line: None,
        column: None,
        hint: Hint::None,
        message: format!(
            "cannot start rustc: {e}. Install Rust 1.88+ from https://rustup.rs and check PATH."
        ),
    }
}

const SDK_TARGET: &str = "x86_64-unknown-linux-musl";

pub(crate) fn sdk_root() -> io::Result<PathBuf> {
    let path = std::env::current_exe()?;
    path.parent()
        .and_then(Path::parent)
        .map(Path::to_owned)
        .ok_or_else(|| io::Error::other("cannot locate Blasto SDK"))
}

fn rustc_command() -> io::Result<Command> {
    let mut cmd = if cfg!(feature = "bundled-sdk") {
        Command::new(sdk_root()?.join("toolchain/bin/rustc"))
    } else {
        Command::new("rustc")
    };
    remove_credentials(&mut cmd);
    Ok(cmd)
}

/// The folder with Rust's own shared library, used by prebuilt Rust libraries.
pub(crate) fn rust_library_folder() -> Option<PathBuf> {
    let mut rustc = rustc_command().ok()?;
    let output = rustc.args(["--print", "target-libdir"]).output().ok()?;
    let folder = String::from_utf8(output.stdout).ok()?;
    let folder = folder.trim();
    (output.status.success() && !folder.is_empty()).then(|| folder.into())
}

pub(crate) fn remove_credentials(cmd: &mut Command) {
    for key in [
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "GEMINI_API_KEY",
        "BLASTO_REMOTE_KEY",
        "BLASTO_ALERT_TOKEN",
        "GH_TOKEN",
        "GITHUB_TOKEN",
    ] {
        cmd.env_remove(key);
    }
}

pub fn compile(
    scratch: &Scratch,
    code: &Translation,
    opt: &Options,
    check: bool,
) -> Result<PathBuf, Failure> {
    if let Some((line, column)) = code.parallel_at {
        if matches!(
            opt.emit,
            Emit::Server | Emit::Worker | Emit::Browser | Emit::Cgi
        ) || opt.target.is_some()
        {
            let (path, line) = code.source_location(line);
            let error = Failure::new(
                "target",
                "parallelMap requires a native CLI build on this host. Use .map() on this target",
            )
            .at_line(line)
            .at_column(column);
            return Err(match path {
                Some(path) => error.at_file(path),
                None => error,
            });
        }
    }
    crate::stdlib::check_target(code, opt)?;
    crate::interop::check_target(code, opt)?;
    let input = scratch.0.join("input.rs");
    fs::write(&input, &code.rust)?;
    if matches!(opt.emit, Emit::Rust) {
        return Ok(input);
    }
    if code.interop.needs_cargo() {
        return crate::interop::compile(scratch, code, opt, check);
    }
    let libraries = crate::interop::libraries(code, opt)?;
    let mut cmd = rustc_command()?;
    if matches!(opt.emit, Emit::Worker | Emit::Browser) {
        // Do not let a rustup proxy fetch a missing toolchain for a WASI bundle.
        cmd.env("RUSTUP_AUTO_INSTALL", "0");
    }
    let (emit, file) = match (&opt.emit, check) {
        (_, true) => ("metadata", "output.rmeta"),
        (Emit::Asm, _) => ("asm", "output.s"),
        _ if opt.target.as_deref().is_some_and(|t| t.starts_with("wasm")) => {
            ("link", "output.wasm")
        }
        _ if opt
            .target
            .as_deref()
            .unwrap_or(std::env::consts::OS)
            .contains("windows") =>
        {
            ("link", "output.exe")
        }
        _ => ("link", "output"),
    };
    cmd.current_dir(&scratch.0).args([
        "input.rs",
        "--crate-name",
        "blasto_main",
        "--edition=2021",
        "--error-format=short",
        "--color=never",
        "-C",
        "overflow-checks=yes",
        "--emit",
        emit,
        "-o",
        file,
    ]);
    if opt.release {
        cmd.args(["-O", "-C", "strip=debuginfo"]);
    }
    if cfg!(feature = "bundled-sdk") {
        let target = opt.target.as_deref().unwrap_or(SDK_TARGET);
        if !matches!(target, SDK_TARGET | "wasm32-wasip1") {
            return Err(Failure::new(
                "toolchain",
                "this SDK supports Linux x64 musl and wasm32-wasip1",
            ));
        }
        // The bundled rustc locates its own rust-lld. Never look for a host C compiler.
        cmd.args(["--target", target, "-C", "linker=rust-lld"]);
        if matches!(opt.emit, Emit::Server) && !check {
            cmd.arg("-L").arg(sdk_root()?.join("lib/http"));
            for name in ["http_body_util", "hyper", "hyper_util", "tokio"] {
                cmd.args(["--extern", name]);
            }
        }
    } else if let Some(target) = &opt.target {
        cmd.arg("--target").arg(target);
    }
    cmd.args(crate::interop::link_args(&libraries));
    let result = cmd.output().map_err(rustc_error)?;
    if !result.status.success() {
        return Err(Failure::compiler(
            &String::from_utf8_lossy(&result.stderr),
            code,
        ));
    }
    Ok(scratch.0.join(file))
}

pub(crate) fn cargo_command(dir: &Path) -> Command {
    let mut cargo = Command::new("cargo");
    remove_credentials(&mut cargo);
    cargo
        .current_dir(dir)
        // Skip a crate release that needs a newer Rust than the project names.
        .env("CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS", "fallback");
    cargo
}

/// Targets with a desktop filesystem, processes and native Cargo dependencies.
pub(crate) fn desktop_target(target: &str) -> bool {
    !target.starts_with("wasm")
        && matches!(
            target.split('-').nth(2),
            Some("windows" | "linux" | "darwin")
        )
}

pub(crate) fn cargo_binary(mut dir: PathBuf, name: &str, opt: &Options) -> PathBuf {
    if let Some(target) = &opt.target {
        dir.push(target);
    }
    dir.push(if opt.release { "release" } else { "debug" });
    let windows = opt
        .target
        .as_deref()
        .map_or(cfg!(windows), |t| t.contains("windows"));
    dir.join(format!(
        "blasto-{name}{}",
        if windows { ".exe" } else { "" }
    ))
}

/// Build a generated project whose files are already in place. Return the binary.
/// `link` holds extra rustc arguments for the program itself.
pub(crate) fn cargo_build(
    dir: &Path,
    name: &str,
    locked: bool,
    opt: &Options,
    link: &[OsString],
) -> Result<PathBuf, Failure> {
    // A private target directory prevents concurrent builds from sharing a binary.
    let mut cargo = cargo_command(dir);
    cargo.arg(if link.is_empty() { "build" } else { "rustc" });
    cargo.args(["--target-dir", "target"]);
    if locked {
        cargo.arg("--locked");
    }
    if let Some(target) = &opt.target {
        cargo.arg("--target").arg(target);
    }
    if opt.release {
        cargo.arg("--release");
    }
    if !link.is_empty() {
        cargo.arg("--").args(link);
    }
    let status = cargo
        .status()
        .map_err(|e| Failure::new("toolchain", format!("cannot start Cargo: {e}")))?;
    if !status.success() {
        let message = format!("Cargo could not build the native {name}");
        return Err(Failure::new("compile", message));
    }
    Ok(cargo_binary(dir.join("target"), name, opt))
}

// Probe the actual WASI target and linker with a built-in program. A listed
// target alone does not tell us whether its libraries and linker are present.
pub fn worker_tools(scratch: &Scratch, opt: &Options) -> Result<(), Failure> {
    let result = rustc_command()?
        .current_dir(&scratch.0)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .arg("--version")
        .output()
        .map_err(rustc_error)?;
    let version = String::from_utf8_lossy(&result.stdout);
    let release = version.strip_prefix("rustc ").and_then(|s| {
        let mut parts = s.split('.');
        Some((
            parts.next()?.parse::<u32>().ok()?,
            parts.next()?.parse::<u32>().ok()?,
        ))
    });
    if !result.status.success() || release.is_none_or(|v| v < (1, 88)) {
        return Err(Failure::new(
            "toolchain",
            "Workers require Rust 1.88+. Check rustc --version and your active Rust toolchain.",
        ));
    }
    let hello = crate::frontend::translate(crate::HELLO)?;
    compile(scratch, &hello, opt, false).map_err(|error| {
        let fix = if cfg!(feature = "bundled-sdk") {
            "Reinstall the complete offline SDK."
        } else {
            "Run rustup target add wasm32-wasip1 for the active toolchain and check rust-lld."
        };
        Failure::new(
            "toolchain",
            format!(
                "Cannot link a wasm32-wasip1 example. {fix} {}",
                error.message
            ),
        )
    })?;
    Ok(())
}

pub fn doctor() -> Result<(), String> {
    if cfg!(feature = "bundled-sdk") {
        println!("Offline SDK: {SDK_TARGET} + wasm32-wasip1");
    }
    let rustc = rustc_command()
        .map_err(|e| e.to_string())?
        .arg("--version")
        .output()
        .map_err(|e| rustc_error(e).message)?;
    if !rustc.status.success() {
        return Err(String::from_utf8_lossy(&rustc.stderr).into_owned());
    }
    println!("{}", String::from_utf8_lossy(&rustc.stdout).trim());
    let scratch = Scratch::new(&std::env::temp_dir()).map_err(|e| e.to_string())?;
    let code = crate::frontend::translate(crate::HELLO).map_err(|d| d.message)?;
    compile(&scratch, &code, &Options::default(), false).map_err(|e| {
        format!(
            "native link failed: {}. Check your platform's linker and SDK.",
            e.message
        )
    })?;
    println!("Native compile and link: OK");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn simultaneous_builds_on_one_clock_tick_use_separate_directories() {
        use super::Scratch;
        use std::{fs, thread};

        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        let time = std::time::SystemTime::now();
        let first = Scratch::at_time(&root.0, time).unwrap();
        let marker = first.0.join("keep");
        fs::write(&marker, "first build").unwrap();
        let builds: Vec<_> = thread::scope(|scope| {
            let jobs: Vec<_> = (0..8)
                .map(|_| scope.spawn(|| Scratch::at_time(&root.0, time).unwrap()))
                .collect();
            jobs.into_iter().map(|job| job.join().unwrap()).collect()
        });
        assert_eq!(fs::read_dir(&root.0).unwrap().count(), builds.len() + 1);
        drop(builds);
        assert_eq!(fs::read_to_string(&marker).unwrap(), "first build");
        assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
        assert!(Scratch::at_time(&marker, time).is_err());
    }

    #[test]
    fn reports_qualified_names_without_guessing_at_underscores() {
        assert_eq!(
            super::source_names("`ns_3_a_b_c` and `ns_1_a_b_c` and `f_ns_3_a_b_c`"),
            "`a_b.c` and `a.b_c` and `ns_3_a_b_c`"
        );
        for other in ["ns_4_cart_total", "`ns_1_ß_f`", "`ns_99_a`", "`ns_hello`"] {
            assert_eq!(super::source_names(other), other);
        }
    }

    #[test]
    fn generated_types_read_like_the_source() {
        for (rust, source) in [
            ("`f64`", "`float`"),
            ("`Vec<u8>`", "`bytes`"),
            (
                "`&BlastoMap<std::string::String, f64>`",
                "`Map<string, float>`",
            ),
            ("`Record_Box<BlastoSet<Param_T>>`", "`Box<Set<T>>`"),
            ("`Record_Shop`", "`Shop`"),
            ("`Vec<u32>`", "`Vec<u32>`"),
        ] {
            assert_eq!(super::source_names(rust), source);
        }
    }

    #[test]
    fn diagnostic_columns_use_unicode_source_tokens_only() {
        use super::source_column;
        let rust = "    v_missing";
        let line = "console.log('π missing', missing); // missing";
        assert_eq!(source_column(line, rust, 5), Some(26));
        assert_eq!(source_column("missing + missing", rust, 5), None);
        assert_eq!(source_column("is_missing", rust, 5), None);
        let call = "ns_4_cart_total(1)";
        assert_eq!(
            source_column("cart.totals(); cart.total(1);", call, 1),
            Some(16)
        );
        assert_eq!(
            source_column("cart.total(1) + cart.total(2)", call, 1),
            None
        );
        assert_eq!(source_column("cart.totalled(1)", call, 1), None);
        assert_eq!(source_column("return true;", "    true", 5), Some(8));
        assert_eq!(
            source_column("const x: u8 = 256;", "let v_x = 256;", 11),
            Some(15)
        );
        assert_eq!(
            source_column("value.cost", "v_value.field_cost", 9),
            Some(7)
        );
        assert_eq!(source_column("const x = 1;", "let v_x = 1;", 1), None);
        assert_eq!(
            super::source_names("expected `bool`, found `&str`"),
            "expected `boolean`, found `string`"
        );
    }

    #[test]
    fn match_only_unambiguous_string_literals() {
        use super::source_column;
        let rust = r#"let v_x: u8 = String::from("Tea");"#;
        assert_eq!(source_column("const x: u8 = 'Tea';", rust, 15), Some(15));
        assert_eq!(
            source_column("const x: u8 = 'Tea' + 'Tea';", rust, 15),
            None
        );
        assert_eq!(source_column("const x: u8 = 'Coffee';", rust, 15), None);
        assert_eq!(
            source_column("const x: u8 = 'Tea';", r#""Tea""#, 1),
            Some(15)
        );
    }

    #[test]
    fn json_errors_keep_source_names_and_useful_hints() {
        use crate::frontend::Translation;
        use std::path::Path;
        let mut code = Translation::default();
        code.source_lines.push("console.log(city.len());".into());
        code.emit(1, "ns_4_city_len();");
        let error = super::Failure::compiler(
            "input.rs:1:1: error[E0425]: cannot find function `ns_4_city_len` in this scope: not found in this scope",
            &code,
        );
        let data: serde_json::Value =
            serde_json::from_str(&error.json(Path::new("city.blasto"))).unwrap();
        assert_eq!(data["code"], "compile");
        assert_eq!(data["line"], 1);
        assert_eq!(data["column"], 13);
        let message = data["message"].as_str().unwrap();
        assert!(message.contains("`city.len`"));
        assert!(!message.contains("ns_") && !message.contains("not found"));
        assert!(data["hint"].as_str().unwrap().contains(".length"));
        assert!(data["docs"].as_str().unwrap().ends_with("#text-functions"));
        for (code, msg, hint) in [
            (
                "E0308",
                "mismatched types: expected `bool`, found integer",
                "count > 0",
            ),
            (
                "E0308",
                "mismatched types: expected `String`, found integer",
                "template string",
            ),
            (
                "E0425",
                "cannot find function `ns_4_city_contains`",
                "includes(",
            ),
        ] {
            let message = format!("error[{code}]: {msg}");
            let restored = super::compiler_message(&message);
            let help = super::Hint::compiler(&message, &restored).suffix(false);
            assert!(help.contains(hint), "{help}");
        }
    }

    #[test]
    fn json_escape() {
        assert_eq!(super::quoted("x\n\t\\\"\0"), r#""x\n\t\\\"\u0000""#);
    }
}
