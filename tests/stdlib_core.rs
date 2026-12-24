//! Exercise the core modules through the CLI without a connection or a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const FILES: &str = r#"import { readText, writeText, appendText, exists, removeFile, createDir, listDir } from "blasto:fs";
import { join, dirname, basename, extension, normalize } from "blasto:path";
import { get, has, currentDir } from "blasto:env";

function menu(): string {
    return join("cafe", "menu.txt");
}

@GET("/menu")
function saved(): string {
    return readText(menu()) ?? "Water";
}

function reason(path: string): string {
    if (const text: string = readText(path)) { return text; } else (const problem) { return problem; }
}

test(saved() === "Water");
test(reason("menu.txt") === "files are off in tests");
test(reason("") === "use a path such as menu.txt");
test(normalize("cafe/../menu.txt") === "menu.txt");
test(extension(menu()) === "txt");

function main(): void {
    createDir("cafe");
    writeText(menu(), "Tea\n");
    appendText(menu(), "Cake");
    console.log(saved());
    console.log(listDir(dirname(menu())));
    if (exists(menu())) {
        removeFile(menu());
    }
    console.log(exists(menu()));
    console.log(basename(currentDir()));
    console.log(get("CAFE_NAME") ?? "none");
    console.log(has("CAFE_NAME"));
    console.log(reason("missing.txt"));
}
"#;

const TEXT: &str = r#"import { nowIso, nowUnixMs, formatUtc, parseIso, sleepMs } from "blasto:time";
import { get, pretty, minify, validate } from "blasto:json";
import { isMatch, find, replaceAll } from "blasto:regex";
import { parse, encode, decode, join } from "blasto:url";
import { gzip, gunzip } from "blasto:compress";

@GET("/day")
function today(): string {
    return formatUtc(nowUnixMs(), "%A") ?? "soon";
}

function day(text: string): string {
    if (const ms = parseIso(text)) { return ms; } else (const problem) { return problem; }
}

function valid(text: string): boolean {
    return validate(text) ?? false;
}

function number(text: string): string {
    if (isMatch("[0-9]", text) ?? false) { return find("[0-9]+", text); }
    return replaceAll("table", text, "seat") ?? "none";
}

function others(text: string): string {
    const name = get(text, "/name") ?? "a";
    const tidy = minify(pretty(text) ?? "") ?? "b";
    const site = parse(join("https://example.com", "menu") ?? "") ?? "c";
    const small = gunzip(gzip(text) ?? "") ?? "d";
    return name + tidy + site + small;
}

test(day("2026-02-30") === "write the time as 2026-12-23T09:30:00Z or the date as 2026-12-23");
test(day("2026-12-23") === "the clock is off in tests");
test(valid("{}") === false);
test(number("table 5") === "none");
test(others("{}") === "abcd");
test(encode("tea & cake") === "tea%20%26%20cake");
test(decode("tea%20cake") === "tea cake");

function main(): void {
    sleepMs(5);
    console.log(nowIso());
    console.log(today());
}
"#;

const PROCESS: &str = r#"import { args, run, exit } from "blasto:process";
import { get } from "blasto:env";

function blasto(options: string): string {
    return run(get("BLASTO_BIN") ?? "blasto", options) ?? "none";
}

function reason(program: string, options: string): string {
    if (const report: string = run(program, options)) { return report; } else (const problem) { return problem; }
}

test(blasto("[]") === "none");
test(reason("blasto", "[]") === "programs are off in tests");
test(reason("", "[]") === "use the name or path of a program, such as git");
test((args() ?? "none") === "none");

function main(): void {
    console.log(args());
    console.log(blasto("[\"--version\"]"));
    console.log(blasto("[\"check\", \"no menu; exit 0\"]"));
    console.log(reason("no-such-blasto-program", "[]"));
    console.log(exit(256) ?? "too large");
    exit(3);
    console.log("not reached");
}
"#;

const SHARED: &str = r#"import { set, get, has, remove, add, swap } from "blasto:sync";

@GET("/visits")
function visits(): string {
    return add("visits", 1) ?? "0";
}

function reason(name: string): string {
    if (const value: string = get(name)) { return value; } else (const problem) { return problem; }
}

test(visits() === "0");
test(reason("menu") === "shared values are off in tests");
test(reason("") === "use a name of 1 to 512 bytes");

