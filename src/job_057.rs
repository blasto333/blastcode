//! Standalone module limit check for a local Blasto CLI with WASI support.
//! Run from the repository root with an existing .scratch directory.
//!
//! rustc --edition=2021 src/job_057.rs -o .scratch/job_057-check
//! .scratch/job_057-check .scratch/target/debug/blasto

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{self, Command};

fn fixture(dir: &Path, overflow: bool) -> io::Result<()> {
    fs::create_dir(dir)?;
    // Visit main, 28 helpers, left, leaf, then right. The second edge to
    // leaf is resolved when all 32 slots are already occupied.
    let mut entry = String::new();
    let mut sum = String::from("left() + right()");
    for i in 1..=28 {
        entry.push_str(&format!("import {{ part{i} }} from \"./part{i}.blasto\";\n"));
        sum.push_str(&format!(" + part{i}()"));
        fs::write(
            dir.join(format!("part{i}.blasto")),
            format!("export function part{i}(): u32 {{ return 1; }}\n"),
        )?;
    }
    entry.push_str(&format!(
        "import {{ left }} from \"./left.blasto\";\n\
         import {{ right }} from \"./right.blasto\";\n\
         function total(): u32 {{ return {sum}; }}\n\
         test(total() === 42);\n\
         function main(): void {{ console.log(total()); }}\n"
    ));
    fs::write(dir.join("main.blasto"), entry)?;
    fs::write(
        dir.join("leaf.blasto"),
        "export function leaf(): u32 { return 7; }",
    )?;

    let shared = "import { leaf } from \"./leaf.blasto\";\n";
    fs::write(
        dir.join("left.blasto"),
        format!("{shared}export function left(): u32 {{ return leaf(); }}\n"),
    )?;
    let mut right = String::from(shared);
    if overflow {
        fs::write(
            dir.join("extra.blasto"),
            "export function extra(): u32 { return 1; }",
        )?;
        right.push_str("\n    import { extra } from \"./extra.blasto\";\n");
    }
    right.push_str("export function right(): u32 { return leaf(); }\n");
    fs::write(dir.join("right.blasto"), right)
}

fn check(cli: &Path, root: &Path) -> io::Result<()> {
    fixture(&root.join("32"), false)?;
    fixture(&root.join("33"), true)?;

    let limit = "blasto: right.blasto:3:5: import: a program can use at most 32 files";
    for (target, flags) in [
        ("native", &[][..]),
        ("WASI", &["--target", "wasm32-wasip1"]),
    ] {
        // Check rejection first. It should work even without a target linker.
        for (files, status, expected) in [(33, 1, limit), (32, 0, "1 passed, 0 failed")] {
            let output = Command::new(cli)
                .current_dir(root.join(files.to_string()))
                .env("TMPDIR", root)
                .env("TMP", root)
                .env("RUSTUP_AUTO_INSTALL", "0")
                .args(["test", "main.blasto"])
                .args(flags)
                .output()?;
            let stream = if status == 0 {
                &output.stdout
            } else {
                &output.stderr
            };
            if output.status.code() != Some(status)
                || String::from_utf8_lossy(stream).trim_end() != expected
            {
                return Err(io::Error::other(format!(
                    "{target} with {files} files expected exit {status} and {expected:?}, \
                     got {output:?}"
                )));
            }
            println!("{target} with {files} files matched {expected:?}");
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let cli = env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::other("provide the path to the local Blasto binary"))?;
    let cli = fs::canonicalize(cli)?;
    let root = env::current_dir()?.join(format!(".scratch/job_057-{}", process::id()));
    fs::create_dir(&root)?;
    let result = check(&cli, &root);
    result.and(fs::remove_dir_all(root))
}
