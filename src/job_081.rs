//! Standalone regression check. Run from the repository root with Python 3
//! and a locally built Blasto binary.
//!
//!     rustc --edition=2021 src/job_081.rs -o .scratch/check-map
//!     .scratch/check-map .scratch/target/debug/blasto
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ENTRY: &str = r#"import { Batch } from "./lib/stock.blasto";
function main(): void {
    const batch: Batch = { label: "pears", units: 12 };
    console.log(batch.units);
}
"#;
const LIBRARY: &str = "// Stock on hand\nexport interface Batch { label: string; units: u16; }\n";

// Compare parsed data so JSON formatting and object key order are irrelevant.
const COMPARE: &str = r#"
import json
import sys

def compare(ty, snapshot, saved, checked, doc):
    for report in (saved, checked, snapshot):
        assert report["schema"] == "blasto.map.v1" and report["ok"] is True, report
        assert report["files"] == 2, report
    assert saved["checked"] is False and checked["checked"] is True
    assert snapshot["skipped"] == [], snapshot["skipped"]
    assert snapshot["imports"] == [
        {"file": "main.blasto", "line": 1, "from": "lib/stock.blasto", "names": ["Batch"]}
    ], snapshot["imports"]
    assert doc["schema"] == "blasto.doc.v1" and doc["ok"] is True, doc
    mapped, = (m for m in snapshot["matches"] if m["kind"] == "record")
    documented, = doc["records"]
    assert mapped["name"] == documented["name"] == "Batch", (mapped, documented)
    assert mapped["exported"] is documented["exported"] is True, (mapped, documented)
    assert mapped["file"] == documented["file"] == "lib/stock.blasto", (mapped, documented)
    assert mapped["line"] == documented["line"] == 2, (mapped, documented)
    expected = [{"name": "label", "type": "string"}, {"name": "units", "type": ty}]
    assert mapped["fields"] == documented["fields"] == expected, (mapped, documented)

reports = map(json.loads, sys.argv[1:])
before, saved, checked, doc, stale, after, resaved, rechecked, updated = reports
compare("u16", before, saved, checked, doc)
assert stale["schema"] == "blasto.map.v1" and stale["ok"] is False, stale
assert stale["code"] == "map" and "stale blasto-map.json" in stale["message"], stale
assert before["revision"] != after["revision"], "unchanged source revision"
compare("u32", after, resaved, rechecked, updated)
"#;

struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn main() -> std::io::Result<()> {
    let cli = std::env::args_os()
        .nth(1)
        .expect("provide the local blasto executable");
    let cli = fs::canonicalize(cli)?;
    let root = Path::new(".scratch")
        .canonicalize()?
        .join(format!("map-{}", std::process::id()));
    fs::create_dir(&root)?;
    let project = Project(root);
    let dir = &project.0;
    fs::create_dir(dir.join("lib"))?;
    let library = dir.join("lib/stock.blasto");
    let snapshot = dir.join("blasto-map.json");
    fs::write(dir.join("main.blasto"), ENTRY)?;
    fs::write(&library, LIBRARY)?;

    let run = |args: &[&str], status| {
        let output = Command::new(&cli)
            .current_dir(dir)
            .env("HOME", dir)
            .env("USERPROFILE", dir)
            .env("TMPDIR", dir)
            .env("RUSTUP_AUTO_INSTALL", "0")
            .args(args)
            .arg("--json")
            .output()
            .expect("run blasto");
        assert_eq!(output.status.code(), Some(status), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).expect("UTF-8 report")
    };
    let refresh = || -> std::io::Result<[String; 4]> {
        let saved = run(&["map", "--save"], 0);
        let map = fs::read_to_string(&snapshot)?;
        let checked = run(&["map", "--check"], 0);
        assert_eq!(fs::read_to_string(&snapshot)?, map, "--check rewrote the map");
        let doc = run(&["doc", "main.blasto"], 0);
        Ok([map, saved, checked, doc])
    };
    let initial = refresh()?;
    // Only the field type changes. Preserve both file length and modification time.
    let stamp = library.metadata()?.modified()?;
    let updated = LIBRARY.replace("units: u16", "units: u32");
    fs::write(&library, &updated)?;
    fs::File::options()
        .write(true)
        .open(&library)?
        .set_modified(stamp)?;
    let stale = run(&["map", "--check"], 1);
    assert_eq!(
        fs::read_to_string(&snapshot)?,
        initial[0],
        "--check rewrote the map"
    );
    let refreshed = refresh()?;
    assert_eq!(fs::read_to_string(dir.join("main.blasto"))?, ENTRY);
    assert_eq!(fs::read_to_string(&library)?, updated);

    let status = Command::new("python3")
        .args(["-I", "-S", "-c", COMPARE])
        .args(initial)
        .arg(stale)
        .args(refreshed)
        .status()?;
    assert!(status.success(), "map/doc comparison failed");
    println!("--check rejected the stale map without rewriting it.");
    println!("Map and doc agree on Batch.units before (u16) and after refresh (u32).");
    Ok(())
}