function main(): void {
    console.log(visits());
    console.log(add("visits", -5));
    set("menu", "Tea");
    console.log(swap("menu", "Cake"));
    console.log(reason("menu"));
    console.log(add("menu", 1) ?? "not a number");
    remove("menu");
    console.log(has("menu"));
    console.log(reason("menu"));
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto core {} {}",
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
            .env("CAFE_NAME", "Corner Cafe")
            .env("BLASTO_BIN", env!("CARGO_BIN_EXE_blasto"))
            .args(args)
            .output()
            .unwrap()
    }

    fn rust(&self) -> String {
        let build = self.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
        assert!(build.status.success(), "{build:?}");
        fs::read_to_string(self.0.join("cafe.rs")).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn checks_and_tests_work_offline() {
    for (source, count) in [(FILES, 5), (TEXT, 7), (PROCESS, 4), (SHARED, 3)] {
        let work = Work::new(source);
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{check:?}");
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{tests:?}");
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        assert_eq!(report["tests"], count);
        assert!(!work.0.join("cafe").exists());
    }
}

// These modules need no crate, so the program builds and runs offline.
#[test]
fn a_program_works_with_real_files_and_variables() {
    let work = Work::new(FILES);
    let output = work.run(&["run", "cafe.blasto"]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let folder = work.0.file_name().unwrap().to_str().unwrap();
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "Tea",
            "Cake",
            r#"["menu.txt"]"#,
            "false",
            folder,
            "Corner Cafe",
            "true",
            "no file or folder has this path",
        ]
    );
    assert!(work.0.join("cafe").is_dir());
}

#[test]
fn a_program_reads_arguments_runs_another_and_picks_its_exit_code() {
    let work = Work::new(PROCESS);
    let output = work.run(&["run", "cafe.blasto", "--", "mint tea", "\"$HOME\""]);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.len(), 5, "{stdout}");
    assert_eq!(lines[0], r#"["mint tea","\"$HOME\""]"#);

    let version: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(version["code"], 0);
    assert!(version["stdout"].as_str().unwrap().contains("blasto"));
    assert_eq!(version["stderr"], "");

    // A shell would end with 0 here. Blasto looks for a file with this name.
    let check: Value = serde_json::from_str(lines[2]).unwrap();
    assert_eq!(check["code"], 1);
    assert_ne!(check["stderr"], "");
    assert_eq!(lines[3], "no program has this name or path");
    assert_eq!(lines[4], "too large");
}

#[test]
fn a_program_shares_values_between_its_functions() {
    let output = Work::new(SHARED).run(&["run", "cafe.blasto"]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "1",
            "-4",
            "Tea",
            "Cake",
            "not a number",
            "false",
            "no value has this name",
        ]
    );
}

