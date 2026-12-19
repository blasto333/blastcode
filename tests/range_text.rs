//! Run both targets with cargo test --test range_text -- --include-ignored.
use serde_json::{json, Value};
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn run(source: &str, target: &[&str], status: i32) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto range text {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("range.blasto");
    fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(["test", "range.blasto", "--coverage", "--json"])
        .args(target)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(output.status.code(), Some(status), "{source}\n{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn check_ranges(target: &[&str]) {
    let source = r#"fn guest.label(name: str, n: u8) -> str { if n == 2 { "" } else { name } }
test for n in 1..=3 {
    guest.label("n, ) == \"café\" // \\\t", n) == "n, ) == \"café\" // \\\t"
}
fn main() {}"#;
    let report = run(source, target, 1);
    assert_eq!(report["tests"], 3);
    assert_eq!(report["coverage"]["calls"], json!({"guest.label": 3}));
    assert_eq!(
        report["failures"],
        json!([{
            "line": 2,
            "expr": r#"guest.label("n, ) == \"café\" // \\\t", 2)"#,
            "got": r#""""#,
            "want": r#""n, ) == \"café\" // \\\t""#
        }])
    );

    // A text built-in switches the whole file to owned strings.
    let source = r#"fn label(name: str, n: u8) -> str { text.upper(name) }
fn count(name: str, n: u8) -> u8 { if name == "" { n } else { 0 } }
test for n in 1..3 { label("tea", n) == "TEA" }
test for n in 0..2 { count("", n) == n }
fn drink(n: u8) -> str { label("tea", n) }
test for n in 0..2 { drink(n) == "TEA" }
fn main() {}"#;
    let report = run(source, target, 0);
    assert_eq!(report["tests"], 6);
    assert_eq!(
        report["coverage"]["calls"],
        json!({"label": 4, "count": 2, "drink": 2})
    );

    for body in [
        r#"label("n", 1) == "N""#,
        r#"label("bad\q", n) == "BAD""#,
        r#"label("tea", n) == "unfinished"#,
        r#"label("""tea""", n) == "TEA""#,
        r#"label("tea"[0], n) == "T""#,
        r#"label("tea", n) == "T" + "EA""#,
        r#"label(text.upper("tea"), n) == "TEA""#,
    ] {
        let bad = source.replace(r#"label("tea", n) == "TEA""#, body);
        let error = run(&bad, target, 1);
        assert_eq!(error["code"], "parse", "{body}: {error}");
    }
    for body in [r#"count(n, "1") == n"#, r#"count("", n) == "1""#] {
        let bad = source.replace(r#"count("", n) == n"#, body);
        let error = run(&bad, target, 1);
        assert_eq!(error["code"], "compile", "{body}: {error}");
        assert_eq!(error["line"], 4, "{error}");
    }

    let body = format!(r#"label("{}", n) == """#, "é".repeat(247));
    assert_eq!(body.len(), 512);
    let source = format!(
        "fn label(name: str, n: u8) -> str {{ \"\" }}\n\
         test for n in 0..256 {{ {body} }}\nfn main() {{}}"
    );
    assert_eq!(run(&source, target, 0)["tests"], 256);
    for (bad, limit) in [
        (source.replacen('é', "éx", 1), "512 bytes"),
        (source.replace("0..256", "0..257"), "256 cases"),
    ] {
        let error = run(&bad, target, 1);
        assert_eq!(error["code"], "parse", "{error}");
        assert!(
            error["message"].as_str().unwrap().contains(limit),
            "{error}"
        );
    }
}

#[test]
fn range_text_native() {
    check_ranges(&[]);
}

#[test]
#[ignore = "requires the wasm32-wasip1 target and Node.js 22+"]
fn range_text_wasi() {
    check_ranges(&["--target", "wasm32-wasip1"]);
}
