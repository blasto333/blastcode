//! Exercise module boundaries through the same CLI used by a project.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto modules {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("app")).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.0.join("app").join(path), text).unwrap();
    }

    fn run(&self, args: &[&str], status: i32) -> Output {
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(status), "{args:?}: {output:?}");
        output
    }

    fn run_native(&self) -> String {
        String::from_utf8(self.run(&["run", ENTRY], 0).stdout)
            .unwrap()
            .replace("\r\n", "\n")
    }

    fn error(&self, args: &[&str]) -> Value {
        let output = self.run(args, 1);
        assert!(output.stderr.is_empty(), "{output:?}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false, "{error}");
        error
    }

    fn reject(&self, main: &str) -> Value {
        self.write("main.blasto", main);
        self.error(&["check", ENTRY, "--json"])
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const ENTRY: &str = "app/main.blasto";
const MAIN: &str = r#"import { Order, subtotal } from "./prices.blasto";
import { wrapping } from "./wrap.blasto";
@GET("/total", "cents", count <= 4)
export function total(count: u32): u32 {
    const order: Order = { count, cents: 3 };
    return subtotal(order) + wrapping();
}
test(total(2) === 7);
function main(): void { console.log(total(2)); }"#;

const PRICES: &str = r#"import { cost } from "./cost.blasto";
export interface Order { count: u32; cents: u32; }
export function subtotal(order: Order): u32 { return cost(order.count, order.cents); }
function hidden(): u32 { return 123; }"#;

fn shop() -> Project {
    let project = Project::new();
    project.write("main.blasto", MAIN);
    project.write("prices.blasto", PRICES);
    project.write(
        "wrap.blasto",
        r#"import { cost } from "./cost.blasto";
export function wrapping(): u32 { return cost(1, 1); }"#,
    );
    project.write(
        "cost.blasto",
        "export function cost(n: u32, price: u32): u32 { return n * price; }",
    );
    project
}

#[test]
fn two_imports_share_one_dependency_and_use_the_entry_directory() {
    let project = shop();
    // An unrelated file in the working directory cannot change the calculation.
    fs::write(project.0.join("cost.blasto"), "bad source").unwrap();
    project.run(&["check", ENTRY], 0);
    assert_eq!(project.run_native(), "7\n");
    let output = project.run(&["test", ENTRY, "--coverage", "--json"], 0);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["tests"], 1);
    assert_eq!(report["coverage"]["calls"]["cost"], 2);
    // Changing only the leaf must be visible on the next invocation.
    project.write(
        "cost.blasto",
        "export function cost(n: u32, price: u32): u32 { return 5; }",
    );
    assert_eq!(project.run_native(), "10\n");
}

#[test]
fn only_explicitly_imported_exports_are_visible() {
    let project = shop();
    for source in [
        MAIN.replace("Order, subtotal", "Order, subtotal, hidden"),
        MAIN.replace("Order, subtotal", "Order, subtotal, absent"),
        MAIN.replace("Order, subtotal", "Order, subtotal, cost"),
        MAIN.replace("Order, subtotal", "Order, subtotal, subtotal"),
        MAIN.replace("Order, subtotal", "subtotal"),
        MAIN.replace("Order, subtotal", "subtotal")
            .replace("order: Order", "order"),
        MAIN.replace("console.log(total(2))", "console.log(hidden())"),
        MAIN.replace("test(total(2) === 7)", "test(cost(2, 3) === 6)"),
        MAIN.replace("subtotal(order)", "cost(count, 3)"),
    ] {
        assert_ne!(source, MAIN);
        project.reject(&source);
    }

    // Public helpers cannot depend on a sibling, the entry file, or a private helper.
    project.write("main.blasto", MAIN);
    for body in ["wrapping()", "total(1)", "hidden()"] {
        project.write(
            "prices.blasto",
            &PRICES.replace("cost(order.count, order.cents)", body),
        );
        project.error(&["check", ENTRY, "--json"]);
    }
}

#[test]
fn modules_cannot_inject_entry_code_or_finish_another_files_declaration() {
    let project = shop();
    for extra in [
        "function main(): void {}",
        "function log(): void { console.log(1); }",
        "test(hidden() === 123);",
        r#"@GET("/extra") function extra(): u32 { return 5; }"#,
        "function wrapping(): u32 { return 2; }",
    ] {
        project.write("prices.blasto", &format!("{PRICES}\n{extra}"));
        project.error(&["check", ENTRY, "--json"]);
    }
    project.write("prices.blasto", PRICES);
    project.reject(&format!("{MAIN}\ninterface Order {{ count: u32; }}"));
    // Concatenating these bodies would yield a well-formed program.
    project.write(
        "prices.blasto",
        "} export function price(): u32 { return 3; }",
    );
    project.reject(
        r#"import { price } from "./prices.blasto";
function main(): void { console.log(price());"#,
    );
}

#[test]
fn errors_keep_the_imported_file_and_its_own_lines() {
    let project = shop();
    for (expr, code) in [("?body", "parse"), ("false", "compile")] {
        project.write("cost.blasto", &format!(
            "// café\r\nexport function cost(n: u32, price: u32): u32 {{\r\n    return {expr};\r\n}}"
        ));
        let error = project.error(&["check", ENTRY, "--json"]);
        assert_eq!(error["code"], code, "{error}");
        assert!(
            Path::new(error["file"].as_str().unwrap()).ends_with("app/cost.blasto"),
            "{error}"
        );
        assert_eq!(error["line"], 3, "{error}");
        assert_eq!(error["column"], 12, "{error}");
        let terminal = project.run(&["check", ENTRY], 1);
        let text = String::from_utf8(terminal.stderr).unwrap();
        assert!(text.contains("cost.blasto:3:"), "{text}");
    }
}

#[test]
fn unreadable_modules_point_to_the_import_in_the_parent_file() {
    let project = shop();
    project.write("prices.blasto", &format!("// café\r\n  {PRICES}"));
    let leaf = project.0.join("app/cost.blasto");
    fs::remove_file(&leaf).unwrap();
    let check = |reason: &str| {
        let error = project.error(&["check", ENTRY, "--json"]);
        assert_eq!(error["code"], "import", "{error}");
        assert!(Path::new(error["file"].as_str().unwrap()).ends_with("app/prices.blasto"));
        assert_eq!(error["line"], 2, "{error}");
        assert_eq!(error["column"], 3, "{error}");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("cost.blasto"), "{error}");
        assert!(message.contains(reason), "{error}");
    };
    check("cannot load");
    fs::create_dir(&leaf).unwrap();
    check("regular file");
    fs::remove_dir(&leaf).unwrap();
    fs::write(&leaf, [0xff]).unwrap();
    check("UTF-8");
}

#[test]
fn cycles_and_paths_outside_the_entry_directory_are_rejected() {
    let project = shop();
    project.write(
        "cost.blasto",
        r#"import { subtotal } from "./prices.blasto";
export function cost(n: u32, price: u32): u32 { return n * price; }"#,
    );
    let cycle = project.error(&["check", ENTRY, "--json"]);
    assert_eq!(cycle["code"], "import", "{cycle}");
    assert!(
        cycle["message"].as_str().unwrap().contains("cycle"),
        "{cycle}"
    );
    assert!(Path::new(cycle["file"].as_str().unwrap()).ends_with("app/cost.blasto"));

    fs::write(
        project.0.join("outside.blasto"),
        "export function price(): u32 { return 3; }",
    )
    .unwrap();
    let entry = r#"import { price } from "../outside.blasto";
function main(): void { console.log(price()); }"#;
    assert_eq!(project.reject(entry)["code"], "import");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("..", project.0.join("app/link")).unwrap();
        assert_eq!(
            project.reject(&entry.replace("../", "./link/"))["code"],
            "import"
        );
    }
}

