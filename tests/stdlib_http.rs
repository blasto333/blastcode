//! Exercise `blasto:http` through the CLI without opening a connection.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const MENU: &str = r#"import { get, post } from "blasto:http";

@GET("/menu")
function menu(): string {
    if (const page = get("https://example.com/menu", { bearerEnv: "MENU_TOKEN" })) {
        return page;
    } else (const reason) {
        return reason;
    }
}

function read(url: string): string {
    if (const page: string = get(url)) { return page; } else (const reason) { return reason; }
}

function order(item: string): string {
    const saved = post("https://example.com/orders", item, {
        headers: { "Content-Type": "text/plain" },
        headersEnv: { "X-Api-Key": "MENU_KEY" },
    }) ?? "try again";
    return saved;
}

test(menu() === "the network is off in tests");
test(order("Tea") === "try again");
test(read("example.com") === "start the web address with https:// or http://");
test(read("https://sam:pw@example.com") === "use a web address with a site name and no user name or password");

function main(): void {
    post("https://example.com/visits", "{}");
    console.log(menu());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto http {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("menu.blasto"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn checks_and_tests_work_offline() {
    let work = Work::new(MENU);
    let check = work.run(&["check", "menu.blasto", "--json"]);
    assert!(check.status.success(), "{check:?}");
    let tests = work.run(&["test", "menu.blasto", "--json"]);
    assert!(tests.status.success(), "{tests:?}");
    let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
    assert_eq!(report["tests"], 4);
    assert!(!work.0.join("target").exists());
}

#[test]
fn generated_rust_uses_reqwest_and_reads_secrets_when_it_runs() {
    let work = Work::new(MENU);
    let build = work.run(&["build", "menu.blasto", "--emit=rust", "-o", "menu.rs"]);
    assert!(build.status.success(), "{build:?}");
    let rust = fs::read_to_string(work.0.join("menu.rs")).unwrap();
    for part in [
        "reqwest::blocking::Client::builder()",
        "reqwest::redirect::Policy::none()",
        "from_secs(30)",
        "std::env::var(key)",
        "set_sensitive(true)",
        "status.is_success()",
        "error.is_timeout()",
        "\"MENU_TOKEN\"",
        "\"MENU_KEY\"",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_http_transport(").count(), 1);
}

#[test]
fn a_wrong_input_type_points_to_the_call() {
    let work = Work::new(
        "import { get } from \"blasto:http\";\nfunction main(): void {\nconsole.log(get(5));\n}",
    );
    let output = work.run(&["check", "menu.blasto", "--json"]);
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["ok"], false);
    assert_eq!(error["line"], 3, "{error}");
}

#[test]
fn a_wrong_option_type_points_to_the_call() {
    for option in [
        "maxRetries: \"3\"",
        "followRedirects: 1",
        "idempotencyKey: 7",
    ] {
        let work = Work::new(&format!(
            "import {{ get }} from \"blasto:http\";\nfunction main(): void {{\n\
             console.log(get(\"https://example.com\", {{ {option} }}));\n}}"
        ));
        let output = work.run(&["check", "menu.blasto", "--json"]);
        assert!(!output.status.success(), "{option}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn unsupported_builds_explain_where_the_module_works() {
    let work = Work::new(MENU);
    for (args, place) in [
        (&["--emit=cgi"][..], "CGI builds"),
        (&["--emit=asm"][..], "assembly listings"),
        (&["--target", "wasm32-wasip1"][..], "builds with --target"),
    ] {
        let args = [&["build", "menu.blasto", "-o", "menu.out"][..], args].concat();
        let output = work.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(place), "{stderr}");
        assert!(stderr.contains("Cloudflare Worker"), "{stderr}");
        assert!(!work.0.join("menu.out").exists());
    }
}
