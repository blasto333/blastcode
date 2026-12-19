//! Exercise the project map across separate processes with a private home.
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "blasto map {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("home")).unwrap();
        fs::create_dir(dir.join("project")).unwrap();
        Self(dir)
    }

    fn write(&self, file: &str, source: &str) -> PathBuf {
        let path = self.0.join("project").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        path
    }

    fn output(&self, args: &[&str]) -> Output {
        let home = self.0.join("home");
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(self.0.join("project"))
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .arg("map")
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    }

    fn map(&self, args: &[&str]) -> Value {
        let out = self.output(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(value["ok"], true);
        assert_eq!(value["schema"], "blasto.map.v1");
        value
    }

    fn reject(&self, args: &[&str]) {
        let out = self.output(args);
        assert!(!out.status.success(), "{args:?}: {out:?}");
        for stream in [&out.stdout, &out.stderr] {
            assert!(!String::from_utf8_lossy(stream).contains("private-body"));
        }
    }

    fn cache(&self) -> PathBuf {
        let mut paths = fs::read_dir(self.0.join("home/.blasto/maps")).unwrap();
        let path = paths.next().unwrap().unwrap().path();
        assert!(paths.next().is_none());
        path
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn refreshes_only_changed_files_and_forgets_old_paths() {
    let project = Project::new();
    let item = project.write("src/item.blasto", "fn tea() -> u32 { 1 }\nfn main() {}");
    let other = project.write("other.blasto", "fn main() {}");
    let cold = project.map(&[]);
    assert_eq!(cold["files"], 2);
    assert_eq!(cold["refreshed"], 2);
    let warm = project.map(&["."]);
    assert_eq!(warm["refreshed"], 0);
    assert_eq!(warm["matches"], cold["matches"]);

    // Same length and timestamp, different contents.
    let stamp = fs::metadata(&item).unwrap().modified().unwrap();
    fs::write(&item, "fn pie() -> u32 { 2 }\nfn main() {}").unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&item)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    let edited = project.map(&["--find", "pie"]);
    assert_eq!(edited["refreshed"], 1);
    assert_eq!(edited["matches"][0]["file"], "src/item.blasto");
    assert_eq!(edited["matches"][0]["signature"], "fn pie() -> u32");

    fs::rename(&item, item.with_file_name("menu.blasto")).unwrap();
    fs::remove_file(other).unwrap();
    let renamed = project.map(&[]);
    assert_eq!(renamed["files"], 1);
    let matches = renamed["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 2);
    assert!(matches.iter().all(|m| m["file"] == "src/menu.blasto"));
    assert!(matches.iter().all(|m| m["name"] != "tea"));
    assert_eq!(
        project.map(&["src", "--find", "pie"])["matches"][0]["file"],
        "menu.blasto"
    );
}

#[test]
fn cache_omits_source_and_recovers_from_corruption() {
    let project = Project::new();
    project.write(
        "tag.blasto",
        concat!(
            "/// private-comment\n",
            "fn tag(s: str) -> str !pure { text.join([s, \"private-body\"]) }\n",
            "test tag(\"secret-\") == \"secret-private-body\"\n",
            "fn main() { print(\"private-neighbor\") }\n",
        ),
    );
    let cold = project.map(&["--find", "tag"]);
    let found = project.map(&["--find", "tag", "--source"]);
    assert_eq!(
        found["matches"][0]["source"],
        "fn tag(s: str) -> str !pure { text.join([s, \"private-body\"]) }"
    );
    assert!(cold["matches"][0].get("source").is_none());
    let cache = project.cache();
    let saved = fs::read_to_string(&cache).unwrap();
    for marker in [
        "private-comment",
        "private-body",
        "secret-",
        "private-neighbor",
    ] {
        assert!(!saved.contains(marker));
        assert!(!cold.to_string().contains(marker));
    }
    assert_eq!(fs::read_dir(project.0.join("project")).unwrap().count(), 1);
    fs::write(&cache, "{broken").unwrap();
    let repaired = project.map(&["--find", "tag"]);
    assert_eq!(repaired["refreshed"], 1);
    assert_eq!(repaired["matches"], cold["matches"]);
    assert_eq!(project.map(&[])["refreshed"], 0);
}

#[test]
fn only_one_exact_match_can_reveal_source() {
    let project = Project::new();
    let one = project.write(
        "one.blasto",
        "fn label() -> str { \"private-body\" }\nfn main() {}",
    );
    fs::copy(&one, project.0.join("one.blasto")).unwrap();
    project.write(
        "two.blasto",
        "fn label() -> str { \"second\" }\nfn main() {}",
    );
    let report = project.map(&["--find", "label"]);
    let matches = report["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 2);
    for file in ["one.blasto", "two.blasto"] {
        assert!(matches
            .iter()
            .any(|m| m["file"] == file && m["name"] == "label"));
    }
    let selected = project.map(&["--find", "label", "--file", "two.blasto", "--source"]);
    assert_eq!(selected["matches"].as_array().unwrap().len(), 1);
    assert_eq!(
        selected["matches"][0]["source"],
        "fn label() -> str { \"second\" }"
    );
    for args in [
        &["--find", "label", "--source"][..],
        &["--find", "lab", "--file", "one.blasto", "--source"],
        &["--find", "label", "--file", "missing.blasto", "--source"],
        &["--source"],
        &["--file", "one.blasto"],
        &["--find", "label", "--find", "main"],
        &["--find", "label", "--file", "../one.blasto", "--source"],
        &["--find", "label", "--file", "src/../one.blasto", "--source"],
        &["--find", "label", "--apply"],
    ] {
        project.reject(args);
    }
    project.reject(&[
        "--find",
        "label",
        "--file",
        one.to_str().unwrap(),
        "--source",
    ]);
}

#[test]
fn records_and_related_declarations_stay_in_the_selected_file() {
    let project = Project::new();
    project.write(
        "shop.blasto",
        concat!(
            "record Item { label: str, cost: u32 }\n",
            "fn base(n: u32) -> u32 !pure { n }\n",
            "fn price(n: u32) -> u32 !pure { base(n) + base(n) }\n",
            "fn pair(n: u32) -> u32 !pure { price(n) }\n",
            "@GET \"/shop\"\n",
            "fn shop(n: u32) -> u32 !pure { pair(n) }\n",
            "test price(2) == 4\n",
            "test pair(3) == 6\n",
            "test base(4) == 4\n",
            "fn main() { print(shop(1)) }\n",
        ),
    );
    project.write(
        "other.blasto",
        concat!(
            "fn price(n: u32) -> u32 { n }\n",
            "fn elsewhere() -> u32 { price(4) }\n",
            "test elsewhere() == 4\n",
            "fn main() {}\n",
        ),
    );
    let item = &project.map(&["--find", "Item"])["matches"][0];
    assert_eq!(item["kind"], "record");
    assert_eq!(item["line"], 1);
    assert_eq!(
        item["fields"],
        json!([{"name":"label","type":"str"},{"name":"cost","type":"u32"}])
    );
    let price = &project.map(&["--find", "price", "--file", "shop.blasto"])["matches"][0];
    assert_eq!(price["kind"], "function");
    assert_eq!(price["line"], 3);
    assert_eq!(
        price["related"],
        json!({
            "calls":["base"], "callers":["pair","shop","main"], "tests":[7,8], "routes":["/shop"]
        })
    );
}

#[test]
fn ignores_artifacts_and_replaces_stale_entries_with_parse_locations() {
    let project = Project::new();
    for dir in [
        ".hidden",
        "node_modules",
        "target",
        "dist",
        "vendor",
        "build",
    ] {
        project.write(&format!("src/{dir}/bad.blasto"), "?");
    }
    project.write(".ignore.blasto", "?");
    project.write("other.txt", "?");
    project.write("src/good.blasto", "fn main() {}");
    let file = project.write("bad.blasto", "fn gone() -> u32 { 1 }\nfn main() {}");
    assert_eq!(project.map(&[])["files"], 2);
    fs::write(&file, "fn main() {}\n?").unwrap();
    let scan = project.map(&[]);
    assert_eq!(scan["skipped"], json!([{"file":"bad.blasto","line":2}]));
    assert_eq!(scan["matches"].as_array().unwrap().len(), 1);
    assert_eq!(scan["matches"][0]["file"], "src/good.blasto");
    fs::write(file, "fn main() {}").unwrap();
    assert_eq!(project.map(&[])["skipped"], json!([]));
}

#[cfg(unix)]
#[test]
fn ignores_symlinks_even_when_the_path_was_previously_indexed() {
    use std::os::unix::fs::symlink;
    let project = Project::new();
    let file = project.write("old.blasto", "fn main() {}");
    project.write("ok.blasto", "fn main() {}");
    assert_eq!(project.map(&[])["files"], 2);
    let outside = project.0.join("home");
    let secret = outside.join("outside.blasto");
    fs::write(&secret, "fn main() { print(\"private-body\") }").unwrap();
    fs::remove_file(&file).unwrap();
    symlink(secret, &file).unwrap();
    symlink(outside, file.with_file_name("linked")).unwrap();
    assert_eq!(project.map(&[])["files"], 1);
    project.reject(&["--find", "main", "--file", "old.blasto", "--source"]);
    for dir in ["linked", "linked/", "linked/."] {
        project.reject(&[dir, "--find", "main", "--source"]);
    }
}

#[test]
fn project_notes_are_scoped_and_opt_in_even_on_warm_lookups() {
    let project = Project::new();
    project.write("one.blasto", "fn main() {}");
    project.write("two.blasto", "fn main() {}");
    project.reject(&["--notes"]);
    project.reject(&["--find", "main", "--file", "one.blasto", "--notes"]);
    for rule in ["Keep the label", "Keep the spacing"] {
        let notes = json!({
            "one.blasto":{"main":{"rules":[rule],"tables":{"items":["label"]},
                                 "classes":["ShopItem"],"dependencies":["catalog"]}},
            "two.blasto":{"main":{"rules":["private-body"]}}
        });
        project.write("blasto.context.json", &notes.to_string());
        project.reject(&["--find", "main", "--notes"]);
        let ordinary = project.map(&["--find", "main", "--file", "one.blasto"]);
        assert!(ordinary["matches"][0].get("notes").is_none());
        let selected = project.map(&["--find", "main", "--file", "one.blasto", "--notes"]);
        assert_eq!(selected["refreshed"], 0);
        assert_eq!(selected["matches"][0]["notes"], notes["one.blasto"]["main"]);
        assert!(!selected.to_string().contains("private-body"));
        let cache = fs::read_to_string(project.cache()).unwrap();
        assert!(!cache.contains(rule) && !cache.contains("private-body"));
    }
}

#[test]
fn plain_text_neutralizes_control_characters_but_json_preserves_source() {
    let project = Project::new();
    let source = "fn main() {\n    // \u{1b}[2J\n    print(\"hello\")\n}";
    project.write("comment.blasto", source);
    let args = ["--find", "main", "--source"];
    let report = project.map(&args);
    assert_eq!(report["matches"][0]["source"], source);
    let home = project.0.join("home");
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(project.0.join("project"))
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .arg("map")
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("print(\"hello\")"));
}
