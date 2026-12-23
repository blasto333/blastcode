//! From the repo root, run `rustc --edition=2021 src/job_044.rs -o .scratch/job_044`.
//! Run `.scratch/job_044` to write fixtures, or pass a local Blasto binary
//! as the only argument to also check native and WASI builds.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;
use std::{env, fs, io};

const LIMIT: usize = 1 << 20;

fn fixture(dir: &Path, bytes: usize) -> io::Result<PathBuf> {
    let main = "import { tea } from \"./tea.blasto\"; // 茶\r\n\
                import { cake } from \"./cake.blasto\"; // 🍰\r\n\
                function main(): void { console.log(tea() + cake()); }\r\n";
    let tea = "import { cost } from \"./cost.blasto\";\r\n\
               export function tea(): u32 { return cost(1); }\r\n";
    let cake = "import { cost } from \"./cost.blasto\";\r\n\
                export function cake(): u32 { return cost(2); }\r\n";
    let cost = "export function cost(n: u32): u32 { return n * 5; }\r\n// 5¢ ";

    // Four unique files need three LF separators. Extend only the shared
    // file's trailing comment so the two programs differ by one ASCII byte.
    let padding = bytes - 3 - main.len() - tea.len() - cake.len() - cost.len();
    let cost = format!("{cost}{}", "x".repeat(padding));
    let files = [
        ("main.blasto", main),
        ("tea.blasto", tea),
        ("cake.blasto", cake),
        ("cost.blasto", cost.as_str()),
    ];
    fs::create_dir(dir)?;
    let mut written = 0;
    for (name, text) in files {
        let path = dir.join(name);
        fs::write(&path, text)?;
        written += fs::metadata(path)?.len();
    }
    assert_eq!(written + (files.len() - 1) as u64, bytes as u64);
    let entry = dir.join("main.blasto");
    println!("{bytes} bytes including separators at {}", entry.display());
    Ok(entry)
}

fn main() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let root = Path::new(".scratch").join(format!("job_044-{stamp}"));
    fs::create_dir(&root)?;
    let exact = fixture(&root.join("exact"), LIMIT)?;
    let over = fixture(&root.join("over"), LIMIT + 1)?;
    let Some(blasto) = env::args_os().nth(1) else {
        return Ok(());
    };

    for target in ["native", "wasm32-wasip1"] {
        let build = |entry: &Path, dest: &Path| {
            let mut cmd = Command::new(&blasto);
            cmd.env("RUSTUP_AUTO_INSTALL", "0").arg("build").arg(entry);
            if target != "native" {
                cmd.args(["--target", target]);
            }
            cmd.arg("-o").arg(dest).output()
        };
        let rejected = root.join(format!("{target}-over"));
        let result = build(&over, &rejected)?;
        let expected = format!(
            "blasto: {}:2:1: import: an imported program can use at most 1 MiB of source",
            over.display()
        );
        assert_eq!(result.status.code(), Some(1), "{target} {result:?}");
        assert_eq!(String::from_utf8_lossy(&result.stderr).trim(), expected);
        assert!(!rejected.exists());
        println!("{target} rejected exactly one extra byte at the second import");

        let program = root.join(if target == "native" {
            "native"
        } else {
            "main.wasm"
        });
        let result = build(&exact, &program)?;
        if !result.status.success() {
            let message = String::from_utf8_lossy(&result.stderr);
            return Err(io::Error::other(format!("{target} build failed. {message}")));
        }
        let run = if target == "native" {
            Command::new(program).output()?
        } else {
            Command::new("node")
                .arg("tests/wasi.mjs")
                .arg(program)
                .output()?
        };
        assert!(run.status.success(), "{target} {run:?}");
        assert_eq!(run.stdout, b"15\n");
        println!("{target} printed 15 at the limit");
    }
    Ok(())
}
