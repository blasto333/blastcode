//! A saved project map is portable, private and checked against the current source.
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const SOURCE: &str = concat!(
    "/// private-comment\n",
    "function tag(s: string): string { return [s, \"private-body\"].join(\"\"); }\n",
    "test(tag(\"private-input\") === \"private-inputprivate-body\");\n",
    "function main(): void { console.log(tag(\"private-call\")); }\n",
);

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "map-export-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("home")).unwrap();
        fs::create_dir_all(dir.join("project/src")).unwrap();
        fs::write(dir.join("project/src/tag.blasto"), SOURCE).unwrap();
        let notes = json!({"src/tag.blasto":{"tag":{"rules":["private-note"]}}});
        fs::write(dir.join("project/blasto.context.json"), notes.to_string()).unwrap();
        Self(dir)
    }

    fn export(&self) -> PathBuf {
        self.0.join("project/blasto-map.json")
    }

    fn run(&self, args: &[&str], success: bool) {
        let home = self.0.join("home");
        let out = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(self.0.join("project"))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .arg("map")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), success, "{args:?}: {out:?}");
        if success && args.contains(&"--json") {
            let report: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(report["ok"], true);
        }
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn export_is_identical_across_homes_and_omits_private_data() {
    let p = Project::new();
    p.run(&["--check", "--json"], false);
    assert!(!p.export().exists());
    p.run(&["--save", "--json"], true);
    let saved = fs::read_to_string(p.export()).unwrap();
    let map: Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(map["schema"], "blasto.map.v1");
    assert_eq!(map["ok"], true);
    assert_eq!(map["files"], 1);
    assert_eq!(map["skipped"], json!([]));
    assert!(map.get("refreshed").is_none());
    assert!(!saved.contains("private-") && !saved.contains("map-export-"));
    let matches = map["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 2);
    assert!(matches.iter().all(|m| m["file"] == "src/tag.blasto"
        && m.get("source").is_none()
        && m.get("notes").is_none()));
    let tag = matches.iter().find(|m| m["name"] == "tag").unwrap();
    assert_eq!(tag["kind"], "function");
    assert_eq!(tag["line"], 2);
    assert_eq!(tag["signature"], "function tag(s: string): string");
    assert_eq!(tag["related"]["tests"], json!([3]));
    assert_eq!(tag["related"]["callers"], json!(["main"]));
    p.run(&["--check", "--json"], true);
    assert_eq!(fs::read_to_string(p.export()).unwrap(), saved);
    p.run(&["--save"], true);
    assert_eq!(fs::read_to_string(p.export()).unwrap(), saved);
    let other = Project::new();
    other.run(&[".", "--save"], true);
    assert_eq!(fs::read_to_string(other.export()).unwrap(), saved);
}

#[test]
fn same_length_body_edit_requires_an_explicit_refresh() {
    let p = Project::new();
    p.run(&["src", "--save"], true);
    assert!(!p.export().exists());
    let src = p.0.join("project/src/tag.blasto");
    let export = src.with_file_name("blasto-map.json");
    let saved = fs::read(&export).unwrap();
    let stamp = fs::metadata(&src).unwrap().modified().unwrap();
    fs::write(&src, SOURCE.replace("private-call", "private-edit")).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&src)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    p.run(&["src", "--check", "--json"], false);
    assert_eq!(fs::read(&export).unwrap(), saved);
    p.run(&["src", "--save", "--json"], true);
    assert_ne!(fs::read(&export).unwrap(), saved);
    p.run(&["src", "--check"], true);
}

#[test]
fn refuses_unrelated_and_manually_edited_exports() {
    let p = Project::new();
    p.run(&["--save"], true);
    let saved = fs::read_to_string(p.export()).unwrap();
    for content in [
        "keep me".to_owned(),
        saved.replace("\"tag\"", "\"bag\""),
        saved + " ",
    ] {
        fs::write(p.export(), &content).unwrap();
        for mode in ["--check", "--save"] {
            p.run(&[mode], false);
            assert_eq!(fs::read_to_string(p.export()).unwrap(), content);
        }
    }
}

#[test]
fn rejects_queries_and_incomplete_scans_without_replacing_the_map() {
    let p = Project::new();
    p.run(&["--save"], true);
    let saved = fs::read(p.export()).unwrap();
    p.run(&["--save", "--check"], false);
    for mode in ["--save", "--check"] {
        p.run(&[mode, "--find", "tag"], false);
        p.run(&[mode, "--source"], false);
        p.run(&[mode, "--file", "src/tag.blasto"], false);
        p.run(&[mode, "--notes"], false);
    }
    fs::write(p.0.join("project/bad.blasto"), "?").unwrap();
    for mode in ["--save", "--check"] {
        p.run(&[mode, "--json"], false);
        assert_eq!(fs::read(p.export()).unwrap(), saved);
    }
}

#[cfg(unix)]
#[test]
fn refuses_even_a_link_to_a_valid_export() {
    let p = Project::new();
    p.run(&["--save"], true);
    let outside = p.0.join("outside.json");
    fs::rename(p.export(), &outside).unwrap();
    let saved = fs::read(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, p.export()).unwrap();
    for mode in ["--check", "--save"] {
        p.run(&[mode], false);
        assert!(p.export().is_symlink());
        assert_eq!(fs::read(&outside).unwrap(), saved);
    }
}
