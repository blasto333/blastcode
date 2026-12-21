//! Exercise parallelMap through the native CLI. No cross toolchain or server is required.
use serde_json::Value;
use std::fs;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn invoke(source: &str, command: &str, args: &[&str], status: i32) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto parallel map {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("items.blasto");
    fs::write(&file, source).unwrap();
    let mut cli = Command::new(env!("CARGO_BIN_EXE_blasto"));
    cli.current_dir(&dir)
        .args([command, "items.blasto"])
        .args(args);
    if command == "build" {
        // Target rejection must precede rustc, Cargo and any bundle generation.
        cli.env("PATH", &dir).args(["-o", "artifact"]);
    }
    let output = cli.output().unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(
        output.status.code(),
        Some(status),
        "{source}\n{command} {args:?}: {output:?}"
    );
    output
}

fn report(source: &str, command: &str, args: &[&str], status: i32) -> Value {
    let output = invoke(source, command, &[args, &["--json"]].concat(), status);
    serde_json::from_slice(&output.stdout).unwrap()
}

const ITEMS: &str = r##"interface Item { name: string; price: u32; }
function labels(prefix: string): string {
    const items: Item[] = [{ name: "Tea", price: 4 }, { name: "Pie", price: 1 }, { name: "Tea", price: 2 }];
    const sale = items.parallelMap(discount, 2);
    return sale.parallelMap(item => prefix + item.name + item.price.toString(), 8).join(", ");
}
function discount(item: Item): Item { return { name: item.name, price: item.price - 1 }; }
function double(n: u32): u32 { return n * 2; }
function divide(n: u32): u32 { return 10 / n; }
test(labels("+") === "+Tea3, +Pie0, +Tea1");
test([3, 0, 2, 1, 4].parallelMap(double, 2).map(n => n.toString()).join(",") === "6,0,4,2,8");
test([1, 2].filter(n => n > 2).parallelMap(divide, 2).length === 0);
test(true || [0, 0].parallelMap(divide, 2).length > 0 === true);
function main(): void {
    const values: u32[] = [3, 0, 2, 1, 4];
    console.log(JSON.stringify(values.parallelMap(n => n * 2, 2)));
    console.log(JSON.stringify(values.map(double)));
    console.log(labels("#"));
}"##;

#[test]
fn native_preserves_order_and_supports_record_results_and_captures() {
    let output = invoke(ITEMS, "run", &[], 0);
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        "[6,0,4,2,8]\n[6,0,4,2,8]\n#Tea3, #Pie0, #Tea1\n"
    );
}

#[test]
fn native_tests_count_each_call_and_skip_empty_or_unvisited_inputs() {
    let result = report(ITEMS, "test", &["--coverage"], 0);
    assert_eq!(result["tests"], 4);
    let calls = &result["coverage"]["calls"];
    assert_eq!(calls["discount"], 3);
    assert_eq!(calls["double"], 5);
    assert_eq!(calls["divide"], 0);
}

#[test]
fn requires_a_pure_callback_and_a_bounded_literal_worker_count() {
    for call in [
        "parallelMap(double)",
        "parallelMap(double, 0)",
        "parallelMap(double, 1)",
        "parallelMap(double, 9)",
        "parallelMap(double, 20)",
        "parallelMap(n => n * 2, workers)",
        "parallelMap(n => n * 2, 2 + 1)",
        "parallelMap(double, 2, 3)",
        "parallelMap(show, 2)",
        "map(double, 2)",
    ] {
        let source = format!(
            "function main(): void {{\n    const workers = 2;\n    const result = [2, 3].{call};\n}}\n\
             function double(n: u32): u32 {{ return n * 2; }}\n\
             function show(n: u32): void {{ console.log(n); }}"
        );
        let error = report(&source, "check", &[], 1);
        assert_eq!(error["code"], "parse", "{call}: {error}");
        assert_eq!(error["line"], 3, "{call}: {error}");
        if call == "parallelMap(show, 2)" {
            assert!(
                error["message"].as_str().unwrap().contains("void"),
                "{error}"
            );
        }
    }
}

fn runtime_error(source: &str, args: &[&str], reason: &str) {
    let error = report(source, "test", args, 1);
    assert_eq!(error["code"], "runtime", "{error}");
    assert!(
        error["message"].as_str().unwrap().contains(reason),
        "{error}"
    );
}