#[test]
fn single_file_prompts_and_repairs_cannot_capture_imports() {
    let project = Project::new();
    let main = r#"import { fee } from "./fees.blasto";
function total(n: u32): u32 { return n + fee(); }
test(total(2) === 5);
function main(): void { console.log(total(2)); }"#;
    let fees = "// private-library-marker\nexport function fee(): u32 { return 1; }";
    project.write("main.blasto", main);
    project.write("fees.blasto", fees);
    project.run(&["check", ENTRY], 0);
    for args in [
        &["doc", ENTRY, "--read-prompt", "--json"][..],
        &[
            "replay",
            ENTRY,
            "--function",
            "total",
            "--offline",
            "--json",
        ],
        &[
            "fix",
            ENTRY,
            "--function",
            "total",
            "--reply",
            "unused.json",
            "--json",
        ],
    ] {
        let error = project.error(args);
        assert!(
            matches!(error["code"].as_str(), Some("parse" | "scope" | "module")),
            "{error}"
        );
        assert!(error.get("messages").is_none());
        assert!(!error.to_string().contains("private-library-marker"));
    }
    assert_eq!(fs::read_to_string(project.0.join(ENTRY)).unwrap(), main);
    assert_eq!(
        fs::read_to_string(project.0.join("app/fees.blasto")).unwrap(),
        fees
    );
}

#[test]
fn hidden_shapes_do_not_compete_with_an_imported_interface() {
    let project = shop();
    project.write(
        "prices.blasto",
        &format!("{PRICES}\ninterface Spare {{ count: u32; cents: u32; }}"),
    );
    project.write("main.blasto", &MAIN.replace("order: Order", "order"));
    assert_eq!(project.run_native(), "7\n");
}

