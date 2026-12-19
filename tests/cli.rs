//! Black-box tests against the installed interface. No network or registry required.
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "blasto tests {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Work(dir)
    }

    fn output(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let result = self.output(args);
        assert!(result.status.success(), "{args:?}: {result:?}");
        String::from_utf8(result.stdout)
            .unwrap()
            .replace("\r\n", "\n")
    }
}
impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn fresh_project_build_run_and_rebuild() {
    let mut work = Work::new();
    work.ok(&["new", "project"]);
    assert!(!work.output(&["new", "project"]).status.success());
    work.0.push("project");
    assert!(work.0.join("src/main.blasto").is_file());
    assert_eq!(fs::read_dir(work.0.join("src")).unwrap().count(), 1);
    assert_eq!(work.ok(&["check", "--json"]).trim(), r#"{"ok":true}"#);
    assert_eq!(work.ok(&["run"]), "Hello, Blasto!\n");
    work.ok(&["build", "--release"]);
    let exe = work.0.join(format!(
        "target/blasto/release/main{}",
        std::env::consts::EXE_SUFFIX
    ));
    let good = fs::read(&exe).unwrap();
    fs::write(work.0.join("src/main.blasto"), "fn main(){print(unknown)}").unwrap();
    assert!(!work.output(&["build", "--release"]).status.success());
    assert_eq!(fs::read(&exe).unwrap(), good);
    assert_eq!(
        String::from_utf8(Command::new(&exe).output().unwrap().stdout)
            .unwrap()
            .trim(),
        "Hello, Blasto!"
    );
    work.0.pop();
}

#[test]
fn source_path_is_shorthand_for_run() {
    let work = Work::new();
    let file = "main.blasto";
    fs::write(work.0.join(file), include_str!("../examples/hello.blasto")).unwrap();
    let expected = work.ok(&["run", file]);
    assert_eq!(work.ok(&[file]), expected);
    assert_eq!(work.ok(&[file, "--release"]), expected);
    assert!(!work.0.join("target").exists());
}

#[test]
fn source_path_rejects_missing_input_and_extra_arguments() {
    let work = Work::new();
    let file = "main.blasto";
    let missing = work.output(&[file]);
    assert!(!missing.status.success());
    assert_eq!(missing.stderr, work.output(&["run", file]).stderr);

    fs::write(work.0.join(file), include_str!("../examples/hello.blasto")).unwrap();
    for extra in ["--json", "--emit=asm", file] {
        let result = work.output(&[file, extra]);
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{extra}"
        );
        assert!(String::from_utf8_lossy(&result.stderr).contains(extra));
    }
}

#[test]
fn reports_source_lines_in_json() {
    let work = Work::new();
    for (snippet, code) in [
        ("print(?body)", "parse"),
        ("print(unknown)", "compile"),
        ("print(1+\"a\")", "compile"),
    ] {
        fs::write(
            work.0.join("bad.blasto"),
            format!("fn main(){{\n  {snippet}\n}}"),
        )
        .unwrap();
        let output = work.output(&["check", "--json", "bad.blasto"]);
        let json = String::from_utf8(output.stdout).unwrap();
        assert!(!output.status.success() && output.stderr.is_empty());
        assert!(json.contains(&format!(r#""code":"{code}""#)), "{json}");
        assert!(json.contains(r#""line":2"#), "{json}");
    }
}

#[test]
fn emits_source_and_assembly_without_overwriting_input() {
    let work = Work::new();
    let program = include_str!("../examples/discount.blasto");
    fs::write(work.0.join("price.blasto"), program).unwrap();
    assert_eq!(
        work.ok(&["run", "price.blasto", "--release"]),
        "50\n3000000000\n"
    );
    for (kind, name) in [("--emit=asm", "price.s"), ("--emit=rust", "price.rs")] {
        work.ok(&["build", "price.blasto", kind, "-o", name]);
        assert!(fs::metadata(work.0.join(name)).unwrap().len() > 50);
    }
    assert!(!work
        .output(&["build", "price.blasto", "-o", "price.blasto"])
        .status
        .success());
    assert_eq!(
        fs::read_to_string(work.0.join("price.blasto")).unwrap(),
        program
    );
}

#[test]
fn overflow_and_narrowing_fail_even_in_release() {
    let work = Work::new();
    for program in [
        "fn next(n:u8)->u8 {n+1} fn main(){ print(next(255)) }",
        "fn main(){print(checked_u8(256))}",
    ] {
        fs::write(work.0.join("fail.blasto"), program).unwrap();
        work.ok(&["check", "fail.blasto"]);
        let output = work.output(&["run", "--release", "fail.blasto"]);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn discount_agrees_with_independent_integer_reference() {
    let work = Work::new();
    let source = include_str!("../examples/discount.blasto");
    let (header, _) = source.split_once("fn main()").unwrap();
    let mut program = format!("{header}fn main() {{\n");
    let mut expected = String::new();
    for cents in [0u64, 1, 99, 100, 101, u32::MAX as u64] {
        for pct in 0..=100 {
            program.push_str(&format!("print(due({cents},{pct}));\n"));
            let value = cents - (cents * pct).div_ceil(100);
            expected.push_str(&format!("{value}\n"));
        }
    }
    program.push('}');
    fs::write(work.0.join("discount.blasto"), program).unwrap();
    assert_eq!(work.ok(&["run", "discount.blasto"]), expected);
}

#[test]
fn doctor_reports_a_missing_rust_compiler() {
    let work = Work::new();
    let result = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&work.0)
        .env("PATH", &work.0)
        .arg("doctor")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("rustc"));
}

#[test]
fn accepts_only_blasto_and_protects_existing_sources() {
    let work = Work::new();
    let sample = include_str!("../examples/hello.blasto");
    fs::write(work.0.join("hello.blasto"), sample).unwrap();
    assert_eq!(work.ok(&["run", "hello.blasto"]), "Hello, Blasto!\n");
    for file in ["other.txt", "upper.BLASTO", "hello.blasto.txt", "hello"] {
        fs::write(work.0.join(file), sample).unwrap();
        assert!(!work.output(&[file]).status.success(), "{file}");
        for command in ["check", "build", "run"] {
            let result = work.output(&[command, file]);
            assert!(!result.status.success());
            assert!(
                String::from_utf8_lossy(&result.stderr).contains("expected a .blasto source file")
            );
        }
    }
    for file in ["upper.BLASTO", "other.blasto"] {
        fs::write(work.0.join(file), sample).unwrap();
        assert!(!work
            .output(&["build", "hello.blasto", "-o", file])
            .status
            .success());
        assert_eq!(fs::read_to_string(work.0.join(file)).unwrap(), sample);
    }
    fs::create_dir(work.0.join("src")).unwrap();
    fs::write(work.0.join("src/main.txt"), sample).unwrap();
    let result = work.output(&["run"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("main.blasto"));
}
