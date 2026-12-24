//! Exercise Rust blocks, crates and prebuilt libraries through the CLI. No
//! test opens a connection or needs a crate from the internet.
use serde_json::Value;
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const CAFE: &str = r##"rust {
    use std::collections::BTreeMap;

    // A closing brace in a comment does not count: }
    fn count_words(text: &str) -> BTreeMap<String, u32> {
        let mut counts = BTreeMap::new();
        for word in text.split_whitespace() {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
        counts
    }
}

interface Drink { name: string; price: u32; }

function shout(name: string): string {
    return rust(string) {
        let mark = '}';
        let note = r#"{"quote"}"#;
        assert_eq!((mark, note.len()), ('}', 9));
        name.to_uppercase()
    };
}

function repeated(order: string): u32 {
    let most: u32 = 0;
    most = rust(u32) { count_words(&order).values().copied().max().unwrap_or(0) };
    return most;
}

function total(prices: u32[]): u32 {
    const sum = rust { prices.iter().sum::<u32>() };
    return sum + 1;
}

function label(drink: Drink): string {
    const price = drink.price;
    return drink.name + rust(string) { format!(": {{{price}}}") };
}

test(shout("tea") === "TEA");
test(repeated("tea Tea cake") === 2);
test(total([2, 3]) === 6);
test(label({ name: "Tea", price: 3 }) === "Tea: {3}");

function main(): void {
    const names: string[] = ["tea", "cake"];
    rust {
        for name in names {
            println!("{name}");
        }
    }
    for (const name of names) {
        rust { println!("{}", name.len()); };
    }
    console.log(shout("done"));
}
"##;

const SLUG: &str = r#"import { slugify } from "rust:slug@0.1";
import * as json from "rust:serde_json@1?features=preserve_order";

@GET("/page")
function page(): string { return slugify("Hot Tea"); }

