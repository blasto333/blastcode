//! Run both targets with cargo test --test named_callbacks -- --include-ignored.
use serde_json::{json, Value};
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn report(source: &str, command: &str, args: &[&str], status: i32) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto callbacks {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("shop.blasto");
    fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args([command, "shop.blasto", "--json"])
        .args(args)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(output.status.code(), Some(status), "{source}\n{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

const SHOP: &str = r#"interface Snack { name: string; price: u32; }
function total(prices: u32[]): u32 {
    if (prices.length === 0) { const add = 0; return add; }
    return prices.filter(isAffordable).reduce(add, 0);
}
function receipt(): string {
    const menu: Snack[] = [{ name: "Tea", price: 2 }, { name: "Pie", price: 3 }];
    const names = menu.map(shop.label).join(", ");
    return `${names}: ${menu.reduce(addPrice, 0)}`;
}
function isAffordable(price: u32): boolean { return price <= 5; }
function add(sum: u32, price: u32): u32 { return sum + price; }
function shop.label(snack: Snack): string { return snack.name; }
function addPrice(sum: u32, snack: Snack): u32 { return sum + snack.price; }
test(total([2, 8, 3]) === 5);
test(receipt() === "Tea, Pie: 5");
test([8, 4, 1].some(isAffordable) === true);
test([4, 8, 1].every(isAffordable) === false);
test([8, 0, 1].find(isAffordable) ?? 9 === 0);
test([8].find(isAffordable) ?? 9 === 9);
function main(): void { console.log(receipt()); }"#;

fn check_calls(args: &[&str]) {
    let result = report(SHOP, "test", args, 0);
    assert_eq!(result["tests"], 6);
    // isAffordable runs 3 times in filter, 2 in some, 2 in every and 2 + 1 in find.
    assert_eq!(
        result["coverage"]["calls"],
        json!({"total": 1, "receipt": 1, "isAffordable": 10,
               "add": 2, "shop.label": 2, "addPrice": 2})
    );
}

#[test]
fn named_calls_native() {
    check_calls(&["--coverage"]);
}

#[test]
#[ignore = "requires the wasm32-wasip1 Rust target and Node.js 22+"]
fn named_calls_wasi() {
    check_calls(&["--coverage", "--target", "wasm32-wasip1"]);
}

#[test]
fn affected_follows_named_callbacks_in_helpers_and_tests() {
    let impact = |name| report(SHOP, "doc", &["--affected", name], 0);
    let labels = impact("shop.label");
    assert_eq!(labels["direct_callers"], json!(["receipt"]));
    assert_eq!(labels["tests"][0]["number"], 2);
    let prices = impact("isAffordable");
    assert_eq!(prices["direct_callers"], json!(["total"]));
    let tests: Vec<_> = prices["tests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|test| test["number"].as_u64().unwrap())
        .collect();
    assert_eq!(tests, [1, 3, 4, 5, 6]);
}

#[test]
fn helper_names_are_not_values_and_item_types_still_have_to_match() {
    for value in ["double", r#"["Tea"].map(double)"#] {
        let source = format!(
            "function double(n: u32): u32 {{ return n * 2; }}\n\
             function main(): void {{\n    const result = {value};\n}}"
        );
        let error = report(&source, "check", &[], 1);
        assert_eq!(error["code"], "compile", "{value}: {error}");
        assert_eq!(error["line"], 3, "{value}: {error}");
    }
}

#[test]
fn bad_references_point_at_the_callback_even_for_forward_declarations() {
    for (statement, hint) in [
        ("prices.map(^missing)", "unknown function"),
        ("prices.map(^show)", "void"),
        ("prices.map(^add)", "one parameter"),
        ("prices.map(^count)", "one item at a time"),
        ("prices.reduce(^double, 0)", "two parameters"),
        ("prices.filter(^double)", "boolean"),
        ("prices.map(^Math.abs)", "arrow"),
        ("prices.map(^double(1))", "without calling"),
        ("prices.map(double => prices.some(^double))", "local value"),
        ("prices.map(^shop.label)", "local value"),
    ] {
        let line = format!("    const result = {statement};");
        let column = line.find('^').unwrap() + 1;
        let source = format!(
            "function main(shop: string): void {{\n    const prices: u32[] = [3, 5];\n{}\n}}\n\
             function double(n: u32): u32 {{ return n * 2; }}\n\
             function count(ns: u32[]): u32 {{ return ns.length; }}\n\
             function add(a: u32, b: u32): u32 {{ return a + b; }}\n\
             function show(n: u32): void {{ console.log(n); }}\n\
             function shop.label(n: u32): string {{ return n.toString(); }}",
            line.replace('^', "")
        );
        let error = report(&source, "check", &[], 1);
        assert_eq!(error["code"], "parse", "{statement}: {error}");
        assert_eq!(error["line"], 3, "{statement}: {error}");
        assert_eq!(error["column"], column, "{statement}: {error}");
        assert!(
            error["message"].as_str().unwrap().contains(hint),
            "{statement}: {error}"
        );
    }
}
