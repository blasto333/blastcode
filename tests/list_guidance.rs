//! Check list update diagnostics through the public JSON interface.
use serde_json::{json, Value};
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn check(source: &str, status: i32) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto lists {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("basket.blasto");
    fs::write(&file, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(["check", "basket.blasto", "--json"])
        .output()
        .unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(output.status.code(), Some(status), "{source}: {output:?}");
    assert!(output.stderr.is_empty(), "{source}: {output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn wrong_arguments_show_the_list_operation_in_statements_and_guards() {
    // The caret marks the expected error column.
    for (call, usage) in [
        ("push(^)", "basket.push(value)"),
        ("push(1^, 2)", "basket.push(value)"),
        ("set(^)", "basket.set(index, value)"),
        ("set(^, 1)", "basket.set(index, value)"),
        ("set(0^)", "basket.set(index, value)"),
        ("set(0 ^1)", "basket.set(index, value)"),
        ("set(0, ^)", "basket.set(index, value)"),
        ("set(0, 1^, 2)", "basket.set(index, value)"),
        ("remove(^)", "basket.remove(index)"),
        ("remove(0^, 1)", "basket.remove(index)"),
    ] {
        let guard = format!("try{}{}", call[..1].to_ascii_uppercase(), &call[1..]);
        let guarded_usage = usage
            .replace("basket.push", "basket.tryPush")
            .replace("basket.set", "basket.trySet")
            .replace("basket.remove", "basket.tryRemove");
        for (statement, usage) in [
            (format!("    basket.{call};"), usage),
            (
                format!("    if (basket.{guard}) {{}} else {{}}"),
                guarded_usage.as_str(),
            ),
        ] {
            let column = statement.find('^').unwrap() + 1;
            let statement = statement.replace('^', "");
            let source =
                format!("function main(): void {{\n    let basket: u32[] = [];\n{statement}\n}}");
            let error = check(&source, 1);
            assert_eq!(error["ok"], false, "{statement}: {error}");
            assert_eq!(error["code"], "parse", "{statement}: {error}");
            assert_eq!(error["line"], 3, "{statement}: {error}");
            assert_eq!(error["column"], column, "{statement}: {error}");
            assert!(
                error["message"].as_str().unwrap().contains(usage),
                "{statement}: {error}"
            );
        }
    }
}

#[test]
fn errors_inside_an_argument_keep_their_own_guidance() {
    let error = check(
        "function main(): void { let basket: u32[] = []; basket.set(0, ?body); }",
        1,
    );
    assert_eq!(error["message"], "unresolved expression hole");
    assert!(error["docs"]
        .as_str()
        .unwrap()
        .ends_with("#missing-expression"));
}

#[test]
fn guarded_updates_and_namespaced_helpers_can_share_names() {
    let source = r#"function basket.push(): u32 { return 1; }
function basket.set(n: u32): u32 { return n; }
function basket.remove(a: u32, b: u32): u32 { return a + b; }
function total(): u32 {
    let basket: u32[] = [];
    if (basket.tryPush(basket.push())) {} else {}
    if (basket.trySet(0, basket.set(2))) {} else {}
    if (basket.tryRemove(0)) {} else {}
    return basket.remove(basket.push(), basket.set(2));
}
function main(): void { console.log(total()); }"#;
    assert_eq!(check(source, 0), json!({"ok": true}));
}