#[test]
fn browser_roots_must_be_declared_in_the_entry() {
    let project = shop();
    let result = project.run(
        &[
            "build",
            ENTRY,
            "--emit=browser",
            "--function",
            "wrapping",
            "-o",
            "page",
        ],
        1,
    );
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("declared in the entry file"), "{stderr}");
    assert!(!project.0.join("page").exists());
}

#[test]
fn missing_import_points_to_the_call_and_never_proposes_a_visibility_edit() {
    let project = Project::new();
    let main = r#"import { apples } from "./shop.blasto";
// Do not change "plums".
function main(): void {
    console.log("🍑 plums()"); console.log(plums());
}"#;
    let shop = "export function apples(): u32 { return 125; }\nexport function plums(): u32 { return 140; }";
    project.write("main.blasto", main);
    project.write("shop.blasto", shop);
    let error = project.error(&["check", ENTRY, "--json", "--suggest"]);
    assert_eq!(error["file"], ENTRY);
    assert_eq!(
        (error["line"].as_u64(), error["column"].as_u64()),
        (Some(4), Some(43))
    );
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("import `plums`"));
    assert!(error["hint"].as_str().unwrap().contains("named import"));
    assert!(error["docs"].as_str().unwrap().ends_with("#missing-import"));
    assert!(error.get("suggestion").is_none());
    assert_eq!(fs::read_to_string(project.0.join(ENTRY)).unwrap(), main);
    assert_eq!(
        fs::read_to_string(project.0.join("app/shop.blasto")).unwrap(),
        shop
    );
    project.write(
        "main.blasto",
        &main.replace("{ apples }", "{ apples, plums }"),
    );
    assert_eq!(project.run_native(), "🍑 plums()\n140\n");
}

#[test]
fn bad_import_names_point_to_the_name_inside_a_multiline_list() {
    let project = shop();
    let entry = MAIN.replace("Order, subtotal", "Order,\r\n   hidden, subtotal");
    let error = project.reject(&entry);
    assert_eq!(error["line"], 2, "{error}");
    assert_eq!(error["column"], 4, "{error}");
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("does not export `hidden`"));
    assert!(error["docs"].as_str().unwrap().ends_with("#missing-import"));
}

#[test]
fn object_errors_do_not_suggest_a_private_library_shape() {
    let project = Project::new();
    project.write(
        "prices.blasto",
        "interface Product { wholesale: u32; } export function one(): u32 { return 1; }",
    );
    let entry = r#"import { one } from "./prices.blasto";
function main(): void { const item = { amount: 12 }; console.log(one()); }"#;
    let error = project.reject(entry);
    assert!(!error.to_string().contains("Product"), "{error}");
    assert!(!error.to_string().contains("wholesale"), "{error}");
    let typed = project.reject(&entry.replace("item =", "item: Product ="));
    assert!(!typed.to_string().contains("wholesale"), "{typed}");
    assert!(typed["docs"].as_str().unwrap().ends_with("#missing-import"));
}

#[test]
fn typed_json_uses_only_an_imported_public_interface() {
    let project = shop();
    let entry = r#"import { Order, subtotal } from "./prices.blasto";
export function receipt(text: string): u32 {
    if (const order: Order = JSON.parse(text)) {
        return subtotal(order);
    } else { return 0; }
}
test(receipt('{"count":3,"cents":125}') === 375);
test(receipt('{"count":3,"count":4,"cents":125}') === 0);
test(receipt('{}') === 0);
function main(): void { console.log(receipt('{"count":3,"cents":125}')); }"#;
    project.write("main.blasto", entry);
    project.run(&["test", ENTRY], 0);
    assert_eq!(project.run_native(), "375\n");
    let failure = project.reject(&entry.replace("Order, subtotal", "subtotal"));
    assert_eq!(failure["line"], 3, "{failure}");
    assert!(failure["docs"]
        .as_str()
        .unwrap()
        .ends_with("#missing-import"));
}

#[test]
fn named_predicates_follow_the_same_import_rules_as_calls() {
    let project = Project::new();
    let entry = r#"import { inStock, count } from "./stock.blasto";
export function last(): u32 {
    const stock: u32[] = [1, 3, 0];
    return stock.findLast(inStock) ?? 0;
}
test(last() === 3);
function main(): void { console.log(last()); }"#;
    let library = "export function inStock(n: u32): boolean { return n > 0; }\nexport function count(n: u32): u32 { return n; }";
    project.write("stock.blasto", library);
    project.write("main.blasto", entry);
    assert_eq!(project.run_native(), "3\n");
    let missing = project.reject(&entry.replace("inStock, count", "count"));
    assert_eq!(missing["line"], 4, "{missing}");
    assert!(missing["docs"]
        .as_str()
        .unwrap()
        .ends_with("#missing-import"));
    let wrong = project.reject(&entry.replace("findLast(inStock)", "findLast(count)"));
    assert!(wrong["message"].as_str().unwrap().contains("boolean"));
    project.write("stock.blasto", library.replacen("export ", "", 1).as_str());
    let private = project.reject(entry);
    assert!(private["message"]
        .as_str()
        .unwrap()
        .contains("does not export"));
}

