//! Trace two entries sharing a predicate, then switch only the second callback.
//! Run from the repository root with a local Blasto CLI and Python 3 (stdlib).
//!
//!     rustc --edition=2021 src/job_031.rs -o .scratch/job_031_trace
//!     .scratch/job_031_trace .scratch/target/debug/blasto

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

const PREDICATES: &str = r#"export function isEven(n: u32): boolean { return n % 2 === 0; }
export function isZero(n: u32): boolean { return n === 0; }
"#;

const FIRST: &str = r#"import { isEven } from "./predicates.blasto";
function firstMatch(values: u32[]): u32 {
    return values.find(isEven) ?? 9;
}
test(firstMatch([3, 0, 4]) === 0);
test([1, 2].some(isEven) === true);
function main(): void { console.log(firstMatch([3, 4, 0])); }
"#;

const LAST: &str = r#"import { isEven, isZero } from "./predicates.blasto";
function lastMatch(values: u32[]): u32 {
    return values.findLast(isEven) ?? 9;
}
test([1, 2].length === 2);
test(lastMatch([1, 0]) === 0);
test(lastMatch([3]) === 9);
function main(): void { console.log(lastMatch([3, 0, 4])); }
"#;

// Compare parsed fields so whitespace and JSON object key order are immaterial.
const CHECK: &str = r#"
import json

first = ("first.blasto", ["firstMatch", "main"], [5, 6])
last = ("last.blasto", ["lastMatch", "main"], [6, 7])

def check(phase, name, refreshed, expected):
    with open(f"{phase}-{name}.json", encoding="utf-8") as stream:
        report = json.load(stream)
    assert report["ok"] is True and report["schema"] == "blasto.map.v1", report
    assert report["files"] == 3 and report["skipped"] == [], report
    assert report["refreshed"] == refreshed, report
    match, = report["matches"]
    assert match["kind"] == "function" and match["exported"] is True, match
    assert (match["file"], match["name"]) == ("predicates.blasto", name), match
    related = match["related"]
    assert related["callers"] == [] and related["tests"] == [], related
    actual = [(m["file"], m["callers"], m["tests"]) for m in related.get("modules", [])]
    assert actual == expected, (phase, name, actual, expected)
    print(f"{phase}  {name}  ({refreshed} refreshed)")
    if not actual:
        print("  No related entries")
    for file, callers, tests in actual:
        print(f"  {file}  callers {', '.join(callers)}  tests {tests}")

check("before", "isEven", 3, [first, last])
check("before", "isZero", 0, [])
check("after", "isEven", 1, [first])
check("after", "isZero", 0, [last])
"#;

fn main() -> io::Result<()> {
    let cli = env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "supply the Blasto path"))?;
    let cli = PathBuf::from(cli).canonicalize()?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let run = PathBuf::from(".scratch")
        .canonicalize()?
        .join(format!("job_031-{}-{stamp}", process::id()));
    fs::create_dir(&run)?;
    let project = run.join("project");
    fs::create_dir(&project)?;
    println!("Fixtures and reports in {}", run.display());
    fs::write(project.join("predicates.blasto"), PREDICATES)?;
    fs::write(project.join("first.blasto"), FIRST)?;

    // Both names stay imported. Only the call should connect last.blasto to a predicate.
    let switched = LAST.replacen("findLast(isEven)", "findLast(isZero)", 1);
    for (phase, source) in [("before", LAST), ("after", switched.as_str())] {
        fs::write(project.join("last.blasto"), source)?;
        for name in ["isEven", "isZero"] {
            let output = Command::new(&cli)
                .current_dir(&project)
                .env("HOME", &run)
                .env("USERPROFILE", &run)
                .args(["map", ".", "--find", name, "--json"])
                .output()?;
            fs::write(run.join(format!("{phase}-{name}.json")), &output.stdout)?;
            if !output.status.success() {
                return Err(io::Error::other(format!(
                    "{phase} --find {name} failed ({}): {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                )));
            }
        }
    }
    let status = Command::new("python3")
        .current_dir(run)
        .args(["-I", "-c", CHECK])
        .status()?;
    if !status.success() {
        return Err(io::Error::other("unexpected map results"));
    }
    Ok(())
}
