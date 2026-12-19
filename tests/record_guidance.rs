//! Constructor guidance should work before a declaration and never edit the file.
use serde_json::{json, Value};
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn check(source: &str, valid: bool) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto records {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("menu.blasto");
    fs::write(&path, source).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    let output = run(&["check", "menu.blasto", "--json"]);
    let terminal = (!valid).then(|| run(&["check", "menu.blasto"]));
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();

    assert!(output.stderr.is_empty(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    if let Some(terminal) = terminal {
        assert_eq!(output.status.code(), Some(1), "{report}");
        assert_eq!(report["code"], "parse");
        assert_eq!(terminal.status.code(), Some(1));
        assert!(terminal.stdout.is_empty());
        let text = String::from_utf8(terminal.stderr).unwrap();
        assert!(text.contains(report["message"].as_str().unwrap()), "{text}");
    } else {
        assert!(output.status.success(), "{report}");
        assert_eq!(report, json!({"ok": true}));
    }
    report
}

#[test]
fn missing_values_have_a_working_example_in_declaration_order() {
    let source = "fn main() { let tea = Product(id: 4\n); }\nrecord Product { name: str, id: u8, sale: bool, price: i32 }";
    let error = check(source, false);
    assert_eq!(error["line"], 2);
    assert_eq!(error["column"], 1);
    let example = r#", name: "", sale: false, price: 0"#;
    assert!(error["message"].as_str().unwrap().contains(example));
    check(&source.replace("id: 4", &format!("id: 4{example}")), true);

    let one = check(
        &source.replace("id: 4", "price: 3, id: 4, sale: true"),
        false,
    );
    assert!(one["message"]
        .as_str()
        .unwrap()
        .contains("missing field `name` in `Product`"));
}

#[test]
fn duplicate_points_at_the_repeated_name_and_leaves_out_values() {
    let source = r#"record Item { name: str }
fn main() {
    let tea = Item(name: "Tea",
        name // private comment
        : "private value");
}"#;
    let error = check(source, false);
    assert_eq!(error["line"], 4);
    assert_eq!(error["column"], 9);
    assert_eq!(
        error["message"],
        "duplicate field `name` in `Item`. Remove the repeated field and its value."
    );
    assert!(!error.to_string().contains("private"));
}

#[test]
fn typo_points_at_the_name_and_suggests_one_unused_spelling() {
    for typo in ["prcie", "prce", "pricee", "prize", "PRICE"] {
        let source = format!("fn main() {{ let tea = Item(\n    {typo} // private\n    : 4); }}\nrecord Item {{ price: u32 }}");
        let error = check(&source, false);
        assert_eq!(error["line"], 2);
        assert_eq!(error["column"], 5);
        assert_eq!(
            error["message"],
            format!("unknown field `{typo}` in `Item`. Did you mean `price`?")
        );
        assert!(error["docs"].as_str().unwrap().ends_with("#unknown-field"));
        assert!(!error["hint"].as_str().unwrap().contains(typo));
        assert!(!error.to_string().contains("private"));
    }
}

#[test]
fn no_guess_for_ties_unrelated_names_or_fields_used_before_or_after() {
    for fields in [
        "cot: 1",
        "size: 1",
        "cat: 1, cut: 2, cot: 3",
        "cot: 1, cut: 2, cat: 3",
    ] {
        let source = format!(
            "record Pair {{ cut: u8, cat: u8 }} fn main() {{ let pair = Pair({fields}); }}"
        );
        let error = check(&source, false);
        let message = error["message"].as_str().unwrap();
        assert!(!message.contains("Did you mean"), "{message}");
        assert!(message.contains("`cut`, `cat`"), "{message}");
    }
}

#[test]
fn a_later_field_can_narrow_the_choice_to_one_spelling() {
    let source = r#"fn main() {
    let seats = [Row(end: 4, stat: 1, state: true)];
}
record Row { start: u32, state: bool, end: u32 }"#;
    let error = check(source, false);
    assert_eq!(
        error["message"],
        "unknown field `stat` in `Row`. Did you mean `start`?"
    );
    check(&source.replace("stat:", "start:"), true);
}