#[test]
fn shared_import_at_the_file_limit_does_not_consume_another_slot() {
    let project = Project::new();
    let mut main = String::new();
    for i in 1..=31 {
        main.push_str(&format!("import {{ fee{i} }} from \"./fee{i}.blasto\";\n"));
        project.write(
            &format!("fee{i}.blasto"),
            &format!("export function fee{i}(): u32 {{ return {i}; }}"),
        );
    }
    project.write(
        "fee31.blasto",
        r#"import { fee1, } from "./fee1.blasto";
export function fee31(): u32 { return fee1(); }"#,
    );
    main.push_str("function main(): void { console.log(fee31()); }");
    project.write("main.blasto", &main);
    project.run(&["check", ENTRY], 0);

    // The loader should report the limit before trying to open the missing file.
    project.write(
        "fee31.blasto",
        "\n  import { extra } from \"./extra.blasto\";",
    );
    let error = project.error(&["check", ENTRY, "--json"]);
    assert_eq!(error["message"], "a program can use at most 32 files");
    assert!(Path::new(error["file"].as_str().unwrap()).ends_with("app/fee31.blasto"));
    assert_eq!(error["line"], 2);
    assert_eq!(error["column"], 3);
}

#[test]
fn disk_file_limit_and_combined_source_limit_have_distinct_errors() {
    let project = Project::new();
    let main = r#"import { fee } from "./fee.blasto";
function main(): void { console.log(fee()); }"#;
    project.write("main.blasto", main);
    let mut fee = "export function fee(): u32 { return 1; } // café".to_owned();
    let limit = 1024 * 1024;
    fee.push_str(&" ".repeat(limit - main.len() - 1 - fee.len()));
    project.write("fee.blasto", &fee);
    project.run(&["check", ENTRY], 0);

    fee.push(' ');
    project.write("fee.blasto", &fee);
    let error = project.error(&["check", ENTRY, "--json"]);
    assert_eq!(
        error["message"],
        "an imported program can use at most 1 MiB of source"
    );

    project.write("fee.blasto", &" ".repeat(limit + 1));
    let error = project.error(&["check", ENTRY, "--json"]);
    assert_eq!(
        error["message"],
        "cannot load `fee.blasto`: expected a regular file up to 1 MiB"
    );
}

#[test]
fn nested_missing_export_uses_local_lines_after_crlf_and_utf8() {
    let project = shop();
    project.write(
        "prices.blasto",
        &PRICES.replace(
            "import { cost }",
            "// café\r\nimport { cost,\r\n    missing, }",
        ),
    );
    let error = project.error(&["check", ENTRY, "--json"]);
    assert!(Path::new(error["file"].as_str().unwrap()).ends_with("app/prices.blasto"));
    assert_eq!(error["line"], 3, "{error}");
    assert_eq!(error["column"], 5, "{error}");
    assert_eq!(
        error["message"],
        "`./cost.blasto` does not export `missing`"
    );
}

#[test]
fn invalid_bindings_fail_before_loading_a_dependency() {
    let project = Project::new();
    for (statement, reason) in [
        (
            r#"import { fee as cost } from "./fee.blasto";"#,
            "only blasto:",
        ),
        (
            r#"import * as fees from "pkg:acme/fees@v1";"#,
            "only a rust:",
        ),
        (
            "import { fee } from './fee.blasto';",
            "double-quoted relative path",
        ),
        (
            r#"import { fee, fee } from "./fee.blasto";"#,
            "duplicate import `fee`",
        ),
    ] {
        let error = project.reject(statement);
        assert!(
            error["message"].as_str().unwrap().contains(reason),
            "{error}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_linked_entry_cannot_set_the_base_for_local_imports() {
    let project = shop();
    std::os::unix::fs::symlink("main.blasto", project.0.join("app/link.blasto")).unwrap();
    let error = project.error(&["check", "app/link.blasto", "--json"]);
    assert_eq!(error["code"], "import");
    assert_eq!(error["message"], "use a regular entry file without links");
    assert!(Path::new(error["file"].as_str().unwrap()).ends_with("app/link.blasto"));
}

#[test]
fn a_wildcard_import_from_a_blasto_module_says_only_rust_accepts_it() {
    let project = Project::new();
    let error = project.reject(r#"import * as data from "blasto:json";"#);
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("only a rust: path accepts import * as name"),
        "{error}"
    );
}
