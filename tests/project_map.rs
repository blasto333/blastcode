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
    let item = project.write(
        "src/item.blasto",
        "function tea(): u32 { return 1; }\nfunction main(): void {}",
    );
    let other = project.write("other.blasto", "function main(): void {}");
    let cold = project.map(&[]);
    assert_eq!(cold["files"], 2);
    assert_eq!(cold["refreshed"], 2);
    let warm = project.map(&["."]);
    assert_eq!(warm["refreshed"], 0);
    assert_eq!(warm["matches"], cold["matches"]);

    // Same length and timestamp, different contents.
    let stamp = fs::metadata(&item).unwrap().modified().unwrap();
    fs::write(
        &item,
        "function pie(): u32 { return 2; }\nfunction main(): void {}",
    )
    .unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&item)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    let edited = project.map(&["--find", "pie"]);
    assert_eq!(edited["refreshed"], 1);
    assert_eq!(edited["matches"][0]["file"], "src/item.blasto");
    assert_eq!(edited["matches"][0]["signature"], "function pie(): u32");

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
fn exports_agree_across_lookups_source_and_snapshots() {
    let project = Project::new();
    project.write(
        "room.blasto",
        concat!(
            "export interface Room { seats: u32; }\n",
            "@GET(\"/seats\")\n",
            "export function remaining(n:u32):u32 { return 5 - n; }\n",
            "function main(): void {}",
        ),
    );
    let cold = project.map(&[]);
    let warm = project.map(&[]);
    assert_eq!(warm["refreshed"], 0);
    assert_eq!(cold["matches"], warm["matches"]);
    project.map(&["--save"]);
    project.map(&["--check"]);
    let bytes = fs::read(project.0.join("project/blasto-map.json")).unwrap();
    let saved: Value = serde_json::from_slice(&bytes).unwrap();
    for map in [&warm, &saved] {
        assert_eq!(map["matches"][0]["exported"], true);
        assert_eq!(map["matches"][1]["exported"], true);
        assert_eq!(
            map["matches"][1]["signature"],
            "function remaining(n: u32): u32"
        );
        assert!(map["matches"][2].get("exported").is_none());
    }
    for (name, source) in [
        ("Room", "export interface Room { seats: u32; }"),
        (
            "remaining",
            "export function remaining(n: u32): u32 { return 5 - n; }",
        ),
    ] {
        let report = project.map(&["--find", name, "--source"]);
        assert_eq!(report["matches"][0]["source"], source);
    }
}

#[test]
fn cache_omits_source_and_recovers_from_corruption() {
    let project = Project::new();
    project.write(
        "tag.blasto",
        concat!(
            "/// private-comment\n",
            "function tag(s: string): string { return [s, \"private-body\"].join(\"\"); }\n",
            "test(tag(\"secret-\") === \"secret-private-body\");\n",
            "function main(): void { console.log(\"private-neighbor\"); }\n",
        ),
    );
    let cold = project.map(&["--find", "tag"]);
    let found = project.map(&["--find", "tag", "--source"]);
    assert_eq!(
        found["matches"][0]["source"],
        "function tag(s: string): string { return [s, \"private-body\"].join(\"\"); }"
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
fn a_cache_from_the_previous_grammar_cannot_supply_old_signatures() {
    let project = Project::new();
    let file = project.write("main.blasto", "function main(): void {}");
    let cold = project.map(&[]);
    let path = project.cache();
    let mut cache: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    cache["version"] = json!(1);
    fs::write(path, serde_json::to_vec(&cache).unwrap()).unwrap();
    let refreshed = project.map(&[]);
    assert_eq!(refreshed["refreshed"], 1);
    assert_eq!(refreshed["matches"], cold["matches"]);
    assert_eq!(project.map(&[])["refreshed"], 0);

    fs::write(file, "fn main() { print(1) }").unwrap();
    let report = project.map(&[]);
    assert_eq!(report["skipped"], json!([{"file":"main.blasto","line":1}]));
    assert_eq!(report["matches"], json!([]));
}

#[test]
fn only_one_exact_match_can_reveal_source() {
    let project = Project::new();
    let one = project.write(
        "one.blasto",
        "function label(): string { return \"private-body\"; }\nfunction main(): void {}",
    );
    fs::copy(&one, project.0.join("one.blasto")).unwrap();
    project.write(
        "two.blasto",
        "function label(): string { return \"second\"; }\nfunction main(): void {}",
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
        "function label(): string { return \"second\"; }"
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
            "interface Item { label: string; cost: u32; }\n",
            "function base(n: u32): u32 { return n; }\n",
            "function price(n: u32): u32 { return base(n) + base(n); }\n",
            "function pair(n: u32): u32 { return price(n); }\n",
            "@GET(\"/shop\")\n",
            "function shop(n: u32): u32 { return pair(n); }\n",
            "test(price(2) === 4);\n",
            "test(pair(3) === 6);\n",
            "test(base(4) === 4);\n",
            "function main(): void { console.log(shop(1)); }\n",
        ),
    );
    project.write(
        "other.blasto",
        concat!(
            "function price(n: u32): u32 { return n; }\n",
            "function elsewhere(): u32 { return price(4); }\n",
            "test(elsewhere() === 4);\n",
            "function main(): void {}\n",
        ),
    );
    let item = &project.map(&["--find", "Item"])["matches"][0];
    assert_eq!(item["kind"], "record");
    assert_eq!(item["line"], 1);
    assert_eq!(
        item["fields"],
        json!([{"name":"label","type":"string"},{"name":"cost","type":"u32"}])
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
    project.write("src/good.blasto", "function main(): void {}");
    let file = project.write(
        "bad.blasto",
        "function gone(): u32 { return 1; }\nfunction main(): void {}",
    );
    assert_eq!(project.map(&[])["files"], 2);
    fs::write(&file, "function main(): void {}\n?").unwrap();
    let scan = project.map(&[]);
    assert_eq!(scan["skipped"], json!([{"file":"bad.blasto","line":2}]));
    assert_eq!(scan["matches"].as_array().unwrap().len(), 1);
    assert_eq!(scan["matches"][0]["file"], "src/good.blasto");
    fs::write(file, "function main(): void {}").unwrap();
    assert_eq!(project.map(&[])["skipped"], json!([]));
}

#[cfg(unix)]
#[test]
fn ignores_symlinks_even_when_the_path_was_previously_indexed() {
    use std::os::unix::fs::symlink;
    let project = Project::new();
    let file = project.write("old.blasto", "function main(): void {}");
    project.write("ok.blasto", "function main(): void {}");
    assert_eq!(project.map(&[])["files"], 2);
    let outside = project.0.join("home");
    let secret = outside.join("outside.blasto");
    fs::write(
        &secret,
        "function main(): void { console.log(\"private-body\"); }",
    )
    .unwrap();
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
    project.write("one.blasto", "function main(): void {}");
    project.write("two.blasto", "function main(): void {}");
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
    let source = "function main(): void {\n    // \u{1b}[2J\n    console.log(\"hello\");\n}";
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
    assert!(text.contains("console.log(\"hello\");"));
}
