//! Invoke rustc directly, without a shell, Cargo project or dependency downloads.
use crate::error_help::Hint;
use crate::frontend::{Diagnostic, Translation};
use crate::Options;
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
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = parent.join(format!(".blasto-{}-{nonce}", std::process::id()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&path)?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug)]
pub struct Failure {
    code: &'static str,
    line: Option<usize>,
    column: Option<usize>,
    message: String,
    hint: Hint,
}

impl From<Diagnostic> for Failure {
    fn from(d: Diagnostic) -> Self {
        Self {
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
            code,
            line: None,
            column: None,
            message: message.into(),
            hint: Hint::None,
        }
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
        let mut location = path.display().to_string();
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
    fn compiler(stderr: &str, code: &Translation) -> Self {
        // rustc --error-format=short uses input.rs:LINE:COLUMN: error[...].
        // Rust columns refer to generated syntax, so only report mapped lines.
        for msg in stderr.lines() {
            if let Some(raw) = msg.strip_prefix("input.rs:") {
                let mut pieces = raw.splitn(3, ':');
                let line = pieces.next().and_then(|s| s.parse::<usize>().ok());
                let _col = pieces.next();
                if let Some(message) = pieces
                    .next()
                    .map(str::trim)
                    .filter(|s| s.starts_with("error"))
                {
                    let restored = source_names(message);
                    return Self {
                        code: "compile",
                        line: line
                            .and_then(|i| i.checked_sub(1))
                            .and_then(|i| code.lines.get(i).copied()),
                        column: None,
                        hint: Hint::compiler(message, &restored),
                        message: restored,
                    };
                }
            }
        }
        Self {
            code: "toolchain",
            line: None,
            column: None,
            message: stderr.trim().to_owned(),
            hint: Hint::None,
        }
    }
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
        let qualified = || {
            let (len, name) = part.strip_prefix("ns_")?.split_once('_')?;
            let (prefix, rest) = name.split_at_checked(len.parse().ok()?)?;
            let helper = rest.strip_prefix('_')?;
            Some((prefix, helper))
        };
        if let Some(name) = part
            .trim_start_matches('&')
            .strip_prefix("Record_")
            .or_else(|| part.strip_prefix("field_"))
        {
            result.push_str(name);
        } else if let Some((prefix, helper)) = qualified() {
            result.push_str(prefix);
            result.push('.');
            result.push_str(helper);
        } else {
            result.push_str(part);
        }
    }
    result
}

fn rustc_error(e: io::Error) -> Failure {
    Failure {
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
    let input = scratch.0.join("input.rs");
    fs::write(&input, &code.rust)?;
    if matches!(opt.emit, Emit::Rust) {
        return Ok(input);
    }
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
    let result = cmd.output().map_err(rustc_error)?;
    if !result.status.success() {
        return Err(Failure::compiler(
            &String::from_utf8_lossy(&result.stderr),
            code,
        ));
    }
    Ok(scratch.0.join(file))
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
    fn reports_qualified_names_without_guessing_at_underscores() {
        assert_eq!(
            super::source_names("`ns_3_a_b_c` and `ns_1_a_b_c` and `f_ns_3_a_b_c`"),
            "`a_b.c` and `a.b_c` and `f_ns_3_a_b_c`"
        );
        for other in ["ns_4_cart_total", "`ns_1_ß_f`", "`ns_99_a`", "`ns_hello`"] {
            assert_eq!(super::source_names(other), other);
        }
    }

    #[test]
    fn json_escape() {
        assert_eq!(super::quoted("x\n\t\\\"\0"), r#""x\n\t\\\"\u0000""#);
    }
}