function main(): void { console.log(page()); }
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto rust {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("cafe.blasto"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn error(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(!output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rust_and_blasto_check_test_and_run_together_offline() {
    for source in [CAFE.to_owned(), CAFE.replace('\n', "\r\n")] {
        let work = Work::new(&source);
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{check:?}");
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{tests:?}");
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        assert_eq!(report["tests"], 4);
        let run = work.run(&["run", "cafe.blasto"]);
        assert!(run.status.success(), "{run:?}");
        let text = String::from_utf8(run.stdout).unwrap();
        assert_eq!(text.replace("\r\n", "\n"), "tea\ncake\n3\n4\nDONE\n");
        assert!(!work.0.join("target").exists());
    }
}

#[test]
fn generated_rust_keeps_the_block_and_forbids_unsafe_code() {
    let work = Work::new(CAFE);
    let build = work.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
    assert!(build.status.success(), "{build:?}");
    let rust = fs::read_to_string(work.0.join("cafe.rs")).unwrap();
    assert!(rust.starts_with("#![forbid(unsafe_code)]"));
    assert!(rust.contains("    fn count_words(text: &str) -> BTreeMap<String, u32> {"));
    assert!(!rust.contains('\0'));
}

#[test]
fn a_rust_error_points_to_its_line_and_column() {
    let work =
        Work::new("function main(): void {\n    rust {\n        let n: u32 = \"tea\";\n    }\n}\n");
    let error = work.error(&["check", "cafe.blasto", "--json"]);
    assert_eq!(error["line"], 3, "{error}");
    assert_eq!(error["column"], 22, "{error}");

    let work = Work::new("function main(): void {\n    rust { unsafe {} }\n}\n");
    let error = work.error(&["check", "cafe.blasto", "--json"]);
    assert_eq!(error["line"], 2, "{error}");
    assert!(error["message"].as_str().unwrap().contains("must be safe"));
}

#[test]
fn a_block_must_give_the_type_it_promises() {
    let work = Work::new("function main(): void {\n    const n = rust(u32) { true };\n}\n");
    let error = work.error(&["check", "cafe.blasto", "--json"]);
    assert_eq!(error["line"], 2, "{error}");
}

#[test]
fn a_crate_appears_in_the_generated_rust_without_a_download() {
    let work = Work::new(SLUG);
    let build = work.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
    assert!(build.status.success(), "{build:?}");
    let rust = fs::read_to_string(work.0.join("cafe.rs")).unwrap();
    for part in [
        "use ::slug::slugify;",
        "use ::serde_json as json;",
        "// Cargo.toml: slug = \"0.1\"",
        "// Cargo.toml: serde_json = { version = \"1\", features = [\"preserve_order\"] }",
    ] {
        assert!(rust.contains(part), "{part}");
    }
}

const WORKER_PURE: &str = r#"@GET("/")
function hello(): string {
    return rust(string) {
        let drinks = ["tea", "cake"];
        drinks.join(" and ")
    };
}

function main(): void { console.log(hello()); }
"#;

#[test]
fn worker_builds_keep_pure_rust_blocks_and_reject_host_apis() {
    let allowed = Work::new(WORKER_PURE);
    let output = allowed.run(&["build", "cafe.blasto", "--emit=worker", "-o", "pure-worker"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("Rust block") && !stderr.contains("`std::"),
        "{stderr}"
    );

    for (body, api) in [
        ("let _ = std::fs::read(\"menu.txt\");", "std::fs"),
        (
            "let _ = std::net::TcpListener::bind(\"127.0.0.1:0\");",
            "std::net",
        ),
        (
            "let _ = std::process::Command::new(\"ls\");",
            "std::process",
        ),
        ("std::thread::spawn(|| {});", "std::thread"),
        (
            "let _ = std::os::unix::fs::symlink(\"a\", \"b\");",
            "std::os",
        ),
    ] {
        let source = format!(
            "@GET(\"/\")\nfunction hello(): string {{ return \"hi\"; }}\n\
             function main(): void {{\n    rust {{\n        {body}\n    }}\n}}\n"
        );
        let work = Work::new(&source);
        let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "cafe-worker"]);
        assert_eq!(output.status.code(), Some(1), "{body}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(api), "{stderr}");
        assert!(stderr.contains("Cloudflare Workers"), "{stderr}");
        assert!(!work.0.join("cafe-worker").exists());
    }
}

#[test]
fn unsupported_builds_explain_where_crates_work() {
    let work = Work::new(SLUG);
    for (args, place) in [
        (&["--emit=cgi"][..], "CGI builds"),
        (&["--emit=asm"][..], "assembly listings"),
        (&["--target", "wasm32-wasip1"][..], "builds with --target"),
    ] {
        let args = [&["build", "cafe.blasto", "-o", "cafe.out"][..], args].concat();
        let output = work.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(place), "{stderr}");
        assert!(stderr.contains("`rust:slug`"), "{stderr}");
        assert!(!work.0.join("cafe.out").exists());
    }
}

#[test]
fn an_unsafe_import_path_stops_before_cargo() {
    for path in [
        "rust:slug@1 # note",
        "rust:slug\n[patch.crates-io]",
        "rust:../slug",
    ] {
        let source = format!("import {{ a }} from \"{path}\";\nfunction main(): void {{}}\n");
        let error = Work::new(&source).error(&["check", "cafe.blasto", "--json"]);
        assert_eq!(error["code"], "parse", "{error}");
        assert_eq!(error["line"], 1, "{error}");
    }
}

#[test]
fn a_missing_library_names_the_file_to_add() {
    let work = Work::new(
        "import { total } from \"rust:dylib:prices\";\nfunction main(): void { total(); }\n",
    );
    let file = format!("{DLL_PREFIX}prices{DLL_SUFFIX}");
    let error = work.error(&["check", "cafe.blasto", "--json"]);
    assert_eq!(error["line"], 1, "{error}");
    let message = error["message"].as_str().unwrap();
    assert!(message.contains(&file), "{message}");
    assert!(message.contains("--link-rust-dylib"), "{message}");

    let path = format!("missing/{file}");
    let args = ["check", "cafe.blasto", "--json", "--link-rust-dylib", &path];
    let error = work.error(&args);
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("find the Rust library"), "{message}");
}

// Needs only rustc, like every native Blasto build.
#[cfg(target_os = "linux")]
#[test]
fn a_program_links_and_runs_with_a_prebuilt_library() {
    let work = Work::new(
        r#"import { total, label } from "rust:dylib:prices";
import * as prices from "rust:dylib:prices";

function cost(): u32 { return total([2, 3], 4); }

test(cost() === 20);
test((label("") ?? "no name") === "no name");

function main(): void {
    console.log(cost(), " ", label("tea"));
    if (const name = prices.label("")) {
        console.log(name);
    } else (const reason) {
        console.log(reason);
    }
}
"#,
    );
    fs::write(
        work.0.join("prices.rs"),
        r#"pub fn total(prices: &[u32], count: u32) -> u32 {
    prices.iter().sum::<u32>() * count
}
pub fn label(name: &str) -> Result<String, &'static str> {
    if name.is_empty() { Err("add a name") } else { Ok(name.to_uppercase()) }
}
"#,
    )
    .unwrap();
    let file = format!("{DLL_PREFIX}prices{DLL_SUFFIX}");
    let library = Command::new("rustc")
        .current_dir(&work.0)
        .args(["--edition=2021", "--crate-type=dylib", "-C"])
        .args(["prefer-dynamic", "prices.rs", "-o", &file])
        .output()
        .unwrap();
    assert!(library.status.success(), "{library:?}");

    let tests = work.run(&["test", "cafe.blasto", "--json"]);
    assert!(tests.status.success(), "{tests:?}");
    let run = work.run(&["run", "cafe.blasto"]);
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"20 TEA\nadd a name\n");

    fs::create_dir(work.0.join("libraries")).unwrap();
    let moved = format!("libraries/{file}");
    fs::rename(work.0.join(&file), work.0.join(&moved)).unwrap();
    let run = work.run(&["run", "cafe.blasto", "--link-rust-dylib", &moved]);
    assert!(run.status.success(), "{run:?}");
}
