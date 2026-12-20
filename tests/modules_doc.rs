//! Real CLI reports must identify the file that owns each declaration and use.
use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command};

struct Project(PathBuf);

impl Project {
    fn with_sources(entry: &str, program: &str, prices: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("blasto docs {} {entry}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("prices.blasto"), prices).unwrap();
        fs::write(dir.join(entry), program).unwrap();
        Self(dir)
    }

    fn new(entry: &str) -> Self {
        Self::with_sources(
            entry,
            r#"import { Order, subtotal } from "./prices.blasto";
@GET("/apples", "cents", bags <= 6)
export function apples(bags: u32): u32 {
    const order: Order = { bags };
    return subtotal(order);
}
test(apples(3) === 375);
function main(): void { console.log(apples(1)); }"#,
            "export interface Order { bags: u32; }\n\n\
             /// Price of the order in cents.\n\
             export function subtotal(order: Order): u32 { return order.bags * 125; }",
        )
    }

    fn doc(&self, args: &[&str]) -> String {
        let result = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .arg("doc")
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{args:?}: {result:?}");
        String::from_utf8(result.stdout).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn imported_declarations_and_affected_callers_use_local_lines() {
    let project = Project::new("main.blasto");
    let summary = project.doc(&["main.blasto", "--json"]);
    let api: Value = serde_json::from_str(&summary).unwrap();
    let record = &api["records"][0];
    assert_eq!(record["name"], "Order");
    assert_eq!(record["file"], "prices.blasto");
    assert_eq!(record["line"], 1);
    let functions = api["functions"].as_array().unwrap();
    let subtotal = functions.iter().find(|f| f["name"] == "subtotal").unwrap();
    assert_eq!(subtotal["description"], "Price of the order in cents.");
    assert_eq!(subtotal["file"], "prices.blasto");
    assert_eq!(subtotal["line"], 4);
    let text = project.doc(&["main.blasto"]);
    assert!(text.contains("Line 1 in `prices.blasto`"), "{text}");
    assert!(text.contains("Line 4 in `prices.blasto`"), "{text}");
    assert!(text.contains("Line 3 in `main.blasto`"), "{text}");

    let report = project.doc(&["main.blasto", "--affected", "subtotal", "--json"]);
    let affected: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(affected["file"], "prices.blasto");
    assert_eq!(affected["line"], 4);
    assert_eq!(affected["direct_callers"], json!(["apples"]));
    assert_eq!(
        affected["callers"],
        json!([
            {"name":"apples","file":"main.blasto","line":3},
            {"name":"main","file":"main.blasto","line":8}
        ])
    );
    assert_eq!(
        affected["routes"],
        json!([
            {"method":"GET","path":"/apples","handler":"apples","file":"main.blasto","line":3}
        ])
    );
    assert_eq!(
        affected["tests"],
        json!([{"number":1,"file":"main.blasto","line":7}])
    );
    let text = project.doc(&["main.blasto", "--affected", "subtotal"]);
    assert!(
        text.contains("subtotal (line 4 in `prices.blasto`)"),
        "{text}"
    );
    assert!(
        text.contains("Function apples (line 3 in `main.blasto`)"),
        "{text}"
    );
    assert!(text.contains("Test 1 (line 7 in `main.blasto`)"), "{text}");
    assert!(!text.contains("375") && !report.contains("375"));
}

#[test]
fn trailing_doc_comments_do_not_attach_to_the_next_file() {
    let project = Project::with_sources(
        "comments.blasto",
        r#"import { subtotal } from "./prices.blasto";
function main(): void { console.log(subtotal(1)); }
/// test(subtotal(1) === 999);"#,
        "/// Price in cents.\nexport function subtotal(bags: u32): u32 { return bags * 125; }",
    );
    let report = project.doc(&["comments.blasto", "--json"]);
    let api: Value = serde_json::from_str(&report).unwrap();
    let subtotal = &api["functions"][1];
    assert_eq!(subtotal["name"], "subtotal");
    assert_eq!(subtotal["description"], "Price in cents.");
    assert!(!project.doc(&["comments.blasto"]).contains("999"));
}

#[cfg(unix)]
#[test]
fn entry_path_is_quoted_in_json_and_cannot_end_the_markdown_span() {
    let entry = "name`\"\n# heading\u{1b}.blasto";
    let project = Project::new(entry);
    let summary = project.doc(&[entry, "--json"]);
    let api: Value = serde_json::from_str(&summary).unwrap();
    assert_eq!(api["functions"][0]["file"], entry);
    for text in [
        project.doc(&[entry]),
        project.doc(&[entry, "--affected", "apples"]),
    ] {
        assert!(!text.contains("\n# heading") && !text.contains('\u{1b}'));
        assert!(
            text.contains(r#"name\u{60}"\u{a}# heading\u{1b}.blasto"#),
            "{text}"
        );
    }
}
