//! From the checkout root, with .scratch/ present:
//! TMPDIR="$PWD/.scratch" rustc --edition=2021 src/job_034.rs -o .scratch/check_034
//! .scratch/check_034 .scratch/target/debug/blasto [--wasi]
//! The optional flag checks WASI against the same expectations after native.

use std::env;
use std::fs;
use std::path::Path;
use std::process::{self, Command};

// Both branches import price. pair calls it twice, and trio calls it both
// directly and via pair. Only main reaches sample, so tests skip that path.
const FILES: &[(&str, &str)] = &[
    (
        "main.blasto",
        r#"import { trio } from "./packs.blasto";
import { single } from "./loose.blasto";
function order(n: u32): u32 { return trio(n) + single(n); }
function sample(): u32 { return order(1); }
function main(): void { console.log(sample()); }
test(order(2) === 40);
test(20 === order(1));
"#,
    ),
    (
        "packs.blasto",
        r#"import { price } from "./price.blasto";
export function pair(n: u32): u32 { return price(n) + price(n); }
export function trio(n: u32): u32 { return pair(n) + price(n); }
"#,
    ),
    (
        "loose.blasto",
        r#"import { price } from "./price.blasto";
export function single(n: u32): u32 { return price(n); }
"#,
    ),
    (
        "price.blasto",
        "export function price(n: u32): u32 { return n * 5; }\n",
    ),
];

// Match the ordered CLI reports, including duplicate-sensitive caller lists.
const AFFECTED: &str = concat!(
    r#"{"ok":true,"schema":"blasto.affected.v1","function":"price","file":"price.blasto","line":1,"callers":["#,
    r#"{"name":"order","file":"main.blasto","line":3},"#,
    r#"{"name":"sample","file":"main.blasto","line":4},"#,
    r#"{"name":"main","file":"main.blasto","line":5},"#,
    r#"{"name":"pair","file":"packs.blasto","line":2},"#,
    r#"{"name":"trio","file":"packs.blasto","line":3},"#,
    r#"{"name":"single","file":"loose.blasto","line":2}],"tests":["#,
    r#"{"number":1,"file":"main.blasto","line":6},{"number":2,"file":"main.blasto","line":7}],"#,
    r#""direct_callers":["pair","trio","single"],"routes":[]}"#,
);

// Each of the two orders invokes price twice via pair, once more via trio
// and once via single. The shared file contributes just one counter.
const COVERAGE: &str = concat!(
    r#"{"schema":1,"ok":true,"tests":2,"failures":[],"coverage":{"covered":5,"total":6,"calls":{"#,
    r#""order":2,"sample":0,"pair":2,"trio":2,"price":8,"single":2},"uncovered":["sample"]}}"#,
);

fn check(cli: &Path, dir: &Path, wasi: bool) -> Result<(), Box<dyn std::error::Error>> {
    for (name, source) in FILES {
        fs::write(dir.join(name), source)?;
    }
    let compare = |args: &[&str], expected: &str| -> Result<(), Box<dyn std::error::Error>> {
        let out = Command::new(cli)
            .current_dir(dir)
            .env("TMPDIR", dir)
            .env("TMP", dir)
            .env("TEMP", dir)
            .args(args)
            .arg("--json")
            .output()?;
        let report = std::str::from_utf8(&out.stdout)?.trim_end();
        if !out.status.success() || report != expected {
            return Err(format!("{args:?} expected {expected}, got {out:?}").into());
        }
        println!("{} {report}", args.join(" "));
        Ok(())
    };
    compare(&["doc", "main.blasto", "--affected", "price"], AFFECTED)?;
    compare(&["test", "main.blasto", "--coverage"], COVERAGE)?;
    if wasi {
        compare(
            &["test", "main.blasto", "--coverage", "--target", "wasm32-wasip1"],
            COVERAGE,
        )?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (cli, wasi) = match args.as_slice() {
        [cli] => (cli, false),
        [cli, flag] if flag == "--wasi" => (cli, true),
        _ => return Err("usage: check_034 <path-to-blasto> [--wasi]".into()),
    };
    let cli = fs::canonicalize(cli)?;
    let dir = fs::canonicalize(".scratch")?.join(format!("diamond-{}", process::id()));
    fs::create_dir(&dir)?;
    let result = check(&cli, &dir, wasi);
    fs::remove_dir_all(dir)?;
    result
}
