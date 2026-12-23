//! Standalone check for an imported helper and its expanded test cases.
//! From the repository root, with a locally built Blasto CLI
//!   rustc --edition=2021 src/job_060.rs -o .scratch/check_060
//!   .scratch/check_060 .scratch/target/debug/blasto
//! Add --native-only to check just the host when WASI is unavailable.
use std::path::Path;
use std::process::{self, Command, ExitCode};
use std::{env, fs, io};

const ENTRY: &str = r#"import { total } from "./prices.blasto";

function pair(price: u32): u32 {
    return total(price, 2);
}

test(pair(2) === 4);
test.each(0, 4, price => total(price, 0) === 0);
test.each(5, 7, price => total(price, 1) === price);

function main(): void { console.log(pair(2)); }
"#;

// One indirect test, then four and two direct calls on their respective lines.
const LINES: [usize; 7] = [7, 8, 8, 8, 8, 9, 9];

fn expected_affected() -> String {
    let tests = LINES
        .iter()
        .enumerate()
        .map(|(i, line)| format!(r#"{{"number":{},"file":"main.blasto","line":{line}}}"#, i + 1))
        .collect::<Vec<_>>()
        .join(",");
    [
        r#"{"ok":true,"schema":"blasto.affected.v1","function":"total","file":"prices.blasto","line":2,"#,
        r#""callers":[{"name":"pair","file":"main.blasto","line":3},"#,
        r#"{"name":"main","file":"main.blasto","line":11}],"tests":["#,
        &tests,
        r#"],"direct_callers":["pair"],"routes":[]}"#,
    ]
    .concat()
}

// Addition still passes pair(2) and total(0, 0). Keep the entry tests fixed.
const FAILURES: &str = concat!(
    r#"{"file":"main.blasto","line":8,"expr":"total(1, 0)","got":"1","want":"0"},"#,
    r#"{"file":"main.blasto","line":8,"expr":"total(2, 0)","got":"2","want":"0"},"#,
    r#"{"file":"main.blasto","line":8,"expr":"total(3, 0)","got":"3","want":"0"},"#,
    r#"{"file":"main.blasto","line":9,"expr":"total(5, 1)","got":"6","want":"5"},"#,
    r#"{"file":"main.blasto","line":9,"expr":"total(6, 1)","got":"7","want":"6"}"#,
);

fn check(cli: &Path, dir: &Path, args: &[&str], status: i32, expected: &str) -> io::Result<bool> {
    let output = Command::new(cli)
        .current_dir(dir)
        .env("TMPDIR", dir)
        .args(args)
        .output()?;
    let actual = String::from_utf8_lossy(&output.stdout);
    let suite = dir.file_name().unwrap().to_string_lossy();
    let command = args.join(" ");
    if output.status.code() == Some(status) && actual.trim_end() == expected {
        println!("{suite} suite matched for `blasto {command}` (exit {status})");
        Ok(true)
    } else {
        eprintln!("{suite} suite mismatch for `blasto {command}`");
        eprintln!("Expected exit {status} and {expected}\nReceived {output:?}");
        Ok(false)
    }
}

fn run(cli: &Path, root: &Path, native_only: bool) -> io::Result<bool> {
    let doc = ["doc", "main.blasto", "--affected", "total", "--json"];
    let native = ["test", "main.blasto", "--json"];
    let wasi = ["test", "main.blasto", "--json", "--target", "wasm32-wasip1"];
    let affected = expected_affected();
    let mut matched = true;
    for (name, op, ok, failures) in [("pass", "*", true, ""), ("fail", "+", false, FAILURES)] {
        let dir = root.join(name);
        fs::create_dir(&dir)?;
        fs::write(dir.join("main.blasto"), ENTRY)?;
        let prices = format!(
            "/// Price for the whole order.\n\
             export function total(price: u32, quantity: u32): u32 {{ return price {op} quantity; }}\n"
        );
        fs::write(dir.join("prices.blasto"), prices)?;

        let report = format!(
            r#"{{"schema":1,"ok":{ok},"tests":{},"failures":[{failures}]}}"#,
            LINES.len()
        );
        let status = i32::from(!ok);
        matched &= check(cli, &dir, &doc, 0, &affected)?;
        matched &= check(cli, &dir, &native, status, &report)?;
        if !native_only {
            matched &= check(cli, &dir, &wasi, status, &report)?;
        }
    }
    Ok(matched)
}

fn main() -> io::Result<ExitCode> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let native_only = match args.as_slice() {
        [_] => false,
        [_, flag] if flag == "--native-only" => true,
        _ => {
            eprintln!("Usage: check_060 PATH_TO_BLASTO [--native-only]");
            return Ok(ExitCode::FAILURE);
        }
    };
    let cli = fs::canonicalize(&args[0])?;
    let root = env::current_dir()?.join(format!(".scratch/job_060-{}", process::id()));
    fs::create_dir(&root)?;
    let result = run(&cli, &root, native_only);
    fs::remove_dir_all(root)?;
    Ok(if result? {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