#[test]
fn workers_propagate_checked_overflow_in_release() {
    let source = "function double(n: u8): u8 { return n * 2; }
test([u8(1), u8(128)].parallelMap(double, 2).length === 2);
function main(): void {}";
    runtime_error(source, &["--release"], "overflow");
}

#[test]
fn rejects_nested_workers_even_through_a_helper() {
    let source = "function nested(n: u32): u32 {
    if (n === 0) { return 0; }
    return [n, n].parallelMap(x => x, 2).length;
}
test([0, 1].parallelMap(nested, 2).length === 2);
function main(): void {}";
    runtime_error(source, &[], "nested parallel");
}

#[test]
fn one_loop_budget_covers_caller_and_workers_and_resets_between_tests() {
    // The two items and their unequal amounts of work use exactly one million iterations.
    let source = "function count(steps: u32): u32 {
    for (let i = 0; i < steps; i++) {}
    return steps;
}
function work(extra: u32): u32 {
    for (let i = 0; i < extra; i++) {}
    return [600000, 399998].parallelMap(count, 2).length;
}
test(work(0) === 2);
test(work(0) === 2);
function main(): void {}";
    assert_eq!(report(source, "test", &[], 0)["tests"], 2);
    runtime_error(
        &source.replacen("work(0)", "work(1)", 1),
        &[],
        "loop limit exceeded",
    );
}

#[test]
fn checks_the_total_text_size_when_combining_worker_results() {
    // Each result fits by itself. Together they exceed the list limit by two bytes.
    let source = r#"function grow(start: string): string {
    let part = start;
    for (let i = 0; i < 19; i++) { part = part + part; }
    return part + "!";
}
test(["a", "b"].parallelMap(grow, 2).length === 2);
function main(): void {}"#;
    runtime_error(source, &[], "list text limit exceeded");
}

#[test]
fn unsupported_builds_explain_the_native_requirement_before_starting_tools() {
    let source = r#"@GET("/")
function price(): u32 { return [2, 3].parallelMap(n => n * 2, 2)[0]; }
function main(): void { console.log(price()); }"#;
    for args in [
        &["--target", "wasm32-wasip1"][..],
        &["--target", "x86_64-unknown-linux-gnu"],
        &["--emit=server"],
        &["--emit=browser", "--function", "price"],
        &["--emit=cgi"],
        &["--emit=worker"],
    ] {
        let output = invoke(source, "build", args, 1);
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains("parallelMap") && message.contains("native"),
            "{args:?}: {message}"
        );
    }
}

#[test]
fn dotted_helpers_still_accept_values_when_the_namespace_shares_a_local_name() {
    let source = r#"function main(): void {
    const list = [1, 2];
    const price = 3;
    console.log(list.parallelMap(2, 5), list.parallelMap(price, 2));
    console.log(list.parallelMap((price: u32) => price * 2, 2)[1]);
}
function list.parallelMap(n: u32, m: u32): u32 { return n + m; }"#;
    let output = invoke(source, "run", &[], 0);
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["75", "4"]
    );
}

#[allow(dead_code)]
mod runtime {
    include!("../src/lists.rs.template");
    include!("../src/parallel.rs.template");

    #[test]
    fn workers_overlap_and_share_a_launch_limit_that_resets() {
        use std::sync::{Condvar, Mutex};
        use std::time::Duration;
        // Time out if an implementation processes both items serially.
        let arrived = Mutex::new(Vec::new());
        let ready = Condvar::new();
        BLASTO_WORKERS_LEFT.set(Some(2));
        let result = blasto_parallel_map(
            &[7, 3],
            |n| {
                let mut ids = arrived.lock().unwrap();
                ids.push(std::thread::current().id());
                ready.notify_all();
                let (ids, _) = ready
                    .wait_timeout_while(ids, Duration::from_secs(5), |ids| ids.len() < 2)
                    .unwrap();
                assert_eq!(ids.len(), 2);
                assert_ne!(ids[0], ids[1]);
                n
            },
            2,
        );
        assert_eq!(&result[..], &[7, 3]);
        assert_eq!(BLASTO_WORKERS_LEFT.get(), Some(0));
        assert!(std::panic::catch_unwind(|| blasto_parallel_map(&[1], |n| n, 2)).is_err());
        BLASTO_REMAINING.set(BLASTO_LIMIT);
        assert_eq!(BLASTO_WORKERS_LEFT.get(), Some(1024));
    }
}
