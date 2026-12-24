#[path = "support/program.rs"]
mod program;
use program::Work;
use serde_json::Value;

#[test]
fn local_hints_point_to_the_problem() {
    for (source, line, column, hint, section) in [
        ("import { get } from \"blasto:http\";\nfunction main(): void { console.log(get()); }", 2, 41, "each required parameter", "argument-count"),
        ("function main(): {}", 1, 18, ": void", "missing-result-type"),
        ("function main() {}", 1, 17, ": void", "missing-result-type"),
        ("function main(): void {\n", 2, 1, "Close inner blocks", "missing-brace"),
        ("function main(): void { console.log(1) }", 1, 40, "Add `;`", "missing-semicolon"),
        ("import {get} from \"blasto:http\";\nimport {get} from \"blasto:redis\";", 2, 9, "only once", "import-conflict"),
        ("import {get} from \"blasto:http\";\nfunction get(): void {}", 2, 10, "Rename", "import-conflict"),
        ("function main(): void { console.log(html.template(\"{% if ok %}\")); }", 1, 51, "{% endif %}", "template-tags"),
        ("function main(): void { console.log(html.template(\"{{ name\")); }", 1, 51, "{{ name }}", "template-tags"),
        ("function main(): void { console.log(Math.max(1)); }", 1, 37, "each required parameter", "argument-count"),
        ("function n(a: u32): u32 { return a; }\nfunction main(): void { console.log(n()); }", 2, 37, "each required parameter", "argument-count"),
        ("function n(a: u32): u32 { return a; }\nfunction main(): void { console.log(n(\"x\")); }", 2, 39, "expected type", "type-mismatch"),
    ] {
        let output = Work::new(source).command(&["check", "main.blasto", "--json"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["line"], line, "{report}");
        assert_eq!(report["column"], column, "{report}");
        assert!(report["hint"].as_str().is_some_and(|s| s.contains(hint)), "{report}");
        assert!(report["docs"].as_str().is_some_and(|s| s.ends_with(&format!("#{section}"))), "{report}");
    }
}

#[test]
fn unsupported_target_points_to_call() {
    let work = Work::new(
        r#"import { readText } from "blasto:fs";
@GET("/hello", "message")
function hello(): string { return readText("x"); }
function main(): void {}"#,
    );
    for args in [
        &["--target", "wasm32-wasip1"][..],
        &["--emit=worker", "--expect-get", "/hello"],
    ] {
        let output = work.command(&[&["build", "main.blasto"][..], args].concat());
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("main.blasto:3:35: target: `blasto:fs`"),
            "{error}"
        );
        assert!(error.contains("Hint: Move the module call"), "{error}");
    }
}
