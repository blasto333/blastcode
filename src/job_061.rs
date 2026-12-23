//! Run from the repository root with a local Blasto build, wasm32-wasip1 and Node.
//!   TMPDIR="$PWD/.scratch" rustc --edition=2021 src/job_061.rs -o .scratch/job_061_check
//!   .scratch/job_061_check .scratch/target/release/blasto

use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::{env, fs, io};

fn build(cli: &Path, dir: &Path, name: &str, source: &str, wasi: bool) -> io::Result<PathBuf> {
    let input = dir.join(format!("{name}.blasto"));
    let extension = if wasi {
        "wasm"
    } else {
        env::consts::EXE_EXTENSION
    };
    let binary = dir.join(name).with_extension(extension);
    fs::write(&input, source)?;
    let mut cmd = Command::new(cli);
    cmd.env("TMPDIR", dir).env("RUSTUP_AUTO_INSTALL", "0");
    cmd.arg("build").arg(&input).arg("--release");
    if wasi {
        cmd.args(["--target", "wasm32-wasip1"]);
    }
    let result = cmd.arg("-o").arg(&binary).output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "building {} failed: {}",
            input.display(),
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(binary)
}

fn check(binary: &Path, raw: &str, code: i32, stdout: &str, stderr: &str) -> io::Result<()> {
    let mut cmd = if binary.extension().is_some_and(|ext| ext == "wasm") {
        let mut node = Command::new("node");
        node.args(["--no-warnings", "tests/wasi.mjs"]).arg(binary);
        node
    } else {
        Command::new(binary)
    };
    let result = cmd.arg(raw).output()?;
    if result.status.code() != Some(code)
        || result.stdout != stdout.as_bytes()
        || result.stderr != stderr.as_bytes()
    {
        return Err(io::Error::other(format!(
            "{} input {raw:?} expected exit {code}, stdout {stdout:?}, stderr {stderr:?}, got {result:?}",
            binary.display()
        )));
    }
    Ok(())
}

fn compare(cli: &Path, root: &Path) -> io::Result<()> {
    for (target, wasi) in [("native", false), ("wasm32-wasip1", true)] {
        let dir = root.join(target);
        fs::create_dir(&dir)?;
        for bits in [8, 16, 32, 64] {
            let ty = format!("i{bits}");
            // A bad typed argument exits before main, so run the guard independently.
            let text_source = format!(
                r#"function main(raw: string): void {{
    if (const value = checked_{ty}(raw)) {{
        console.log(value);
    }} else {{
        console.log("rejected");
    }}
}}"#
            );
            let typed_source =
                format!("function main(value: {ty}): void {{ console.log(value); }}");
            let text = build(cli, &dir, &format!("text-{ty}"), &text_source, wasi)?;
            let typed = build(cli, &dir, &format!("typed-{ty}"), &typed_source, wasi)?;

            // Compute both out-of-range neighbors without overflowing i64.
            let min = -(1_i128 << (bits - 1));
            let max = -min - 1;
            for (raw, checked, argument) in [
                ("+7", None, Some(7)),
                ("010", Some(10), Some(10)),
                ("-010", Some(-10), Some(-10)),
                ("-0", Some(0), Some(0)),
                ("+000", None, Some(0)),
                ("", None, None),
                (" 7", None, None),
                ("7 ", None, None),
                ("\t-7", None, None),
                ("-7\n", None, None),
                (&min.to_string(), Some(min), Some(min)),
                (&max.to_string(), Some(max), Some(max)),
                (&format!("+{max}"), None, Some(max)),
                (&(min - 1).to_string(), None, None),
                (&(max + 1).to_string(), None, None),
            ] {
                let value = checked.map_or_else(|| "rejected".to_owned(), |n| n.to_string());
                check(&text, raw, 0, &format!("{value}\n"), "")?;
                let typed_value = if let Some(n) = argument {
                    check(&typed, raw, 0, &format!("{n}\n"), "")?;
                    n.to_string()
                } else {
                    let diagnostic = format!("expected argument value: {ty}\n");
                    check(&typed, raw, 2, "", &diagnostic)?;
                    "exit 2".to_owned()
                };
                println!("{target} {ty} {raw:?}  checked={value}  typed={typed_value}");
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let cli = env::args_os()
        .nth(1)
        .expect("pass the local Blasto executable");
    let root = env::current_dir()?.join(format!(".scratch/job_061-{}", process::id()));
    fs::create_dir(&root)?;
    let result = compare(Path::new(&cli), &root);
    fs::remove_dir_all(root)?;
    result
}
