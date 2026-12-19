use serde_json::Value;
use std::fs;
use std::process::Command;

fn check(body: &str, status: i32) -> Value {
    let dir = std::env::temp_dir().join(format!("blasto loops {}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("loop.blasto");
    let source = format!("fn main() {{\n    {body}\n}}\n");
    fs::write(&path, &source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(["check", "loop.blasto", "--json"])
        .output()
        .unwrap();
    let contents = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(contents, source);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn for_errors_point_to_the_unexpected_token_and_show_working_loops() {
    for (body, line, column, expected, example) in [
        (
            "for price [4, 5] { print(price) }",
            2,
            15,
            "expected `in`",
            "for price in [4, 5] { print(price) }",
        ),
        (
            "for seat in 1..4 // three seats\n        print(seat) }",
            3,
            9,
            "expected `{`",
            "for seat in 1..4 { print(seat) }",
        ),
    ] {
        let report = check(body, 1);
        assert_eq!(report["ok"], false);
        assert_eq!(report["code"], "parse");
        assert_eq!(report["file"], "loop.blasto");
        assert_eq!(report["line"], line);
        assert_eq!(report["column"], column);
        let message = report["message"].as_str().unwrap();
        assert!(message.contains(expected), "{message}");
        assert!(message.contains(example), "{message}");
        assert_eq!(check(example, 0)["ok"], true);
    }
}
