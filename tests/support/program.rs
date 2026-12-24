//! Run small programs through the real CLI and compare what they print.
#![allow(dead_code)]
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Work(PathBuf);

impl Work {
    pub fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto program {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("main.blasto"), source).unwrap();
        Self(root)
    }

    pub fn command(&self, args: &[&str]) -> Output {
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

pub fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

/// Build and run a program, then check every line it prints.
pub fn prints(source: &str, args: &[&str], expected: &[&str]) {
    let work = Work::new(source);
    let output = work.command(&[&["run", "main.blasto", "--"], args].concat());
    assert!(
        output.status.success(),
        "{}\n{source}",
        text(output.stderr.clone())
    );
    let printed = text(output.stdout);
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected, "{source}");
}

/// Run the statements inside main, after some declarations.
pub fn main_prints(declarations: &str, body: &str, expected: &[&str]) {
    let source = format!("{declarations}\nfunction main(): void {{\n{body}\n}}\n");
    prints(&source, &[], expected);
}

pub fn tests_pass(source: &str, count: u64) {
    let work = Work::new(source);
    let output = work.command(&["test", "main.blasto", "--json"]);
    let report = text(output.stdout);
    let report: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["tests"], count, "{report}");
}

/// The program must not compile. Check where and why.
pub fn rejected(source: &str, line: u64, code: &str, problem: &str) {
    let work = Work::new(source);
    let output = work.command(&["check", "main.blasto", "--json"]);
    assert!(!output.status.success(), "{source}");
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["code"], code, "{error}");
    assert_eq!(error["line"], line, "{error}");
    let message = error["message"].as_str().unwrap();
    assert!(message.contains(problem), "{problem}: {error}");
    for internal in ["blasto_", "Record_", "Param_", "f64", "Vec<", "Blasto"] {
        assert!(!message.contains(internal), "{internal}: {error}");
    }
}

pub fn main_rejected(declarations: &str, body: &str, line: u64, code: &str, problem: &str) {
    let source = format!("{declarations}\nfunction main(): void {{\n{body}\n}}\n");
    rejected(&source, line, code, problem);
}

/// The program compiles and then stops with a message.
pub fn stops(body: &str, problem: &str) {
    let work = Work::new(&format!("function main(): void {{\n{body}\n}}\n"));
    let output = work.command(&["run", "main.blasto"]);
    assert!(!output.status.success(), "{body}");
    let stderr = text(output.stderr);
    assert_eq!(stderr.trim(), problem, "{body}");
}

/// The generated Rust compiles without one warning.
pub fn no_warnings(source: &str) {
    let work = Work::new(source);
    let output = work.command(&["build", "main.blasto", "--emit=rust", "-o", "main.rs"]);
    assert!(output.status.success(), "{output:?}");
    let output = Command::new("rustc")
        .current_dir(&work.0)
        .args(["--edition=2021", "--emit=metadata", "-Dwarnings", "main.rs"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", text(output.stderr));
}

/// Run the tests in a program on WASI. This needs the target and Node.js 22+.
pub fn wasi_tests_pass(source: &str, count: u64) {
    let work = Work::new(source);
    let output = work.command(&["test", "main.blasto", "--json", "--target", "wasm32-wasip1"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["tests"], count, "{report}");
}
