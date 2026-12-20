//! Exercise findLast through the same CLI a user or agent would run.
use serde_json::Value;
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn report(source: &str, args: &[&str], status: i32) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto find last {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("search.blasto");
    fs::write(&file, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(args)
        .args(["search.blasto", "--json"])
        .output()
        .unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), source);
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(output.status.code(), Some(status), "{source}\n{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

const SEARCH: &str = r#"interface Price { item: u32; cents: u32; }
function lookup(saved: string, item: u32): string {
    if (const rows: Price[] = JSON.parse(saved)) {
        if (const match = rows.findLast((row: Price) => { return row.item === item; })) {
            rows.remove(0);
            return JSON.stringify(match.cents);
        } else { return "missing"; }
    } else { return "invalid"; }
}
function latest(names: string[], prefix: string): string {
    if (const name = names.map(n => n.trim()).findLast(n => n.startsWith(prefix))) {
        return name;
    } else { return "unknown"; }
}
function label(html: string): string {
    const JSON = [2, 0];
    if (const ch = html.charAt(0)) {
        const price = JSON.findLast(n => n < 1) ?? 1;
        return html.escape(ch) + JSON.stringify(price);
    } else { return "empty"; }
}
function budget(steps: u32): u32 {
    for (let i = 0; i < steps; i++) {}
    return [1, 2].findLast(n => n > 0) ?? 0;
}
test(lookup('[{"item":2,"cents":100},{"item":2,"cents":0},{"item":1,"cents":500}]', 2) === "0");
test(lookup('[{"item":1,"cents":500}]', 2) === "missing");
test(lookup('[]', 2) === "missing");
test(lookup('[{"item":2,"cents":0},{"item":2}]', 2) === "invalid");
test(latest(["Zoë", " Zara ", "Ali"], "Z") === "Zara");
test(latest(["Zoë"], "A") === "unknown");
test(label("&") === "&amp;0");
test(label("") === "empty");
test([u64(18446744073709551615)].findLast(n => n > 0) ?? 0 === 18446744073709551615);
test([true, false].findLast(flag => !flag) ?? true === false);
test([1, 0].findLast(n => n === 0) ?? [9][8] === 0);
test([0, 2, 3].findLast(n => 6 / n === 3) ?? 0 === 2);
test([1, 2].filter(n => n > 2).findLast(n => n === 1) ?? 7 === 7);
test(budget(999998) === 2);
function main(): void {}"#;

fn exercise(args: &[&str]) {
    assert_eq!(report(SEARCH, args, 0)["tests"], 14);
    // A match on the first visit still reserves the full array length.
    for (source, reason) in [
        (SEARCH.replace("999998", "999999"), "loop limit exceeded"),
        // A checked failure in a visited item must never select the fallback.
        (SEARCH.replace("[0, 2, 3]", "[2, 0, 3]"), "divide by zero"),
    ] {
        let error = report(&source, args, 1);
        assert_eq!(error["code"], "runtime", "{error}");
        assert!(
            error["message"].as_str().unwrap().contains(reason),
            "{error}"
        );
    }
}

#[test]
fn native() {
    exercise(&["test"]);
}

#[test]
#[ignore = "requires the wasm32-wasip1 Rust target and Node.js 22+"]
fn wasi() {
    exercise(&["test", "--target", "wasm32-wasip1"]);
}

#[test]
fn optional_chaining_points_to_the_operator_and_leaves_the_missing_case_open() {
    for method in ["find", "findLast"] {
        let search = format!(r#"prices.{method}(row => row.item === "🍵?.cents")"#);
        let line = format!(r#"    return {search}?.cents.toString() ?? "No price";"#);
        let source = format!(
            r#"interface Price {{ item: string; cents: u32; }}
function quote(prices: Price[]): string {{
    // ?.cents in a comment
{line}
}}
test(quote([{{ item: "🍵?.cents", cents: 0 }}]) === "0");
test(quote([{{ item: "Coffee", cents: 20 }}]) === "No price");
function main(): void {{}}"#
        );
        let error = report(&source, &["check", "--suggest"], 1);
        assert_eq!(error["code"], "parse", "{error}");
        assert_eq!(error["file"], "search.blasto", "{error}");
        assert_eq!(error["line"], 4, "{error}");
        let before = line.rsplit_once("?.").unwrap().0;
        assert_eq!(error["column"], before.chars().count() + 1, "{error}");
        let message = error["message"].as_str().unwrap();
        assert!(
            message.contains("?.") && message.contains(&format!(".{method}()")),
            "{error}"
        );
        let hint = error["hint"].as_str().unwrap();
        assert!(
            hint.contains("if (const") && hint.contains("else") && !hint.contains("??"),
            "{error}"
        );
        assert!(error["docs"].as_str().unwrap().ends_with("#missing-match"));
        assert!(error.get("suggestion").is_none(), "{error}");

        let guarded = format!(
            r#"    if (const price = {search}) {{ return price.cents.toString(); }}
    else {{ return "No price"; }}"#
        );
        let fixed = source.replace(&line, &guarded);
        assert_eq!(report(&fixed, &["test"], 0)["tests"], 2);
    }
}

#[test]
fn reject_implicit_missing_values_and_incompatible_types() {
    let source = |expression: &str| {
        format!(
            "function main(): void {{
    const rows = [1, 2];
    const value = {expression};
}}"
        )
    };
    let error = report(&source("rows.findLast(n => n > 2)"), &["check"], 1);
    assert_eq!(error["code"], "parse", "{error}");
    assert_eq!(error["line"], 3, "{error}");
    assert_eq!(error["column"], 24, "{error}");
    assert!(error["message"].as_str().unwrap().contains("??"), "{error}");
    assert!(
        error["docs"].as_str().unwrap().ends_with("#missing-match"),
        "{error}"
    );

    for expression in [
        "rows.findLast(n => n + 1) ?? 0",
        "rows.findLast(n => n > 2) ?? false",
        "rows.findLast((n, i) => n === i) ?? 0",
        "rows.findLast(n => { n++; return true; }) ?? 0",
    ] {
        let error = report(&source(expression), &["check"], 1);
        assert_eq!(error["line"], 3, "{expression}: {error}");
        assert!(
            matches!(error["code"].as_str(), Some("compile" | "parse")),
            "{expression}: {error}"
        );
    }
}