#[test]
fn an_unhandled_failure_stops_with_the_reason() {
    let work = Work::new(
        "import { readText } from \"blasto:fs\";\nfunction main(): void {\nconsole.log(readText(\"none.txt\"));\n}",
    );
    let output = work.run(&["run", "cafe.blasto"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    let reason = "blasto:fs: no file or folder has this path";
    assert!(stderr.contains(reason), "{stderr}");
    assert!(!stderr.contains("none.txt"), "{stderr}");
}

#[test]
fn generated_rust_uses_the_standard_library_and_known_crates() {
    let files = Work::new(FILES).rust();
    for part in [
        "std::fs::File::open(path)",
        "std::fs::create_dir_all(path)",
        "path.components()",
        "std::env::var(name)",
        "std::env::current_dir()",
    ] {
        assert!(files.contains(part), "{part}");
    }
    let text = Work::new(TEXT).rust();
    for part in [
        "Utc::now()",
        "DateTime::parse_from_rfc3339(text)",
        "from_secs(30)",
        "serde_json::from_str::<serde_json::Value>(json)",
        "regex::Regex::new(&request.pattern)",
        "url::Url::parse(url)",
        "flate2::write::GzEncoder::new(",
        "flate2::bufread::GzDecoder::new(",
        "base64::engine::general_purpose::STANDARD",
    ] {
        assert!(text.contains(part), "{part}");
        assert!(!files.contains(part), "{part}");
    }
    let process = Work::new(PROCESS).rust();
    for part in [
        "std::env::args_os().skip(1)",
        "Command::new(program)",
        "std::process::exit(code)",
    ] {
        assert!(process.contains(part), "{part}");
        assert!(!files.contains(part), "{part}");
    }
    let shared = Work::new(SHARED).rust();
    assert!(shared.contains("static BLASTO_SYNC: std::sync::Mutex<"));
    for rust in [files, text, process, shared] {
        assert!(!rust.contains("Used by check and test"));
        assert!(!rust.contains("__BLASTO"));
    }
}

#[test]
fn a_wrong_type_points_to_the_call() {
    for (module, name, call) in [
        ("fs", "readText", "readText(5)"),
        ("path", "join", "join(\"cafe\", 5)"),
        ("env", "get", "get(5)"),
        ("time", "sleepMs", "sleepMs(\"5\")"),
        ("json", "validate", "validate(5)"),
        ("regex", "isMatch", "isMatch(5, \"Tea\")"),
        ("url", "encode", "encode(5)"),
        ("compress", "gzip", "gzip(5)"),
        ("process", "run", "run(\"git\", 5)"),
        ("process", "exit", "exit(\"3\")"),
        ("sync", "set", "set(\"visits\", 5)"),
        ("sync", "add", "add(\"visits\", \"1\")"),
    ] {
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success(), "{call}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false);
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn a_worker_build_with_native_modules_stops_before_it_needs_any_tools() {
    let clock = r#"import { run } from "blasto:process";
@GET("/now")
function now(): string { return run("date", "[]") ?? "soon"; }
function main(): void {}
"#;
    for (source, module, place) in [
        (FILES, "fs", "cafe.blasto:11"),
        (clock, "process", "cafe.blasto:3"),
        (SHARED, "sync", "cafe.blasto:5"),
    ] {
        let work = Work::new(source);
        let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "worker"]);
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8(output.stderr).unwrap();
        let problem = format!("`blasto:{module}` does not support Cloudflare Workers");
        for part in [
            problem.as_str(),
            "Use a native program or a native server",
            place,
        ] {
            assert!(stderr.contains(part), "{stderr}");
        }
        assert!(!work.0.join("worker").exists());
    }
}

#[test]
fn other_unsupported_builds_explain_where_each_module_works() {
    for (source, module, choice) in [
        (FILES, "`blasto:path`", "a native program"),
        (TEXT, "`blasto:time`", "a Cloudflare Worker"),
    ] {
        let work = Work::new(source);
        for (args, place) in [
            (&["--emit=cgi"][..], "CGI builds"),
            (&["--emit=asm"][..], "assembly listings"),
            (&["--target", "wasm32-wasip1"][..], "builds with --target"),
        ] {
            let args = [&["build", "cafe.blasto", "-o", "cafe.out"][..], args].concat();
            let output = work.run(&args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            for part in [module, place, choice] {
                assert!(stderr.contains(part), "{stderr}");
            }
            assert!(!work.0.join("cafe.out").exists());
        }
    }
}

#[test]
fn standard_library_aliases_dispatch_to_the_original_function() {
    let source = r#"import { get as setting, has } from "blasto:env";
import { get, set } from "blasto:sync";
function main(): void {
    set("CAFE_NAME", "Tea");
    if (has("CAFE_NAME")) { console.log(setting("CAFE_NAME"), " / ", get("CAFE_NAME")); }
}"#;
    let output = Work::new(source).run(&["run", "cafe.blasto"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "Corner Cafe / Tea"
    );
    for invalid in [
        "import { get as get, has as get } from \"blasto:env\";",
        "import { missing as get } from \"blasto:env\";",
        "import { slugify as slug } from \"rust:slug@0.1\";",
        "import { get as Math } from \"blasto:env\";",
    ] {
        let program = format!("{invalid}\nfunction main(): void {{}}");
        let output = Work::new(&program).run(&["check", "cafe.blasto"]);
        assert!(!output.status.success(), "{invalid}");
    }
}

#[test]
fn typed_module_guards_check_the_success_value_even_when_offline() {
    let source = r#"import { readBytes, exists } from "blasto:fs";
function main(): void {
    if (const found: boolean = exists("menu")) { console.log(found); } else { console.log("offline"); }
    if (const data: bytes = readBytes("menu")) { console.log(data.length); } else { console.log("offline"); }
}"#;
    let ok = Work::new(source).run(&["check", "cafe.blasto"]);
    assert!(ok.status.success(), "{ok:?}");
    let bad = Work::new(&source.replace("found: boolean", "found: string"))
        .run(&["check", "cafe.blasto"]);
    assert!(!bad.status.success());
}
