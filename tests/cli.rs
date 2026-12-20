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
fn draft_pr_requires_hidden_tests_and_interactive_review() {
    let work = Work::new();
    let base = ["fix", "main.blasto", "--reply", "reply.json", "--pr"];
    let mut args = base.to_vec();
    let rejected = |args: &[&str], message: &str| {
        let output = work.output(args);
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).contains(message)
        );
    };
    rejected(&base, "--pr requires --hidden-tests");
    rejected(
        &["fix", "--auto-pr", "test/owner", "--reply", "reply.json"],
        "--auto-pr requires --configured",
    );
    rejected(
        &["fix", "--configured", "--auto-pr", "test/owner", "--pr"],
        "cannot use --pr",
    );
    rejected(
        &["fix", "--configured", "--auto-pr", "test/owner"],
        "requires --hidden-tests",
    );
    args.extend(["--hidden-tests", "extra.tests"]);
    rejected(&args, "interactive terminal");
    for flag in ["--apply", "--json", "--isolate"] {
        let mut invalid = args.clone();
        invalid.push(flag);
        rejected(&invalid, "--pr requires --hidden-tests");
    }
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 0);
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
fn test_runs_checks_without_invoking_main() {
    let work = Work::new();
    let source = r#"fn main() {print("main")}
test twice(5) == 10
test twice(6) == 13
fn twice(x:u8)->u8 !pure { x*2 }"#;
    let path = work.0.join("cases.blasto");
    fs::write(&path, source).unwrap();
    assert_eq!(work.ok(&["cases.blasto"]), "main\n");
    work.ok(&["check", "cases.blasto"]);
    let fail = work.output(&["test", "cases.blasto", "--json"]);
    assert!(!fail.status.success() && fail.stderr.is_empty());
    assert_eq!(
        String::from_utf8(fail.stdout).unwrap().trim(),
        r#"{"schema":1,"ok":false,"tests":2,"failures":[{"line":3,"expr":"twice(6)","got":"12","want":"13"}]}"#
    );
    fs::write(&path, source.replace("== 13", "== 12")).unwrap();
    assert_eq!(
        work.ok(&["test", "cases.blasto", "--release"]),
        "2 passed, 0 failed\n"
    );
    assert!(!work.0.join("target").exists());
}

#[test]
fn test_ranges_type_check_every_input_and_expected_answer() {
    let work = Work::new();
    let file = "ranges.blasto";
    let source = "fn value(n:u8) -> u8 !pure { n }\n\
                  test for n in 254..256 { value(n) == n }\nfn main() {}";
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&["test", file]), "2 passed, 0 failed\n");
    for bad in [
        source.replace("254..256", "255..257"),
        source.replace("254..256", "255..=256"),
        source.replace("== n", "== true"),
        source.replace("value(n)", "value(n, 0)"),
    ] {
        fs::write(work.0.join(file), bad).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(!result.status.success());
        let error: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(error["code"], "compile", "{error}");
        assert_eq!(error["line"], 2, "{error}");
    }
}

#[test]
fn inclusive_test_ranges_allow_the_last_u64_and_share_the_case_limit() {
    let work = Work::new();
    let file = "ranges.blasto";
    let source = "fn value(n:u64) -> u64 { n }\n\
                  test for n in 0..255 { value(n) == n }\n\
                  test for n in 18446744073709551615..=18446744073709551615 { value(n) == n }\n\
                  fn main() {}";
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&["test", file]), "256 passed, 0 failed\n");
    for (range, reason) in [
        ("0..=255", "at most 256"),
        ("0..=18446744073709551615", "at most 256"),
        ("0..=18446744073709551616", "fits in u64"),
        ("2..=1", "at least one case"),
    ] {
        fs::write(work.0.join(file), source.replace("0..255", range)).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(!result.status.success(), "{range}");
        let error: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(error["code"], "parse", "{error}");
        assert!(
            error["message"].as_str().unwrap().contains(reason),
            "{error}"
        );
    }
}

#[test]
fn boolean_operators_short_circuit_and_preserve_test_boundaries() {
    let work = Work::new();
    let file = "logic.blasto";
    let source = r#"fn enough(n: u8) -> bool !pure { 12 / n >= 3 }
fn admit(n: u8, closed: bool) -> bool !pure {
    if !closed && n != 0 && enough(n) { true } else { false }
}
test admit(0, false) == false
test admit(3, false) == true
test admit(3, true) == false
test true || enough(0) == true
test false && enough(0) == false
test true || false && false == !false
test (true || false) && false == false
test !!true && 2 + 1 > 1 == false || (1 == 1)
fn main() {
    let allowed = 1 == 2 || 2 == 2 && true;
    print(allowed);
    print(!admit(0, false))
}"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&["run", file]), "true\ntrue\n");
    assert_eq!(work.ok(&["test", file]), "8 passed, 0 failed\n");
    let report = work.ok(&["test", file, "--release", "--coverage", "--json"]);
    assert!(report.contains(r#""enough":1"#), "{report}");
}

#[test]
fn logical_operators_require_booleans_even_on_skipped_branches() {
    let work = Work::new();
    let file = "logic.blasto";
    for expr in ["!42", "!u8(1)", "1 && true", "true || 1", "false && \"x\""] {
        fs::write(
            work.0.join(file),
            format!("fn main() {{\n    print({expr})\n}}"),
        )
        .unwrap();
        let result = work.output(&["check", file, "--json"]);
        let message = String::from_utf8(result.stdout).unwrap();
        assert!(!result.status.success(), "{expr}");
        assert!(
            message.contains(r#""code":"compile""#)
                && message.contains(r#""line":2"#)
                && message.contains("bool"),
            "{expr}: {message}"
        );
    }
}

#[test]
fn ranges_snapshot_their_endpoints_and_scope_each_iteration() {
    let work = Work::new();
    let file = "steps.blasto";
    fs::write(work.0.join(file), include_str!("../examples/steps.blasto")).unwrap();
    assert_eq!(work.ok(&[file, "--release"]), "6\n");
    assert_eq!(work.ok(&["test", file]), "2 passed, 0 failed\n");
    let source = r#"fn main() {
        let i = 8;
        let mut end = 3;
        let mut total = 0;
        for i in 0..end {
            end = 0;
            let next = i + 1;
            for j in 0..next {
                total = total + j;
            }
            print(i)
        }
        for k in 3..3 { print(99) }
        for k in 3..0 { print(99) }
        print(total);
        print(i)
    }"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&[file]), "0\n1\n2\n4\n8\n");
}

#[test]
fn branches_and_list_loops_scope_names_and_keep_the_original_strings() {
    let work = Work::new();
    let source = r#"fn main() {
        let name = "Outside";
        let guests = ["", "Sam", "Alex", "Stop", "Late"];
        for name in guests {
            if name == "" {
                continue;
            } else if name == "Stop" {
                break;
            } else {
                let name = text.upper(name);
                print(name)
            }
        }
        if name == "Outside" { print(guests[1]) }
        print(name);
        for drink in if name == "Outside" { ["Tea"] } else { ["Milk"] } {
            print(drink)
        }
    }"#;
    fs::write(work.0.join("guests.blasto"), source).unwrap();
    assert_eq!(
        work.ok(&["guests.blasto"]),
        "SAM\nALEX\nSam\nOutside\nTea\n"
    );
}

#[test]
fn loop_controls_need_a_loop_and_helpers_cannot_print_from_a_branch() {
    let work = Work::new();
    for source in [
        "fn main() { if true { break; } }",
        "fn main() { while false {} continue; }",
        "fn main() { for n in [1] { break } }",
        "fn main() { while true { continue } }",
        "fn main() {} fn f() -> u8 { if false { print(1) } 2 }",
        "fn main() {} fn f() -> u8 { if true { 1 } }",
    ] {
        fs::write(work.0.join("bad.blasto"), source).unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(
            !result.status.success() && json.contains(r#""code":"parse""#),
            "{source}: {json}"
        );
    }
}

#[test]
fn control_flow_type_and_binding_errors_point_to_the_statement() {
    let work = Work::new();
    for (statement, line) in [
        ("if count {}", 2),
        ("if true {}\nelse if count {}", 3),
        ("if true { let x = count; }\nprint(x)", 3),
        ("if let xs: [u8] = json.decode(count) {}\nelse (big) {}", 2),
        (
            "if let xs: [u8] = json.decode(\"[1]\") {}\nelse (big) {\nbig = false;\n}",
            4,
        ),
        ("if false {\nlet x = missing;\n}", 3),
        ("while count {}", 2),
        ("while false { let x = count; }\nprint(x)", 3),
        ("for item in count {}", 2),
        ("for item in [1, 2] {\nitem = 3;\n}", 3),
        ("for item in [1, 2] {}\nprint(item)", 3),
        ("for i in true..false {}", 2),
        ("for i in true..=false {}", 2),
        ("for i in \"a\"..\"b\" {}", 2),
        ("for i in u8(1)..u16(2) {}", 2),
        ("for i in u8(1)..=u16(2) {}", 2),
        ("let n = 1;\nn = 2;", 3),
        ("let mut n = 1;\nn = false;", 3),
        ("let mut items = [1, 2];", 2),
        ("let items = [1, 2];\nlet mut alias = items;", 3),
        ("let mut items = if true { [1] } else { [2] };", 2),
        ("count = 2;", 2),
        ("missing = 2;", 2),
        ("for i in 0..count {\ni = 2;\n}", 3),
        ("for i in 0..count {}\nprint(i)", 3),
        ("for i in 0..count {let n = i;}\nprint(n)", 3),
        ("let mut x = 0;\nfor i in 0..count {let x = 0;\nx = i;}", 4),
    ] {
        let program = format!("fn main(count:u8) {{\n{statement}\n}}");
        fs::write(work.0.join("bad.blasto"), program).unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(!result.status.success(), "{statement}");
        assert!(json.contains(r#""code":"compile""#), "{statement}: {json}");
        assert!(
            json.contains(&format!(r#""line":{line},"#)),
            "{statement}: {json}"
        );
    }
}

#[test]
fn mutable_values_can_hold_scalar_list_items() {
    let work = Work::new();
    let source = r#"fn main() {
        let labels = ["first", "last"];
        let mut name = labels[0];
        let mut found = false;
        for i in 0..len(labels) {
            name = labels[i];
            found = name == "last";
        }
        print(name);
        print(found)
    }"#;
    fs::write(work.0.join("labels.blasto"), source).unwrap();
    assert_eq!(work.ok(&["labels.blasto"]), "last\ntrue\n");
}

#[test]
fn test_coverage_counts_calls_in_selected_branches_and_skips_main() {
    let work = Work::new();
    let file = "calls.blasto";
    let source = r#"fn order(pickup: bool) -> u8 {
    if pickup { item() + item() } else { delivery() }
}
fn item() -> u8 !pure { 5 }
fn delivery() -> u8 { 12 }
fn main() { print(delivery()) }
test order(true) == 10"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(
        work.ok(&["test", file, "--coverage", "--release"]),
        "1 passed, 0 failed\nCoverage: 2 of 3 helpers called\nNot called: delivery\n"
    );
    assert_eq!(
        work.ok(&["test", file, "--coverage", "--json"]).trim(),
        r#"{"schema":1,"ok":true,"tests":1,"failures":[],"coverage":{"covered":2,"total":3,"calls":{"order":1,"item":2,"delivery":0},"uncovered":["delivery"]}}"#
    );
    assert!(!work.ok(&["test", file, "--json"]).contains("coverage"));
    for args in [
        vec!["test", file, "--coverage", "--coverage"],
        vec!["check", file, "--coverage"],
        vec!["fix", file, "--coverage", "--reply", "unneeded.json"],
    ] {
        let result = work.output(&args);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("--coverage"));
    }
}

#[test]
fn test_coverage_keeps_failures_and_handles_empty_suites() {
    let work = Work::new();
    let file = "checks.blasto";
    let check = || work.output(&["test", file, "--coverage", "--json"]);
    fs::write(work.0.join(file), "fn main() {}").unwrap();
    let empty = check();
    assert_eq!(empty.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&empty.stdout).contains(r#""code":"no_tests""#));
    fs::write(work.0.join(file), "fn main() {} test 2 == 3").unwrap();
    let failed = check();
    assert_eq!(failed.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(failed.stdout).unwrap().trim(),
        r#"{"schema":1,"ok":false,"tests":1,"failures":[{"line":1,"expr":"2","got":"2","want":"3"}],"coverage":{"covered":0,"total":0,"calls":{},"uncovered":[]}}"#
    );
}

#[test]
fn test_requires_real_checks_and_rejects_incompatible_flags() {
    let work = Work::new();
    let file = "empty.blasto";
    fs::write(work.0.join(file), "fn main() {}").unwrap();
    for args in [
        vec!["test", file],
        vec!["test", file, "-o", file],
        vec!["test", file, "--target", "other"],
        vec!["replay", file],
        vec!["replay", file, "--function", "main"],
    ] {
        assert!(!work.output(&args).status.success(), "{args:?}");
    }
    let missing_scope = work.output(&["replay", file, "--json"]);
    assert!(!missing_scope.status.success() && missing_scope.stderr.is_empty());
    assert!(String::from_utf8_lossy(&missing_scope.stdout).contains(r#""code":"usage""#));
    fs::write(work.0.join(file), "fn main() {} test 1 == \"wrong type\"").unwrap();
    for command in ["test", "check"] {
        let out = work.output(&[command, file, "--json"]);
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains(r#""code":"compile""#));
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
fn diff_checks_the_exact_repair_scope_without_showing_private_values() {
    let work = Work::new();
    let before = concat!(
        "// π\r\n",
        "fn seats(n: u8) -> u8 !pure { let staff = 1; n }\r\n",
        "fn main() { print(\"secret-output\") }\r\n",
        "test seats(3) == 4\r\n"
    );
    let after = before.replace("; n }", "; n + staff }");
    let args = [
        "diff",
        "a.blasto",
        "b.blasto",
        "--only-body",
        "seats",
        "--json",
    ];
    fs::write(work.0.join("a.blasto"), before).unwrap();
    fs::write(work.0.join("b.blasto"), &after).unwrap();
    let json = work.ok(&args);
    assert!(json.contains(r#""ok":true,"schema":"blasto.diff.v1","only_body":"seats""#));
    assert!(json.contains(r#""source_changed":true,"api_changed":false"#));
    assert!(json.contains(r#""name":"seats","kind":"changed","signature_changed":false,"get_changed":false,"body_changed":true"#));
    assert!(
        !json.contains("secret-output") && !json.contains("staff") && !json.contains("seats(3)")
    );
    for candidate in [
        before.to_owned(),
        after.replace("staff = 1", "staff = 2"),
        after.replace("== 4", "== 3"),
        after.replace("secret-output", "other"),
        after.replace("fn seats", "@GET \"/seats\" fn seats"),
        after.replace("!pure", ""),
        after.replace("π", "x"),
        after.replace("\r\n", "\n"),
        after.replace("n + staff", "n + staff // comment\n"),
    ] {
        fs::write(work.0.join("b.blasto"), &candidate).unwrap();
        let result = work.output(&args);
        assert!(!result.status.success() && result.stderr.is_empty());
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(json.contains(r#""code":"scope""#), "{json}");
        assert_eq!(
            fs::read_to_string(work.0.join("b.blasto")).unwrap(),
            candidate
        );
    }
    assert_eq!(fs::read_to_string(work.0.join("a.blasto")).unwrap(), before);
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 2);
}

#[test]
fn diff_reports_public_routes_limits_main_helpers_and_tests() {
    let work = Work::new();
    let before = concat!(
        "@GET \"/seats\" (n <= 3) -> count\n",
        "fn seats(n: u8) -> u8 !pure { let m = n; m }\n",
        "@GET \"/old\" fn old() -> u8 !pure { 1 }\n",
        "fn label(x: u8) -> u8 !pure { x }\n",
        "fn main() { print(1) }\n",
        "test seats(2) == 2\n"
    );
    let after = before
        .replace("n <= 3", "n <= 5")
        .replace("m = n", "m = n + 1")
        .replace("/old", "/new")
        .replace("fn old", "fn added")
        .replace("label(x: u8) -> u8 !pure", "label(x: u16) -> u16")
        .replace("print(1)", "print(2)")
        .replace("== 2", "== 3");
    fs::write(work.0.join("a.blasto"), before).unwrap();
    fs::write(work.0.join("b.blasto"), &after).unwrap();
    let args = ["diff", "a.blasto", "b.blasto", "--json"];
    let json = work.ok(&args);
    for expected in [
        r#""api_changed":true,"get_added":["/new"],"get_removed":["/old"]"#,
        r#""tests_changed":true,"tests_before":1,"tests_after":1"#,
        r#""name":"seats","kind":"changed","signature_changed":false,"get_changed":true,"body_changed":true"#,
        r#""name":"n","max":3"#,
        r#""name":"n","max":5"#,
        r#""name":"main","kind":"changed","signature_changed":false,"get_changed":false,"body_changed":true"#,
        r#""signature":"fn label(x: u8) -> u8 !pure","pure":true"#,
        r#""signature":"fn label(x: u16) -> u16","pure":false"#,
    ] {
        assert!(json.contains(expected), "{json}");
    }
    let text = work.ok(&args[..3]);
    assert!(text.contains("Added GET /new") && text.contains("Removed GET /old"));
    fs::write(work.0.join("b.blasto"), format!("// notes\n{before}")).unwrap();
    let json = work.ok(&args);
    assert!(json.contains(r#""source_changed":true,"api_changed":false"#));
    assert!(json.contains(r#""tests_changed":false"#) && json.contains(r#""functions":[]"#));
}

#[test]
fn diff_reports_changed_record_names_without_disclosing_fields() {
    let work = Work::new();
    let before = "record Product { private_cost: u16 }\nrecord Shop { city: str }\nfn main() {}";
    fs::write(work.0.join("a.blasto"), before).unwrap();
    fs::write(work.0.join("b.blasto"), before.replace("u16", "u32")).unwrap();
    let report = work.ok(&["diff", "a.blasto", "b.blasto", "--json"]);
    assert!(report.contains(r#""api_changed":true"#), "{report}");
    assert!(
        report.contains(r#""records":[{"name":"Product","kind":"changed"}]"#),
        "{report}"
    );
    assert!(
        !report.contains("private_cost") && !report.contains("city"),
        "{report}"
    );
}

#[test]
fn diff_compares_attached_doc_tests_without_running_or_printing_them() {
    let work = Work::new();
    let before = "/// test seats(3) == 4\nfn seats(n: u8) -> u8 { n + 1 }\nfn main() {}";
    fs::write(work.0.join("a.blasto"), before).unwrap();
    let args = ["diff", "a.blasto", "b.blasto", "--json"];
    for (after, changed, count) in [
        (format!("/// New explanation\n{before}"), false, 1),
        (before.replace("== 4", "== 5"), true, 1),
        (before.replace("/// test", "///test"), true, 0),
        (before.replace("\nfn seats", "\n\nfn seats"), true, 0),
    ] {
        fs::write(work.0.join("b.blasto"), after).unwrap();
        let json = work.ok(&args);
        assert!(json.contains(r#""tests_changed":false"#));
        assert!(
            json.contains(&format!(
                r#""doc_tests_changed":{changed},"doc_tests_before":1,"doc_tests_after":{count}"#
            )),
            "{json}"
        );
        assert!(!json.contains("seats(3)"));
    }
    assert!(work
        .ok(&args[..3])
        .contains("Documentation tests changed (1 before, 0 after)."));
}

#[test]
fn diff_only_body_respects_the_file_limits_used_for_repairs() {
    let work = Work::new();
    for (prefix, statements) in [
        ("", "let mut total = 0;"),
        ("", "let mut cart: [u8] = []; let total = len(cart);"),
        ("", "let total = 0; for i in 0..2 {}"),
        ("record Product { price: u32 }\n", "let total = 0;"),
    ] {
        let source =
            format!("{prefix}fn lunch() -> u32 !pure {{ {statements} total }}\nfn main() {{}}");
        fs::write(work.0.join("a.blasto"), &source).unwrap();
        fs::write(
            work.0.join("b.blasto"),
            source.replace("total }", "total + 1 }"),
        )
        .unwrap();
        let args = [
            "diff",
            "a.blasto",
            "b.blasto",
            "--only-body",
            "lunch",
            "--json",
        ];
        assert!(work.ok(&args[..3]).contains("Body changed"));
        let result = work.output(&args);
        assert!(!result.status.success());
        assert!(String::from_utf8(result.stdout)
            .unwrap()
            .contains(r#""code":"scope""#));
    }
}

#[test]
fn diff_rejects_bad_options_and_reports_the_invalid_file() {
    let work = Work::new();
    fs::write(work.0.join("ok.blasto"), "fn main() {}").unwrap();
    fs::write(work.0.join("bad.blasto"), "fn main() { print(missing) }").unwrap();
    for args in [
        vec!["ok.blasto"],
        vec!["ok.blasto", "bad.txt"],
        vec!["ok.blasto", "ok.blasto", "--apply"],
        vec!["ok.blasto", "ok.blasto", "--only-body"],
        vec!["ok.blasto", "ok.blasto", "--json"],
    ] {
        let out = work.output(&[&["diff", "--json"][..], &args].concat());
        assert!(
            !out.status.success()
                && String::from_utf8_lossy(&out.stdout).contains(r#""code":"usage""#)
        );
    }
    for pair in [["ok.blasto", "bad.blasto"], ["bad.blasto", "ok.blasto"]] {
        let out = work.output(&["diff", pair[0], pair[1], "--json"]);
        assert!(!out.status.success() && out.stderr.is_empty());
        assert!(String::from_utf8_lossy(&out.stdout)
            .contains(r#""code":"compile","file":"bad.blasto","line":1"#));
    }
}

#[test]
fn recovery_hints_match_in_terminal_and_json_without_copying_source() {
    let work = Work::new();
    for (file, source, section) in [
        ("secret.txt", "fn main() {}", "file-extension"),
        ("a.blasto", "fn secret(n:u32)->u32{n+1} test secret(2)==3", "missing-main"),
        (
            "a.blasto",
            "fn main(){let secret=1 print(secret)}",
            "missing-semicolon",
        ),
        (
            "a.blasto",
            "fn main(){print(1) print(2)}",
            "missing-semicolon",
        ),
        ("a.blasto", "test 1 = 1 fn main(){}", "test-equality"),
        ("a.blasto", "fn main(){break;}", "loop-control"),
        ("a.blasto", "record Product { price: u8 } fn main(){ let tea = Product(price: 4); print(tea.cost) }", "unknown-field"),
        ("a.blasto", "fn main(){for secret 0..3{}}", "missing-in"),
        (
            "a.blasto",
            "fn f()->u8{let n=2\n n} fn main(){}",
            "missing-semicolon",
        ),
        ("a.blasto", "fn main(){print(?body)}", "missing-expression"),
        ("a.blasto", "fn main(){print(secret)}", "unknown-name"),
        ("a.blasto", "fn main(){print(secret())}", "unknown-name"),
        ("a.blasto", "fn main(){print(secret.foo_trim())}", "unknown-name"),
        ("a.blasto", "fn main(secret:str){print(secret.trim())}", "text-functions"),
        ("a.blasto", r#"fn main(){print(" secret ".trim())}"#, "text-functions"),
        ("a.blasto", "fn main(){let mut secret=0; secret += 1;}", "changing-a-value"),
        ("a.blasto", "fn main(){let mut secret=2; secret -= 1;}", "changing-a-value"),
        ("a.blasto", "fn main(){let secret=0; secret = 1;}", "changing-a-value"),
        ("a.blasto", "fn f(secret:u32)->u32{secret = 1; secret} fn main(){}", "changing-a-value"),
        (
            "a.blasto",
            "fn secret()->u32{true} fn main(){}",
            "type-mismatch",
        ),
    ] {
        fs::write(work.0.join(file), source).unwrap();
        let terminal = work.output(&["check", file]);
        assert_eq!(terminal.status.code(), Some(1));
        assert!(terminal.stdout.is_empty());
        let text = String::from_utf8(terminal.stderr)
            .unwrap()
            .replace("\r\n", "\n");
        let (_, help) = text.trim_end().split_once("\nHint: ").unwrap();
        let (hint, docs) = help.split_once("\nDocs: ").unwrap();
        assert!(!hint.is_empty() && !help.contains("secret"));
        if section == "changing-a-value" {
            assert!(hint.contains("let mut"));
            if source.contains("+=") || source.contains("-=") {
                assert!(hint.contains("n = n + 1;") && hint.contains("n = n - 1;"));
            }
        }
        if section == "missing-main" {
            assert!(hint.contains("fn main") && hint.contains("print"));
        }
        if section == "text-functions" {
            assert!(hint.contains("text.trim(name)"));
        }
        if section == "unknown-field" {
            assert!(hint.contains("record declaration") && !hint.contains("blasto doc"));
        }
        assert_eq!(
            docs,
            format!("https://github.com/blasto333/blasto/blob/main/docs/ERROR_HELP.md#{section}")
        );
        let machine = work.output(&["check", file, "--json"]);
        assert_eq!(machine.status.code(), Some(1));
        assert!(machine.stderr.is_empty());
        let json = String::from_utf8(machine.stdout).unwrap();
        assert!(
            json.trim_end()
                .ends_with(&format!(r#","hint":"{hint}","docs":"{docs}"}}"#)),
            "{json}"
        );
        assert_eq!(fs::read_to_string(work.0.join(file)).unwrap(), source);
    }
    let file = work.output(&["secret.txt"]);
    assert!(String::from_utf8_lossy(&file.stderr).contains("#file-extension"));
    fs::write(work.0.join("a.blasto"), "fn main(){}").unwrap();
    assert_eq!(work.ok(&["check", "a.blasto", "--json"]), "{\"ok\":true}\n");
}

#[test]
fn trim_can_still_name_a_declared_helper() {
    let work = Work::new();
    fs::write(
        work.0.join("a.blasto"),
        r#"fn menu.trim() -> str { "Tea" } fn main(){print(menu.trim())}"#,
    )
    .unwrap();
    assert_eq!(work.ok(&["check", "a.blasto", "--json"]), "{\"ok\":true}\n");
}

#[test]
fn unrelated_errors_do_not_get_recovery_hints() {
    let work = Work::new();
    for source in [
        "test 1 => 2 fn main(){}",
        "test 1 fn main(){}",
        "fn main(){let a=3.14;}",
        "fn main(){print(1) printer(2)}",
        "fn main(){print(?body_extra)}",
        "fn main(){print(256)} fn f()->u8 {256}",
    ] {
        fs::write(work.0.join("bad.blasto"), source).unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        assert!(!result.status.success());
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(
            !json.contains("\"hint\"") && !json.contains("\"docs\""),
            "{json}"
        );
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
fn records_keep_fields_distinct_from_namespace_calls_and_loop_names() {
    let work = Work::new();
    let source = r#"fn main() {
    let tea = Product(price: 4, name: "Tea");
    let pie = Product(name: "Pie", price: 5);
    let menu = [tea, pie];
    for tea in menu {
        print(tea.name);
        print(tea.price(tea.price))
    }
    let second = menu[1];
    print(second.name);
    print(tea.name)
}
fn tea.price(n: u32) -> u32 { n + 1 }
record Product { name: str, price: u32 }"#;
    fs::write(work.0.join("menu.blasto"), source).unwrap();
    assert_eq!(work.ok(&["menu.blasto"]), "Tea\n5\nPie\n6\nPie\nTea\n");
}

#[test]
fn pure_helpers_pass_records_by_value_and_report_calls() {
    let work = Work::new();
    let file = "menu.blasto";
    let source = r#"fn menu.sale(item: Product) -> Product !pure {
    Product(name: item.name, price: 3)
}
@GET "/tea"
fn tea(price: u8) -> u8 !pure {
    let offer = menu.sale(Product(name: "Tea", price: price));
    offer.price
}
test tea(4) == 3
fn main(name: str) {
    let original = Product(name: name, price: 4);
    print(json.encode(menu.sale(original)));
    print(original.name);
    print(original.price);
    print(name)
}
record Product { name: str, price: u8 }"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(
        work.ok(&[file, "--", "Tea"]),
        "{\"name\":\"Tea\",\"price\":3}\nTea\n4\nTea\n"
    );
    let docs = work.ok(&["doc", file, "--json"]);
    assert!(docs.contains("fn menu.sale(item: Product) -> Product !pure"));
    let coverage = work.ok(&["test", file, "--coverage", "--json"]);
    assert!(coverage.contains(r#""calls":{"menu.sale":1,"tea":1}"#));
    let impact = work.ok(&["doc", file, "--affected", "menu.sale", "--json"]);
    assert!(impact.contains(r#""direct_callers":["tea","main"]"#));
    assert!(impact.contains(r#""tests":[{"number":1,"#));
    assert!(impact.contains(r#""path":"/tea","handler":"tea""#));
}

#[test]
fn record_arguments_can_be_reused_returned_and_shadowed() {
    let work = Work::new();
    let source = r#"record Product { name: str, price: u8 }
fn main() {
    let tea = Product(name: "Tea", price: 4);
    let saved = menu.keep(tea);
    print(menu.total(tea, tea));
    print(menu.pair(saved));
    print(saved.name);
    print(tea.name)
}
fn menu.keep(item: Product) -> Product !pure { item }
fn menu.pair(item: Product) -> u8 !pure {
    let item = [item, menu.keep(item)];
    menu.total(item[0], item[1])
}
fn menu.total(first: Product, second: Product) -> u8 !pure {
    let first = first.price;
    first + second.price
}"#;
    fs::write(work.0.join("tea.blasto"), source).unwrap();
    assert_eq!(work.ok(&["tea.blasto"]), "8\n8\nTea\nTea\n");
}

#[test]
fn check_rejects_a_different_record_with_the_same_fields_at_the_call() {
    let work = Work::new();
    let source = r#"record Product { price: u8 }
record Ticket { price: u8 }
fn main() {
    let ticket = Ticket(price: 4);
    print(menu.price(ticket))
}
fn menu.price(item: Product) -> u8 !pure { item.price }"#;
    fs::write(work.0.join("ticket.blasto"), source).unwrap();
    let result = work.output(&["check", "ticket.blasto", "--json"]);
    assert_eq!(result.status.code(), Some(1));
    let error = String::from_utf8(result.stdout).unwrap();
    assert!(error.contains(r#""code":"compile""#), "{error}");
    assert!(error.contains(r#""line":5,"#), "{error}");
    assert!(
        error.contains("`Product`") && error.contains("`Ticket`"),
        "{error}"
    );
    assert!(!error.contains("Record_"), "{error}");
}

#[test]
fn record_signatures_stay_inside_the_program() {
    let work = Work::new();
    let file = "items.blasto";
    let source = r#"record Item { price: u8 }
fn make(price: u8) -> Item !pure { Item(price: price) }
fn cost(item: Item) -> u8 !pure { item.price }
fn main() { print(cost(make(4))) }"#;
    fs::write(work.0.join(file), source).unwrap();
    work.ok(&["check", file]);
    for helper in ["make", "cost"] {
        let browser = work.output(&[
            "build",
            file,
            "--emit=browser",
            "--function",
            helper,
            "-o",
            "kit",
        ]);
        assert!(!browser.status.success());
        assert!(String::from_utf8_lossy(&browser.stderr).contains(": browser:"));
        assert!(!work.0.join("kit").exists());
        // Reject the signature before opening a reply or asking a provider.
        let suggestions = work.output(&[
            "suggest-tests",
            file,
            "--function",
            helper,
            "--reply",
            "missing.json",
            "--json",
        ]);
        assert!(!suggestions.status.success());
        assert!(String::from_utf8_lossy(&suggestions.stdout).contains(r#""code":"scope""#));
    }
}

#[test]
fn records_require_complete_typed_fields_and_stay_immutable() {
    let work = Work::new();
    let file = "bad.blasto";
    let reject = |source: &str| {
        fs::write(work.0.join(file), source).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(
            !result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains(r#""ok":false"#),
            "{source}: {result:?}"
        );
    };
    // A missing declaration must fail in Blasto even if Rust knows the type.
    for helper in [
        "fn price(item: String) -> u8 !pure { 4 }",
        "fn tea() -> String !pure { \"Tea\" }",
    ] {
        fs::write(work.0.join(file), format!("{helper}\nfn main() {{}}")).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stdout).contains(r#""code":"parse""#));
    }
    reject("record Item { price: u8 } fn main(item: Item) {}");
    let declaration = "record Product { price: u32, sale: bool }";
    for extra in [
        "record item { price: u32 }",
        "record Empty {}",
        "record Item { price: u32, price: u32 }",
        "record Product { price: u32 }",
        "record Cart { item: Product }",
        "fn price(item: Product) -> u32 { item.price }",
        "fn tea() -> Product { Product(price: 4, sale: true) }",
        "fn price(item: Product) -> u32 !pure { item.price = 3; item.price }",
        "record Other { price: u32, sale: bool } fn copy(item: Other) -> Product !pure { item }",
        r#"@GET "/price" fn price(item: Product) -> u32 !pure { item.price }"#,
        r#"@GET "/tea" fn tea(n: u32) -> Product !pure { Product(price: n, sale: true) }"#,
    ] {
        reject(&format!("{declaration}\n{extra}\nfn main() {{}}"));
    }
    for statement in [
        "let x = Product(4, true);",
        "let x = Product(price: 4);",
        "let x = Product(price: 4, sale: true, price: 3);",
        "let x = Product(price: 4, sale: true, other: 3);",
        "let x = Product(price: 4, sale: 1);",
        "print(tea.cost)",
        "tea.price = 7;",
        "let mut alias = tea;",
        "let mixed = [tea, 4];",
        "for item in [tea] {} print(item.price)",
    ] {
        reject(&format!(
            "{declaration}\nfn main() {{ let tea = Product(price: 4, sale: true); {statement} }}"
        ));
    }
}

#[test]
fn record_declarations_and_fields_have_inclusive_limits() {
    let work = Work::new();
    let file = "limits.blasto";
    for (count, fields, valid) in [(32, 16, true), (33, 1, false), (1, 17, false)] {
        let members = (0..fields)
            .map(|i| format!("f{i}: u8"))
            .collect::<Vec<_>>()
            .join(", ");
        let records = (0..count)
            .map(|i| format!("record Item{i} {{ {members} }}\n"))
            .collect::<String>();
        fs::write(work.0.join(file), format!("{records}fn main() {{}}")).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert_eq!(
            result.status.success(),
            valid,
            "{count} x {fields}: {result:?}"
        );
    }
}

#[test]
fn fixed_lists_support_checked_lookup_and_length() {
    let work = Work::new();
    let file = "lists.blasto";
    let path = work.0.join(file);
    fs::write(&path, include_str!("../examples/lists.blasto")).unwrap();
    assert_eq!(work.ok(&[file]), "Soup\n4\n3\n");
    assert_eq!(
        work.ok(&["test", file, "--release"]),
        "3 passed, 0 failed\n"
    );

    let source = r#"fn main(i: u32) {
        let values = [4, 5, 6];
        let alias = values;
        print(-alias[i] + values[len(values) - 1]);
        print([true, false][i + 1])
    }"#;
    fs::write(&path, source).unwrap();
    assert_eq!(work.ok(&["run", file, "--", "0"]), "2\nfalse\n");
    let failure = work.output(&["run", file, "--release", "--", "3"]);
    assert!(!failure.status.success() && failure.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("list index out of bounds"));

    // Existing helpers can still use this name.
    fs::write(
        &path,
        "fn main() {print(len([7][0]))} fn len(n:u8)->u8 { n + 1 }",
    )
    .unwrap();
    assert_eq!(work.ok(&[file]), "8\n");
}

#[test]
fn fixed_lists_require_scalar_elements_and_u32_indices() {
    let work = Work::new();
    for statement in [
        "let a = [true, 2];",
        "let a = [u8(1), u32(1)];",
        "let a = [1]; let b = [a, a];",
        "print([1, 2][-1])",
        "print([1, 2][u8(1)])",
        "print(1[0])",
        "print(len(1))",
    ] {
        fs::write(
            work.0.join("bad.blasto"),
            format!("fn main() {{\n{statement}\n}}"),
        )
        .unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        let json = String::from_utf8(result.stdout).unwrap();
        assert!(
            !result.status.success() && json.contains(r#""code":"compile""#),
            "{statement}: {json}"
        );
        assert!(json.contains(r#""line":2"#), "{json}");
    }
}

#[test]
fn growable_lists_edit_one_duplicate_and_keep_readers_working() {
    let work = Work::new();
    let source = r#"record Item { name: str, bought: bool }
fn cart.push(n: u32) -> u32 { n + 1 }
fn next(n: u32) -> u32 { cart.push(n) }
fn main() {
    let mut cart: [Item] = [];
    print(json.encode(cart));
    cart.push(Item(name: "Milk", bought: false));
    cart.push(cart[0]);
    cart.set(next(0), Item(name: "Milk", bought: true));
    let view = cart;
    for item in view { print(item.bought) }
    cart.remove(0);
    print(json.encode(cart));
    let mut names: [str] = [];
    for item in cart { names.push(item.name); }
    names.push("A&B");
    print(text.join(names));
    print(html.template("{% for name in names %}<p>{{ name }}</p>{% endfor %}"))
}"#;
    fs::write(work.0.join("cart.blasto"), source).unwrap();
    assert_eq!(
        work.ok(&["cart.blasto"]),
        "[]\nfalse\ntrue\n[{\"name\":\"Milk\",\"bought\":true}]\nMilkA&B\n<p>Milk</p><p>A&amp;B</p>\n"
    );
}

#[test]
fn decoded_lists_keep_integer_precision_and_accept_later_record_declarations() {
    let work = Work::new();
    let file = "reload.blasto";
    let source = r#"fn main(saved: str, rows: str) {
    let mut counts: [u32] = json.decode(text.trim(saved));
    counts.push(4);
    counts.remove(0);
    let mut stock: [Stock] = json.decode(rows);
    stock.push(stock[0]);
    stock.remove(0);
    print(json.encode(counts));
    print(json.encode(stock))
}
record Stock { change: i64, total: u64 }"#;
    fs::write(work.0.join(file), source).unwrap();
    let limits = r#"[{"change":-9223372036854775808,"total":18446744073709551615}]"#;
    assert_eq!(
        work.ok(&[file, "--", " [0,4294967295] ", limits]),
        format!("[4294967295,4]\n{limits}\n")
    );
    let bad = work.output(&[
        file,
        "--",
        "[]",
        r#"[{"change":-9223372036854775809,"total":0}]"#,
    ]);
    assert!(!bad.status.success() && bad.stdout.is_empty());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("invalid JSON list"));
}

#[test]
fn if_let_uses_the_whole_list_or_the_fallback() {
    let work = Work::new();
    let file = "count.blasto";
    let source = r#"fn count(saved: str) -> u32 !pure {
    if let items: [str] = json.decode(saved) { len(items) } else { 0 }
}
test count("""["Tea","Milk"]""") == 2
test count("""["Tea",false]""") == 0
fn main(saved: str) {
    let items = "Check the list.";
    if let items: [str] = json.decode(saved) {
        print(len(items))
    } else {
        print(items)
    }
    print(count(saved))
}"#;
    fs::write(work.0.join(file), source).unwrap();
    work.ok(&["test", file]);
    assert_eq!(work.ok(&[file, "--", "[]"]), "0\n0\n");
    assert_eq!(
        work.ok(&[file, "--", r#"["Tea",false]"#]),
        "Check the list.\n0\n"
    );
}

#[test]
fn json_limit_binding_shadows_only_in_the_failure_block() {
    let work = Work::new();
    let file = "size.blasto";
    let source = r#"fn main(saved: str) {
    let full = true;
    if let items: [u8] = json.decode(saved) {
        print(full)
    } else (full) {
        print(full)
    }
    if let items: [u8] = json.decode(saved) {
        print(len(items))
    } else if full {
        print("fallback")
    } else { print("unexpected") }
    if let Ok: [u8] = json.decode("[]") {
        print(len(Ok))
    } else if let Err: [u8] = json.decode(saved) {
        print(len(Err))
    } else (Ok) { print(Ok) }
}"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&[file, "--", "[]"]), "true\n0\n0\n");
    assert_eq!(work.ok(&[file, "--", "[256]"]), "false\nfallback\n0\n");
    let over = format!("[{}0]", "0,".repeat(1024));
    assert_eq!(work.ok(&[file, "--", &over]), "true\nfallback\n0\n");
}

#[test]
fn if_let_looks_up_fixed_items_and_keeps_a_record_after_removal() {
    let work = Work::new();
    let source = r#"record Item { name: str }
fn pick(index: u32) -> str !pure {
    let names = ["Tea", "Milk"];
    let view = names;
    if let name = view[index] { name } else { "Missing" }
}
test pick(0) == "Tea"
test pick(2) == "Missing"
fn main() {
    let mut cart: [Item] = [];
    cart.push(Item(name: pick(1)));
    let view = cart;
    let item = "Empty";
    if let item = view[0] {
        cart.remove(0);
        print(item.name)
    } else {
        fail("Expected milk.");
    }
    if let item = cart[0] { print(item.name) } else { print(item) }
    print(item)
}"#;
    fs::write(work.0.join("pick.blasto"), source).unwrap();
    work.ok(&["test", "pick.blasto"]);
    assert_eq!(work.ok(&["pick.blasto"]), "Milk\nEmpty\nEmpty\n");
}

#[test]
fn decimal_text_conversions_handle_owned_and_borrowed_values() {
    let work = Work::new();
    let source = r#"fn small(text: str) -> i16 !pure {
    if let n = checked_u8(text) { i16(n) } else { -1 }
}
fn main() {
    print(small("025"));
    print(small("255"));
    print(small("256"));
    print(small(""));
    print(small("+2"));
    print(small("-0"));
    print(small(" 2"));
    print(small("2 "));
    print(small("3.0"));
    print(small("0x10"));
    print(small("1_000"));
    print(small("９"));
    print(small("9\n"));
    print(i8("-128"));
    print(i64("-9223372036854775808"));
    print(u64("18446744073709551615"));
    print(u32(true));
    print(checked_i8(false))
}"#;
    fs::write(work.0.join("counts.blasto"), source).unwrap();
    assert_eq!(
        work.ok(&["run", "counts.blasto", "--release"]),
        "25\n255\n-1\n-1\n-1\n-1\n-1\n-1\n-1\n-1\n-1\n-1\n-1\n-128\n-9223372036854775808\n18446744073709551615\n1\n0\n"
    );
    let source = r#"fn sum(input: str) -> i32 !pure {
    let mut parts: [str] = text.split(input, ",");
    let mut total = 0;
    for part in parts {
        if let n = i32(text.trim(part)) { total = total + n; } else {}
    }
    total
}
test sum("5, -3, 2") == 4
test sum("5, , invalid, 2147483648") == 5
fn main() { print(sum("1,2")) }"#;
    fs::write(work.0.join("sum.blasto"), source).unwrap();
    work.ok(&["test", "sum.blasto"]);
    assert_eq!(work.ok(&["sum.blasto"]), "3\n");
}

#[test]
fn invalid_decimal_text_is_private_and_not_available_to_replacement_expressions() {
    let work = Work::new();
    let original = "fn seats(text: str) -> u8 !pure { 1 } fn main() { print(seats(\"2\")) }";
    fs::write(work.0.join("before.blasto"), original).unwrap();
    for value in ["u8(text)", "checked_u8(\"2\")"] {
        let source = original.replace("{ 1 }", &format!("{{ {value} }}"));
        fs::write(work.0.join("after.blasto"), source).unwrap();
        work.ok(&["check", "after.blasto"]);
        work.ok(&["diff", "before.blasto", "after.blasto"]);
        let diff = work.output(&[
            "diff",
            "before.blasto",
            "after.blasto",
            "--only-body",
            "seats",
        ]);
        assert!(!diff.status.success());
    }
    let source = "fn main(input: str) { print(u32(input)) }";
    fs::write(work.0.join("parse.blasto"), source).unwrap();
    for bad in ["private-order", "-1", "4294967296"] {
        let run = work.output(&["run", "parse.blasto", "--release", "--", bad]);
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
        let message = String::from_utf8_lossy(&run.stderr);
        assert!(
            message.contains("integer out of range for u32"),
            "{message}"
        );
        assert!(!message.contains(bad), "{message}");
    }
}

#[test]
fn if_let_conversions_do_not_truncate_numbers_in_release() {
    let work = Work::new();
    let source = r#"fn seats(n: i64) -> u8 !pure {
    if let count = u8(n) { count } else { 0 }
}
fn main() {
    print(seats(-1));
    print(seats(255));
    print(seats(257));
    if let count = checked_u32(4294967295) {
        print(count)
    } else {
        fail("Expected the largest u32.");
    }
    if let count = u32((4294967296)) { print(count) } else { print("Too many") }
    print(u32((4294967295)));
    if let n = i64((-(9223372036854775808))) { print(n) } else { fail("Expected the smallest i64."); }
}"#;
    fs::write(work.0.join("seats.blasto"), source).unwrap();
    assert_eq!(
        work.ok(&["run", "seats.blasto", "--release"]),
        "0\n255\n0\n4294967295\nToo many\n4294967295\n-9223372036854775808\n"
    );
}

#[test]
fn if_let_inferred_values_are_immutable_and_local_to_success() {
    let work = Work::new();
    for statement in [
        "if let mut x = names[0] {} else {}",
        "if let mut x = u8(n) {} else {}",
        "if let x = names[0] {}",
        "if let x = u8(n) {} else if false {}",
        "if let x = names[0] { x = 3; } else {}",
        "if let x = u8(n) { x = 3; } else {}",
        "if let x = names[0] {} else { print(x) }",
        "if let x = u8(n) {} else {} print(x)",
        "if let x = names[u8(0)] {} else {}",
        "if let x = n[0] {} else {}",
        "if let x = u8(names) {} else {}",
        "if let x = n {} else {}",
        "if let x = lookup() {} else {}",
    ] {
        let source = format!("fn main(n: u32) {{ let names = [1, 2]; {statement} }}");
        fs::write(work.0.join("bad.blasto"), source).unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        assert!(!result.status.success(), "{statement}");
    }
}

#[test]
fn if_let_checks_both_branches_and_restricts_fail_to_main() {
    let work = Work::new();
    let file = "bad.blasto";
    for statement in [
        "if let cart = json.decode(s) {} else {}",
        "if let cart: [str] = [] {} else {}",
        "if let cart: [str] = json.decode(s) {}",
        "if let cart: [str] = json.decode(s) {} else if false {}",
        "if false {} else if let cart: [str] = json.decode(s) {} else if true {}",
        r#"fail("");"#,
        r#"fail("first\nsecond");"#,
        "if let cart: [str] = json.decode(s) {} else { print(len(cart)) }",
        "if let cart: [str] = json.decode(s) {} else {} print(len(cart))",
        "if let cart: [str] = json.decode(s) { cart.push(s); } else {}",
        "if let cart: [str] = json.decode(s) { print(big) } else (big) {}",
        "if let cart: [str] = json.decode(s) {} else (big) {} print(big)",
        "if let cart: [str] = json.decode(s) {} else (big) { big = false; }",
        "if let cart: [str] = json.decode(s) {} else (big) { print(big + 1) }",
        "if let cart: [str] = json.decode(s) {} else (big) { print(len(cart)) }",
        "fail(s);",
    ] {
        let source = format!("fn main(s: str) {{ {statement} }}");
        fs::write(work.0.join(file), source).unwrap();
        assert!(
            !work.output(&["check", file]).status.success(),
            "{statement}"
        );
    }
    let helper = r#"fn helper() -> u32 !pure { fail("No."); 0 } fn main() {}"#;
    fs::write(work.0.join(file), helper).unwrap();
    assert!(!work.output(&["check", file]).status.success());
}

#[test]
fn fail_reports_only_the_message_and_cancels_save_as() {
    let work = Work::new();
    let source = r#"record Item { name: str }
fn main(@stdin saved: str) {
    if let mut cart: [Item] = json.decode(saved) {
        if try cart.push(Item(name: "Milk")) {
            print(json.encode(cart))
        } else {
            fail("The cart is full.");
        }
    } else {
        print("unfinished");
        fail("Check the list.");
    }
}"#;
    fs::write(work.0.join("cart.blasto"), source).unwrap();
    let input = work.0.join("original.json");
    let save = || {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&work.0)
            .args(["run", "cart.blasto", "--save-as", "next.json"])
            .stdin(fs::File::open(&input).unwrap())
            .output()
            .unwrap()
    };
    let damaged = r#"[{"name":"private-cart"},{}]"#;
    fs::write(&input, damaged).unwrap();
    let result = save();
    assert!(
        !result.status.success() && result.stdout.is_empty(),
        "{result:?}"
    );
    assert_eq!(
        String::from_utf8(result.stderr).unwrap().trim(),
        "Check the list."
    );
    assert_eq!(fs::read_to_string(&input).unwrap(), damaged);
    let next = work.0.join("next.json");
    assert!(!next.exists());

    let full = format!("[{}]", [r#"{"name":"private-cart"}"#; 1024].join(","));
    fs::write(&input, &full).unwrap();
    let result = save();
    assert!(!result.status.success() && result.stdout.is_empty());
    assert_eq!(
        String::from_utf8(result.stderr).unwrap().trim(),
        "The cart is full."
    );
    assert_eq!(fs::read_to_string(&input).unwrap(), full);
    assert!(!next.exists());

    fs::write(&input, "[]").unwrap();
    assert!(save().status.success());
    assert_eq!(
        fs::read_to_string(next).unwrap().trim(),
        r#"[{"name":"Milk"}]"#
    );
}

#[test]
fn json_decode_requires_a_typed_list_and_one_string() {
    let work = Work::new();
    for statement in [
        "let items = json.decode(saved);",
        "print(json.decode(saved))",
        "let mut items: [u32] = json.decode();",
        "let mut items: [u32] = json.decode(saved, saved);",
        "let mut items: [u32] = json.decode(false);",
        "let mut items: [u32] = []; items.push(json.decode(saved));",
    ] {
        let source = format!("fn main(saved: str) {{\n{statement}\n}}");
        fs::write(work.0.join("bad.blasto"), source).unwrap();
        let out = work.output(&["check", "bad.blasto", "--json"]);
        let report = String::from_utf8(out.stdout).unwrap();
        assert!(
            !out.status.success() && report.contains(r#""line":2"#),
            "{statement}: {report}"
        );
    }
}

#[test]
fn encoding_alone_does_not_include_the_json_reader() {
    let work = Work::new();
    let file = "write.blasto";
    fs::write(
        work.0.join(file),
        "fn main() { let mut items: [str] = []; print(json.encode(items)) }",
    )
    .unwrap();
    work.ok(&["build", file, "--emit=rust", "-o", "write.rs"]);
    let rust = fs::read_to_string(work.0.join("write.rs")).unwrap();
    assert!(rust.contains("blasto_json_encode"));
    assert!(!rust.contains("BlastoReader"));
}

#[test]
fn list_names_can_match_loop_words() {
    let work = Work::new();
    let source = r#"fn main() {
    let mut while: [u32] = [];
    let mut break: [u32] = [];
    let mut continue: [u32] = [];
    for i in 0..2 {
        while.push(i);
        break.push(while[i]);
        continue.push(break[i]);
    }
    print(continue[1])
}"#;
    fs::write(work.0.join("names.blasto"), source).unwrap();
    assert_eq!(work.ok(&["names.blasto"]), "1\n");
}

#[test]
fn growable_lists_reject_invalid_writes_and_live_aliases() {
    let work = Work::new();
    let file = "bad.blasto";
    for statement in [
        "cart.push(false);",
        "if try cart.push(false) {} else {}",
        "if try cart.remove(u8(0)) {} else {}",
        "let fixed = [1]; if try fixed.set(0, 2) {} else {}",
        "let view = cart; if try view.remove(0) {} else {}",
        "let view = cart; if try cart.set(0, 2) {} else {} print(view[0])",
        "for item in cart { if try cart.push(item) {} else {} }",
        "cart.set(0, u32(2));",
        "cart.remove(u8(0));",
        "cart.set(0);",
        "cart.remove(0, 1);",
        "cart[0] = 2;",
        "let fixed = [1]; fixed.push(2);",
        "let view = cart; view.remove(0);",
        "let view = cart; cart.set(0, 2); print(view[0])",
        "for item in cart { cart.push(item); }",
        "let mut nested: [[u8]] = [];",
        "let mut unknown: [Missing] = [];",
    ] {
        let source = format!("fn main() {{ let mut cart: [u8] = []; cart.push(1); {statement} }}");
        fs::write(work.0.join(file), source).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(
            !result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains(r#""ok":false"#),
            "{statement}: {result:?}"
        );
    }
}

#[test]
fn growable_lists_check_positions_count_and_utf8_bytes_in_release() {
    let work = Work::new();
    // Each half has 2^19 bytes. Two fit exactly. Replacing one with a
    // smaller item and removing that item must restore its entire allowance.
    let source = r#"record Item { name: str, note: str }
fn main(action: str) {
    let mut counts: [u32] = [];
    if action == "read" { print(counts[0]) }
    if action == "set" { counts.set(0, 1); }
    if action == "remove" { counts.remove(0); }
    for i in 0..1024 { counts.push(i); }
    counts.remove(0);
    counts.push(1024);
    if action == "extra" { counts.push(1025); }

    let mut block = "é";
    for i in 0..18 { block = text.join([block, block]); }
    let mut labels: [str] = [];
    labels.push(block);
    labels.push(block);
    if action == "label" { labels.push("x"); }
    let half = Item(name: block, note: "");
    let small = Item(name: "", note: "x");
    let mut cart: [Item] = [];
    cart.push(half);
    cart.push(half);
    cart.set(0, half);
    if action == "add" { cart.push(small); }
    if action == "replace" { cart.set(1, Item(name: block, note: "x")); }
    cart.set(1, small);
    cart.remove(1);
    cart.push(half);
    print(len(counts));
    print(len(cart))
}"#;
    let exe = format!("limits{}", std::env::consts::EXE_SUFFIX);
    fs::write(work.0.join("limits.blasto"), source).unwrap();
    work.ok(&["build", "limits.blasto", "--release", "-o", &exe]);
    let run = |action: &str| {
        Command::new(work.0.join(&exe))
            .arg(action)
            .output()
            .unwrap()
    };
    let result = run("ok");
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        String::from_utf8(result.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        "1024\n2\n"
    );
    for (action, error) in [
        ("read", "list index out of bounds"),
        ("set", "list index out of bounds"),
        ("remove", "list index out of bounds"),
        ("extra", "list limit exceeded"),
        ("label", "list text limit exceeded"),
        ("add", "list text limit exceeded"),
        ("replace", "list text limit exceeded"),
    ] {
        let failure = run(action);
        assert!(
            !failure.status.success() && failure.stdout.is_empty(),
            "{action}: {failure:?}"
        );
        assert!(
            String::from_utf8_lossy(&failure.stderr).contains(error),
            "{action}: {failure:?}"
        );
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
fn worker_doctor_requires_a_target_and_explicit_source() {
    let work = Work::new();
    let target = "--target=cloudflare-workers";
    for args in [
        vec![target],
        vec!["hello.blasto"],
        vec![target, "hello.php"],
        vec![target, "hello.blasto", "--release"],
        vec![target, "hello.blasto", target],
        vec!["--target=unknown", "hello.blasto"],
        vec![target, "hello.blasto", "--json"],
    ] {
        let result = work.output(&[&["doctor", "--json"][..], &args].concat());
        assert!(!result.status.success() && result.stderr.is_empty());
        assert!(
            String::from_utf8_lossy(&result.stdout).starts_with(r#"{"ok":false,"code":"usage""#)
        );
    }
}

#[test]
fn worker_doctor_reports_source_and_toolchain_problems_without_a_build() {
    let work = Work::new();
    let check = |source: &str, code: &str, hint: &str| {
        fs::write(work.0.join("app.blasto"), source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&work.0)
            .env("PATH", &work.0)
            .args([
                "doctor",
                "--target=cloudflare-workers",
                "app.blasto",
                "--json",
            ])
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&result.stdout);
        assert!(!result.status.success() && result.stderr.is_empty());
        assert!(
            out.starts_with(&format!(
                r#"{{"ok":false,"code":"{code}","file":"app.blasto""#
            )),
            "{out}"
        );
        assert!(out.contains(hint), "{out}");
        assert_eq!(
            fs::read_to_string(work.0.join("app.blasto")).unwrap(),
            source
        );
        assert!(!work.0.join("target").exists());
    };
    check("fn main() {}", "route", "no @GET routes");
    check("import curl\nfn main() {}", "parse", "no package imports");
    check(
        r#"@POST "/" fn hello() -> str !pure { "hi" } fn main() {}"#,
        "parse",
        "@GET",
    );
    check(
        r#"@GET "/" fn a(n: str) -> str !pure { n } fn main() {}"#,
        "parse",
        "query parameters",
    );
    check(
        r#"@GET "/" fn a() -> bool !pure { true } fn main() {}"#,
        "parse",
        "handlers must return",
    );
    check(
        r#"@GET "/" fn a() -> u8 { 1 } fn main() {}"#,
        "parse",
        "!pure",
    );
    let app = include_str!("../examples/web.blasto");
    check(app, "toolchain", "rustc");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let compiler = work.0.join("rustc");
        // Keep these checks deterministic on hosts with and without WASI.
        for (version, hint) in [
            ("1.87.0", "require Rust 1.88+"),
            ("1.88.0", "rustup target add wasm32-wasip1"),
        ] {
            let mock = format!(
                r#"#!/bin/sh
[ "$RUSTUP_AUTO_INSTALL" = "0" ] || exit 1
[ "$1" = "--version" ] || exit 1
echo "rustc {version}"
"#
            );
            fs::write(&compiler, mock).unwrap();
            fs::set_permissions(&compiler, fs::Permissions::from_mode(0o700)).unwrap();
            check(app, "toolchain", hint);
        }
    }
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

#[test]
fn qualified_helpers_keep_distinct_names_and_plain_route_wrappers() {
    let work = Work::new();
    let file = "names.blasto";
    let program = r#"@GET "/count"
fn count() -> u32 !pure { a_b.c() + a.b_c() + a_b_c() }
fn main() {
    print(count());
    for i in a_b.c()..a.b_c() { print(i) }
}
fn a_b.c() -> u32 { 1 }
fn a.b_c() -> u32 { 3 }
fn a_b_c() -> u32 { 4 }"#;
    fs::write(work.0.join(file), program).unwrap();
    assert_eq!(work.ok(&[file]), "8\n1\n2\n");
    let spec = work.ok(&["doc", file, "--openapi"]);
    assert!(spec.contains(r#""operationId":"count""#));
    assert!(!spec.contains("a_b.c") && !spec.contains("a.b_c"));
}

#[test]
fn qualified_helpers_require_one_contiguous_prefix_and_an_exact_match() {
    let work = Work::new();
    let file = "invalid.blasto";
    for source in [
        "fn text.total() -> u8 { 1 }",
        "fn html.total() -> u8 { 1 }",
        "fn math.total() -> u8 { 1 }",
        "fn json.total() -> u8 { 1 }",
        "fn cart .total() -> u8 { 1 }",
        "fn cart. total() -> u8 { 1 }",
        "fn cart.order.total() -> u8 { 1 }",
        "fn cart.total() -> u8 { 1 } fn cart.total() -> u8 { 2 }",
        "fn cart.total() -> u8 { 1 } test cart .total() == 1",
        "fn cart.total() -> u8 { 1 } test cart. total() == 1",
        "fn cart.total() -> u8 { 1 } test cart.totl() == 1",
        "fn cart.total() -> u8 { 1 } test total() == 1",
        r#"@GET "/total" fn cart.total() -> u8 !pure { 1 }"#,
    ] {
        fs::write(work.0.join(file), format!("{source}\nfn main() {{}}")).unwrap();
        let result = work.output(&["check", file, "--json"]);
        if source.contains("cart.totl") {
            let report = String::from_utf8_lossy(&result.stdout);
            assert!(report.contains("`cart.totl`") && report.contains("#unknown-name"));
            assert!(!report.contains("ns_4_cart"));
        }
        assert!(
            !result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains(r#""ok":false"#),
            "{source}: {result:?}"
        );
    }
}

#[test]
fn agent_guide_is_embedded_and_works_outside_a_project() {
    let work = Work::new();
    let expected = include_str!("../benchmarks/open-model/contexts/short-v3.txt");
    assert!(work.ok(&["--help"]).contains("blasto doc --agent [--json]"));
    let plain = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&work.0)
        .env("PATH", "")
        .args(["doc", "--agent"])
        .output()
        .unwrap();
    assert!(plain.status.success(), "{plain:?}");
    assert!(plain.stderr.is_empty());
    assert_eq!(plain.stdout, expected.as_bytes());
    let json = work.ok(&["doc", "--json", "--agent"]);
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["ok"], true);
    assert_eq!(report["schema"], "blasto.agent.v1");
    assert_eq!(report["guide"], expected);
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 0);
}

#[test]
fn focused_guides_are_available_offline_in_both_formats() {
    let work = Work::new();
    for (option, expected) in [
        (
            "--agent=text",
            include_str!("../benchmarks/open-model/contexts/text-v2.txt"),
        ),
        (
            "--agent=examples",
            include_str!("../benchmarks/open-model/contexts/cards.txt"),
        ),
        (
            "--agent=read",
            include_str!("../benchmarks/open-model/contexts/reading.txt"),
        ),
    ] {
        for json in [false, true] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
            cmd.current_dir(&work.0)
                .env("PATH", "")
                .args(["doc", option]);
            if json {
                cmd.arg("--json");
            }
            let out = cmd.output().unwrap();
            assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
            if json {
                let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
                assert_eq!(
                    data,
                    serde_json::json!({"ok": true, "schema": "blasto.agent.v1", "guide": expected})
                );
            } else {
                assert_eq!(out.stdout, expected.as_bytes());
            }
        }
    }
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 0);
}

#[test]
fn agent_guide_rejects_project_and_catalog_options() {
    let work = Work::new();
    for args in [
        &["doc", "--agent", "main.blasto"][..],
        &["doc", "--builtins", "--agent"],
        &["doc", "--agent", "--openapi"],
        &["doc", "--affected", "price", "--agent"],
        &["doc", "--agent", "--agent"],
        &["doc", "--agent", "--release"],
        &["check", "--agent"],
        &["doc", "--agent=text", "--agent"],
        &["doc", "--agent=read", "--agent=text"],
        &["doc", "--agent=text", "--builtins"],
        &["doc", "--agent=read", "main.blasto"],
        &["doc", "--agent=examples", "--agent=read"],
        &["doc", "--agent=examples", "main.blasto"],
        &["doc", "--agent=unknown"],
        &["check", "--agent=text", "main.blasto"],
    ] {
        let invalid = work.output(&[args, &["--json"]].concat());
        assert!(!invalid.status.success(), "{args:?}");
        let report: serde_json::Value = serde_json::from_slice(&invalid.stdout).unwrap();
        assert_eq!(report["code"], "usage", "{args:?}");
        assert!(report.get("guide").is_none());
    }
}

#[test]
fn doc_reads_the_default_file_without_running_the_program_or_tests() {
    let work = Work::new();
    let src = work.0.join("src");
    fs::create_dir(&src).unwrap();
    let input = concat!(
        "/// Number of seats per table.\n",
        "fn seats(n:u16)->u32 !pure { u32(n) * 4 }\n",
        "test seats(2) == 0\n",
        "fn main() { print(\"private implementation\") }\n"
    );
    fs::write(src.join("main.blasto"), input).unwrap();
    let markdown = work.ok(&["doc"]);
    assert!(markdown.starts_with("# Blasto API\n"));
    assert!(markdown.contains("`fn seats(n: u16) -> u32 !pure`"));
    assert!(markdown.contains("Number of seats per table."));
    assert!(!markdown.contains("private implementation"));
    let json = work.ok(&["doc", "src/main.blasto", "--json"]);
    assert_eq!(
        json.trim(),
        concat!(
            r#"{"ok":true,"schema":"blasto.doc.v1","functions":["#,
            r#"{"name":"seats","signature":"fn seats(n: u16) -> u32 !pure","line":2,"description":"Number of seats per table.","pure":true},"#,
            r#"{"name":"main","signature":"fn main()","line":4,"description":"","pure":false}]}"#
        )
    );
    assert_eq!(fs::read_to_string(src.join("main.blasto")).unwrap(), input);
    assert!(!work.0.join("target").exists());
}

#[test]
fn doc_examples_run_only_on_request_and_point_to_their_comments() {
    let work = Work::new();
    let file = "examples.blasto";
    let source = r#"/// Each guest needs a seat.
/// test seats(3, 1) == 4
  /// test seats(1, 0) == 7
fn seats(guests: u8, staff: u8) -> u8 { guests + staff }
/// test greeting() == "Hello"
@GET "/"
fn greeting() -> str !pure { "Hello" }
test seats(2, 1) == 3
fn main() { print("main") }
"#
    .replace('\n', "\r\n");
    fs::write(work.0.join(file), &source).unwrap();
    assert_eq!(work.ok(&["run", file]), "main\n");
    assert_eq!(work.ok(&["test", file]), "1 passed, 0 failed\n");
    assert!(work.ok(&["doc", file]).contains("test seats(1, 0) == 7"));
    let failed = work.output(&["test", file, "--doc", "--json"]);
    assert!(!failed.status.success() && failed.stderr.is_empty());
    assert_eq!(
        String::from_utf8(failed.stdout).unwrap().trim(),
        r#"{"schema":1,"ok":false,"tests":3,"failures":[{"line":3,"expr":"seats(1, 0)","got":"1","want":"7"}]}"#
    );
    fs::write(work.0.join(file), source.replace("== 7", "== 1")).unwrap();
    assert_eq!(work.ok(&["test", file, "--doc"]), "3 passed, 0 failed\n");
    fs::write(work.0.join(file), source.replace("== 7", "== true")).unwrap();
    let bad = work.output(&["test", file, "--doc", "--json"]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stdout)
        .contains(r#""code":"compile","file":"examples.blasto","line":3"#));
}

#[test]
fn doc_tests_require_explicit_local_opt_in() {
    let work = Work::new();
    let file = "sample.blasto";
    fs::write(
        work.0.join(file),
        "/// test f() == 1\n\nfn f()->u8 {1}\nfn main(){} test f() == 1",
    )
    .unwrap();
    let missing = work.output(&["test", file, "--doc", "--json"]);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stdout).contains(r#""code":"no_tests""#));
    for args in [
        vec!["test", file, "--doc", "--doc"],
        vec!["test", file, "--doc", "--isolate"],
        vec!["fix", file, "--doc", "--configured"],
        vec!["run", file, "--doc"],
        vec!["doc", file, "--doc"],
    ] {
        let invalid = work.output(&args);
        assert!(!invalid.status.success());
        assert!(String::from_utf8_lossy(&invalid.stderr).contains("--doc"));
    }
}

#[test]
fn doc_refuses_invalid_input_with_the_same_diagnostics_as_check() {
    let work = Work::new();
    for snippet in [
        "fn main(",
        "fn main(){print(x)}",
        "fn main(){} test 1 == \"a\"",
    ] {
        fs::write(work.0.join("invalid.blasto"), snippet).unwrap();
        let result = work.output(&["doc", "invalid.blasto", "--json"]);
        assert!(!result.status.success() && result.stderr.is_empty());
        assert_eq!(
            result.stdout,
            work.output(&["check", "invalid.blasto", "--json"]).stdout
        );
    }
    let bad_flag = work.output(&["doc", "--release", "--json"]);
    assert!(!bad_flag.status.success() && bad_flag.stderr.is_empty());
    assert!(String::from_utf8_lossy(&bad_flag.stdout).contains(r#""code":"usage""#));
}

#[test]
fn openapi_checks_the_program_without_running_it_or_exporting_private_functions() {
    let work = Work::new();
    let src = work.0.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(
        src.join("main.blasto"),
        concat!(
            "/// Private details\nfn private()->u8 { 1 }\n",
            "@GET \"/seats\" (extra <= 0)\nfn seats(extra:u8)->u8 !pure { extra }\n",
            "test seats(0) == 1\nfn main() { print(\"private output\") }"
        ),
    )
    .unwrap();
    let spec = work.ok(&["doc", "--openapi"]);
    assert!(spec.starts_with(r#"{"openapi":"3.1.0""#));
    assert!(spec.contains(r#""operationId":"seats""#));
    assert!(spec.contains(r#""maximum":0}"#) && spec.contains(r#""maximum":255}"#));
    assert!(!spec.to_lowercase().contains("private") && !spec.contains("main"));
    assert!(!work.0.join("target").exists());
}

#[test]
fn openapi_refuses_unsupported_handlers_and_conflicting_options() {
    let work = Work::new();
    for (source, expected) in [
        ("", "no @GET routes"),
        (r#"@POST "/" fn hello()->u8 !pure { 1 }"#, "@GET"),
        (
            r#"@GET "/" fn f(n:u64)->u8 !pure { 1 }"#,
            "GET query parameters",
        ),
        (
            r#"@GET "/" fn f()->u64 !pure { 1 }"#,
            "GET handlers must return",
        ),
        (r#"@GET "/" fn f()->u8 !pure { "bad" }"#, "mismatched types"),
    ] {
        fs::write(
            work.0.join("web.blasto"),
            format!("{source}\nfn main() {{}}"),
        )
        .unwrap();
        let out = work.output(&["doc", "web.blasto", "--openapi"]);
        assert!(!out.status.success() && out.stdout.is_empty());
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains(expected), "{error}");
    }
    for flags in [
        &["doc", "--json", "--openapi"][..],
        &["doc", "--openapi", "--json"],
        &["doc", "--openapi", "--openapi"],
        &["check", "--openapi"],
    ] {
        assert!(!work.output(flags).status.success());
    }
}

#[test]
fn affected_traces_both_test_sides_nested_calls_and_cycles_in_file_order() {
    let work = Work::new();
    fs::write(
        work.0.join("calls.blasto"),
        concat!(
            "test 0 == show(1)\n",
            "fn show(n:u8)->u8 { let v = u8(count(n)); v }\n",
            "fn other(seats:u8)->u8 { seats } // seats(1)\n",
            "test other(2) == 2\n",
            "fn seats(n:u8)->u8 { if n == 0 { 0 } else { count(n-1) } }\n",
            "fn count(n:u8)->u8 { if n == 0 { 0 } else { seats(n-1) } }\n",
            "fn main() { print(show(3)); print(show(4)) }\n",
            "test seats(3) == count(1); test 1 == seats(0)\n",
            "test if false { show(9) } else { 1 } == 1\n",
            "test \"seats(1)\" == \"seats(1)\"\n",
        ),
    )
    .unwrap();
    let json = work.ok(&["doc", "calls.blasto", "--affected", "seats", "--json"]);
    assert_eq!(
        json.trim(),
        concat!(
            r#"{"ok":true,"schema":"blasto.affected.v1","function":"seats","line":5,"callers":["#,
            r#"{"name":"show","line":2},{"name":"count","line":6},{"name":"main","line":7}],"tests":["#,
            r#"{"number":1,"line":1},{"number":3,"line":8},{"number":4,"line":8},{"number":5,"line":9}],"#,
            r#""direct_callers":["count"],"routes":[]}"#,
        )
    );
    let plain = work.ok(&["doc", "calls.blasto", "--affected", "seats"]);
    assert!(plain.contains("Function show (line 2) calls seats through another function"));
    assert!(plain.contains("Function count (line 6) calls seats directly"));
    assert!(plain.contains("Test 5 (line 9)"));
    assert!(!plain.contains("Function other ") && !plain.contains("Test 2"));
}

#[test]
fn affected_lists_each_reachable_route_once_including_the_selected_handler() {
    let work = Work::new();
    fs::write(
        work.0.join("cart.blasto"),
        concat!(
            "@GET \"/cart\"\n",
            "fn cart(n:u8)->u8 !pure { pair(n) }\n",
            "fn pair(n:u8)->u8 { price(n) + price(n) }\n",
            "@GET \"/sale\"\n",
            "fn sale(n:u8)->u8 !pure { pair(n) + price(n) }\n",
            "@GET \"/other\"\n",
            "fn other(n:u8)->u8 !pure { n }\n",
            "fn price(n:u8)->u8 { n }\n",
            "test sale(123) == 234\n",
            "fn main() { print(\"do not run\") }\n",
        ),
    )
    .unwrap();
    let json = work.ok(&["doc", "cart.blasto", "--affected", "price", "--json"]);
    assert_eq!(
        json.trim(),
        concat!(
            r#"{"ok":true,"schema":"blasto.affected.v1","function":"price","line":8,"callers":["#,
            r#"{"name":"cart","line":2},{"name":"pair","line":3},{"name":"sale","line":5}],"#,
            r#""tests":[{"number":1,"line":9}],"direct_callers":["pair","sale"],"routes":["#,
            r#"{"method":"GET","path":"/cart","handler":"cart","line":2},"#,
            r#"{"method":"GET","path":"/sale","handler":"sale","line":5}]}"#,
        )
    );
    let handler = work.ok(&["doc", "cart.blasto", "--affected", "cart", "--json"]);
    assert!(handler.contains(r#""callers":[],"tests":[],"direct_callers":[],"routes":[{"method":"GET","path":"/cart","handler":"cart","line":2}]"#));
    let plain = work.ok(&["doc", "cart.blasto", "--affected", "cart"]);
    assert!(plain.contains("GET /cart uses cart (line 2)"));
    assert!(!plain.contains("No callers") && !plain.contains("do not run"));
}

#[test]
fn affected_distinguishes_unused_functions_from_invalid_input() {
    let work = Work::new();
    fs::create_dir(work.0.join("src")).unwrap();
    let file = work.0.join("src/main.blasto");
    fs::write(
        &file,
        r#"fn unused()->u8 { 2 } fn main() { print("unused()") }"#,
    )
    .unwrap();
    let report = work.ok(&["doc", "--json", "--affected", "unused"]);
    assert!(report.contains(r#""callers":[],"tests":[]"#));
    for (args, code) in [
        (&["doc", "--affected", "missing", "--json"][..], "function"),
        (&["doc", "--affected", "--json"], "usage"),
        (
            &[
                "doc",
                "--affected",
                "unused",
                "--affected",
                "main",
                "--json",
            ],
            "usage",
        ),
        (
            &["doc", "--affected", "unused", "--openapi", "--json"],
            "usage",
        ),
    ] {
        let out = work.output(args);
        assert!(!out.status.success() && out.stderr.is_empty());
        assert!(String::from_utf8_lossy(&out.stdout).contains(&format!(r#""code":"{code}""#)));
    }
    assert!(!work
        .output(&["doc", "--openapi", "--affected", "unused"])
        .status
        .success());
    fs::write(file, "fn unused()->u8 { true } fn main() {}").unwrap();
    let invalid = work.output(&["doc", "--affected", "unused", "--json"]);
    assert!(!invalid.status.success());
    assert_eq!(invalid.stdout, work.output(&["check", "--json"]).stdout);
}

#[test]
fn typed_main_accepts_unicode_and_rejects_invalid_arguments() {
    let work = Work::new();
    fs::write(
        work.0.join("gate.blasto"),
        include_str!("../examples/gate.blasto"),
    )
    .unwrap();
    let file = "gate.blasto";
    assert_eq!(work.ok(&[file, "--", "Alex Ω", "2", "2"]), "Alex Ω\n");
    assert_eq!(
        work.ok(&["run", file, "--release", "--", "Alex", "2", "3"]),
        "Waitlist\n"
    );
    assert_eq!(work.ok(&["test", file]), "2 passed, 0 failed\n");
    let doc = work.ok(&["doc", file, "--json"]);
    assert!(doc.contains("fn main(name: str, seats: u16, group: u16)"));
    for args in [
        vec![file],
        vec![file, "--", "Alex", "0"],
        vec![file, "--", "Alex", "-1", "2"],
        vec![file, "--", "Alex", "65536", "1"],
        vec![file, "--", "Alex", "1", "2", "extra"],
    ] {
        let bad = work.output(&args);
        assert_eq!(bad.status.code(), Some(2), "{args:?}");
        assert!(bad.stdout.is_empty() && !bad.stderr.is_empty());
    }
    assert!(!work.output(&["check", file, "--", "1"]).status.success());
    assert!(!work.output(&["build", file, "--", "1"]).status.success());
}

#[test]
fn stdin_keeps_the_whole_stream_separate_from_arguments_and_tests() {
    let work = Work::new();
    let file = "list.blasto";
    let source = r#"fn echo(s: str) -> str !pure { s }
test echo("Tea") == "Tea"
fn main(first:u8,@stdin saved:str,last:bool) {
    print(first);
    print(echo(saved));
    print(last)
}"#;
    fs::write(work.0.join(file), source).unwrap();
    let doc = work.ok(&["doc", file, "--json"]);
    assert!(doc.contains(r#""signature":"fn main(first: u8, @stdin saved: str, last: bool)""#));

    let read = |cmd: &mut Command, bytes: &[u8]| {
        let input = work.0.join("input");
        fs::write(&input, bytes).unwrap();
        cmd.current_dir(&work.0)
            .stdin(fs::File::open(input).unwrap())
            .output()
            .unwrap()
    };
    let cli = || Command::new(env!("CARGO_BIN_EXE_blasto"));
    let args = ["7", "true"];
    let exe = format!("list{}", std::env::consts::EXE_SUFFIX);
    work.ok(&["build", file, "--release", "-o", &exe]);
    let native = || Command::new(work.0.join(&exe));
    let input = b"Milk\r\nBread\0\n";
    for result in [
        read(cli().args(["run", file, "--"]).args(args), input),
        read(native().args(args), input),
    ] {
        assert!(result.status.success(), "{result:?}");
        assert_eq!(result.stdout, b"7\nMilk\r\nBread\0\n\ntrue\n");
    }
    let tests = read(cli().args(["test", file, "--coverage"]), b"\xff");
    assert!(tests.status.success(), "{tests:?}");
    assert!(String::from_utf8_lossy(&tests.stdout).contains("1 of 1 helpers called"));

    // Reject argument errors before reading invalid input.
    for (args, error) in [
        (&["7"][..], "expected argument last"),
        (&["7", "true", "extra"][..], "unexpected extra argument"),
    ] {
        let result = read(native().args(args), b"\xff");
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains(error));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn save_as_publishes_a_new_file_without_overwriting_input_or_source() {
    let work = Work::new();
    let source = include_str!("../examples/pantry.blasto");
    let input = work.0.join("yesterday.json");
    let original = b"[\"Milk\"]\n";
    fs::write(work.0.join("list.blasto"), source).unwrap();
    fs::write(&input, original).unwrap();
    let save = |dest: &str, item: &str| {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&work.0)
            .args(["run", "list.blasto", "--save-as", dest, "--", item])
            .stdin(fs::File::open(&input).unwrap())
            .output()
            .unwrap()
    };
    let done = save("today.json", "Bread");
    assert!(done.status.success() && done.stdout.is_empty(), "{done:?}");
    for path in ["today.json", "yesterday.json", "list.blasto", "missing/out"] {
        let result = save(path, "Soup");
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{path}"
        );
    }
    assert_eq!(fs::read(&input).unwrap(), original);
    assert_eq!(
        fs::read_to_string(work.0.join("list.blasto")).unwrap(),
        source
    );
    assert_eq!(
        fs::read(work.0.join("today.json")).unwrap(),
        b"[\"Milk\",\"Bread\"]\n"
    );
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 3);
    #[cfg(unix)]
    {
        let link = work.0.join("link");
        std::os::unix::fs::symlink("absent.json", &link).unwrap();
        assert!(!save("link", "Tea").status.success());
        assert_eq!(fs::read_link(link).unwrap(), PathBuf::from("absent.json"));
        assert_eq!(fs::read_dir(&work.0).unwrap().count(), 4);
    }
}

#[test]
fn save_as_discards_partial_and_oversize_output() {
    let work = Work::new();
    let source = r#"fn main(fail: bool) {
    if fail {
        print("unfinished");
        let mut list: [str] = [];
        print(list[0]);
    }
    let mut block = "x";
    for i in 0..20 { block = text.join([block, block]); }
    print(block)
}"#;
    // The final print adds a newline to exactly 1 MiB of text.
    fs::write(work.0.join("app.blasto"), source).unwrap();
    work.ok(&["check", "app.blasto"]);
    for action in ["true", "false"] {
        let result = work.output(&["run", "app.blasto", "--save-as", "out", "--", action]);
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{action}"
        );
        assert_eq!(fs::read_dir(&work.0).unwrap().count(), 1);
    }
}

#[test]
fn save_as_requires_a_single_path_and_run() {
    let work = Work::new();
    fs::write(
        work.0.join("app.blasto"),
        include_str!("../examples/hello.blasto"),
    )
    .unwrap();
    for args in [
        &["build", "app.blasto", "--save-as", "out"][..],
        &["run", "app.blasto", "--save-as"],
        &["run", "app.blasto", "--save-as", "out", "--save-as", "next"],
    ] {
        assert!(!work.output(args).status.success(), "{args:?}");
    }
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 1);
}

#[test]
fn stdin_is_only_for_one_string_in_main() {
    let work = Work::new();
    let file = "invalid.blasto";
    for source in [
        "fn main(@stdin n: u8) {}",
        "fn main(@stdinname: str) {}",
        "fn main(@stdin a: str, @stdin b: str) {}",
        "fn echo(@stdin s: str) -> str !pure { s } fn main() {}",
        r#"@GET "/tea" fn tea(@stdin s: str) -> str !pure { s } fn main() {}"#,
    ] {
        fs::write(work.0.join(file), source).unwrap();
        assert!(!work.output(&["check", file]).status.success(), "{source}");
    }
}

#[test]
fn conditional_branches_evaluate_only_the_selected_result() {
    let work = Work::new();
    let file = "branch.blasto";
    fs::write(
        work.0.join(file),
        r#"
        fn choose(left: str, right: str, first: bool) -> str !pure {
            if first { left } else { right }
        }
        fn main(n: i32, first: bool) {
            print(choose("yes", "no", first));
            print(if n == 0 { 0 } else { 42 / n })
        }"#,
    )
    .unwrap();
    assert_eq!(work.ok(&[file, "--", "0", "false"]), "no\n0\n");
    assert_eq!(work.ok(&[file, "--", "-6", "true"]), "yes\n-7\n");
    assert_eq!(
        work.output(&[file, "--", "1", "True"]).status.code(),
        Some(2)
    );
    fs::write(work.0.join(file), "fn main(x:u8,x:bool) {}").unwrap();
    assert!(!work.output(&["check", file]).status.success());
}

#[test]
fn blasto_templates_keep_markup_literal_and_escape_inserted_data() {
    let work = Work::new();
    let file = "home.blasto";
    let source = r##"/// test heading("A&B") == "<h1>A&amp;B</h1>"
fn heading(name: str) -> str { text.join(["<h1>", html.escape(name), "</h1>"]) }
fn main(name: str) {
    print("""<div class="menu">
{hello} // literal</div>""");
    print(heading(name));
    print(json.encode([name, name]));
    print(heading(name))
}"##;
    fs::write(work.0.join(file), source.replace('\n', "\r\n")).unwrap();
    let page = work.ok(&["run", file, "--", "<Q&\"'>"]);
    assert!(page.starts_with("<div class=\"menu\">\n{hello} // literal</div>\n"));
    assert_eq!(
        page.matches("<h1>&lt;Q&amp;&quot;&#39;&gt;</h1>").count(),
        2
    );
    assert!(page.contains(r#"["<Q&\"'>","<Q&\"'>"]"#));
    assert!(work.ok(&["test", file, "--doc"]).contains("1 passed"));
    for bad in [
        r#"text.join([1,2])"#,
        r#"json.encode(1,2)"#,
        r#"html.escape(3)"#,
        r#"text.unknown("test")"#,
        r#""""unclosed"#,
    ] {
        fs::write(work.0.join(file), format!("fn main() {{ print({bad}) }}")).unwrap();
        assert!(!work.output(&["check", file]).status.success(), "{bad}");
    }
}

#[test]
fn html_templates_escape_values_and_render_only_the_selected_branch() {
    let work = Work::new();
    let file = "shops.blasto";
    let source = r#"fn main(shop: str, open: bool) {
        let shops = [shop, "{{ open }}"];
        let count = len(shops);
        print(html.template("<h1>{{ shop }}</h1>"));
        print(html.template("""<p>{{ count }} / {{ open }}</p>
{% if open %}<ul>{% for item in shops %}<li>{{ item }}</li>{% endfor %}</ul>{% else %}Closed{% endif %}"""))
    }"#;
    fs::write(work.0.join(file), source.replace('\n', "\r\n")).unwrap();
    let escaped = "&lt;Q&amp;&quot;&#39;&gt;";
    let literal = "{{ open }}";
    assert_eq!(
        work.ok(&[file, "--", "<Q&\"'>", "true"]),
        format!(
            "<h1>{escaped}</h1>\n<p>2 / true</p>\n<ul><li>{escaped}</li><li>{literal}</li></ul>\n"
        )
    );
    assert_eq!(
        work.ok(&[file, "--", "Tea", "false"]),
        "<h1>Tea</h1>\n<p>2 / false</p>\nClosed\n"
    );
}

#[test]
fn table_cells_escape_text_and_keep_headers_fixed() {
    let work = Work::new();
    let file = "menu.blasto";
    fs::write(
        work.0.join(file),
        r#"fn main(item: str) {
            print(html.template("""<table><caption>Menu</caption>
<thead><tr><th scope="col">Item</th><th scope="col">Price</th></tr></thead>
<tbody><tr><th scope="row">{{ item }}</th><td>$2</td></tr></tbody></table>"""))
        }"#,
    )
    .unwrap();
    assert_eq!(
        work.ok(&[file, "--", "Tea & </th><td>"]),
        r#"<table><caption>Menu</caption>
<thead><tr><th scope="col">Item</th><th scope="col">Price</th></tr></thead>
<tbody><tr><th scope="row">Tea &amp; &lt;/th&gt;&lt;td&gt;</th><td>$2</td></tr></tbody></table>
"#
    );
}

#[test]
fn html_templates_reject_invalid_bindings_and_unsafe_contexts_at_check_time() {
    let work = Work::new();
    let file = "bad.blasto";
    for argument in [
        "shop",
        r#""{{ unknown }}""#,
        r#""{{ shops }}""#,
        r#""{{ text.upper(shop) }}""#,
        r#""{% if shop %}Open{% endif %}""#,
        r#""{% for item in shop %}{{ item }}{% endfor %}""#,
        r#""{% for item in shops %}{{ item }}{% endfor %}{{ item }}""#,
        r#""{% if open %}Open{% endfor %}""#,
        r#""<p>{{ shop </p>""#,
        r#""""<p class="{{ shop }}">Tea</p>""""#,
        r#""<{{ shop }}>""#,
        r#""<script>{{ shop }}</script>""#,
        r#""<style>{{ shop }}</style>""#,
        r#""""<th scope="{{ shop }}">Item</th>""""#,
        r#""<tr><td>{{ shop }}</th></tr>""#,
        r#""<tr>{% if open %}<td>{{ shop }}{% endif %}</td></tr>""#,
        r#""<!-- {{ shop }} -->""#,
    ] {
        let source = format!(
            "fn main(shop: str, open: bool) {{ let shops = [shop]; print(html.template({argument})) }}"
        );
        fs::write(work.0.join(file), source).unwrap();
        let result = work.output(&["check", file, "--json"]);
        assert!(
            !result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains(r#""ok":false"#),
            "{argument}: {result:?}"
        );
    }
}

#[test]
fn template_loops_borrow_items_and_obey_both_limits() {
    let work = Work::new();
    let file = "menu.blasto";
    let path = work.0.join(file);
    let menu = r#"fn main() {
        let flags = [true, false];
        let item = "Outside";
        print(html.template("{% for item in flags %}{% if item %}Yes{% else %}No{% endif %}{% endfor %} {{ item }}"))
    }"#;
    fs::write(&path, menu).unwrap();
    assert_eq!(work.ok(&[file]), "YesNo Outside\n");

    for (body, error) in [
        (
            r#"for n in 0..999999 {}
            print(html.template("{% for item in flags %}Hi{% endfor %}"))"#,
            "loop limit exceeded",
        ),
        (
            r#"let mut message = "&";
            for n in 0..17 { message = text.join([message, message]); }
            print(html.template("{% for item in flags %}{{ message }}{% endfor %}"))"#,
            "text result exceeds 1 MiB",
        ),
    ] {
        fs::write(
            &path,
            format!("fn main() {{ let flags = [true, false]; {body} }}"),
        )
        .unwrap();
        let result = work.output(&[file]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(error));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn blasto_stops_repeated_text_growth() {
    let work = Work::new();
    fs::write(
        work.0.join("grow.blasto"),
        r#"fn main() {
        let mut word = "a";
        for i in 0..30 { word = text.join([word,word]); }
        print(text.bytes(word))
    }"#,
    )
    .unwrap();
    let result = work.output(&["run", "grow.blasto"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("text result exceeds 1 MiB"));
}

#[test]
fn importer_writes_a_checked_program_and_leaves_the_input_unchanged() {
    let work = Work::new();
    let php = include_str!("../examples/migration/typed.php");
    let path = work.0.join("price.php");
    fs::write(&path, php).unwrap();
    let result = work.ok(&["import", "php", "price.php"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), php);
    assert!(result.contains("fn due(cents: i64, pct: i64) -> i64 !pure"));
    let app = result.replace(
        "fn main() {}",
        "fn main(cents:i64, pct:i64) {print(due(cents,pct))}",
    );
    fs::write(work.0.join("converted.blasto"), app).unwrap();
    assert_eq!(work.ok(&["converted.blasto", "--", "101", "50"]), "50\n");
    fs::write(&path, format!("{php}\necho 1;")).unwrap();
    let bad = work.output(&["import", "php", "price.php", "--json"]);
    assert!(!bad.status.success() && bad.stderr.is_empty());
    assert!(String::from_utf8_lossy(&bad.stdout).contains(r#""code":"import""#));
}

#[test]
fn server_build_rejects_invalid_flags_and_files_before_invoking_cargo() {
    let work = Work::new();
    let file = "none.blasto";
    fs::write(work.0.join(file), "fn main(){}").unwrap();
    for args in [
        vec!["serve", file, "--watch-ms"],
        vec!["serve", file, "--watch-ms", "+1"],
        vec!["serve", file, "--watch-ms", "0"],
        vec!["serve", file, "--watch-ms", "3", "--watch-ms", "4"],
        vec!["build", file, "--watch-ms", "3"],
        vec!["serve", file, "--port", "65536"],
        vec!["serve", file, "--port", "0", "--port", "1"],
        vec!["build", file, "--emit=server", "--target", "wasm32-wasip1"],
        vec!["build", file, "--emit=server"],
    ] {
        assert!(!work.output(&args).status.success(), "{args:?}");
    }
}

#[test]
fn live_hotfix_requires_a_complete_offline_request_and_an_interactive_terminal() {
    let work = Work::new();
    fs::write(
        work.0.join("web.blasto"),
        include_str!("../examples/web.blasto"),
    )
    .unwrap();
    let trial = [
        "--live-hotfix",
        "--function",
        "price",
        "--reply",
        "reply.json",
        "--hidden-tests",
        "extra.tests",
    ];
    for missing in [0..1, 1..3, 3..5, 5..7] {
        let mut args = trial.to_vec();
        args.drain(missing);
        let result = work.output(&[&["serve", "web.blasto"][..], &args].concat());
        assert!(!result.status.success() && result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("requires --live-hotfix"));
    }
    for invalid in [
        "--live-hotfix",
        "--apply",
        "--remote",
        "--model",
        "--isolate",
        "--json",
    ] {
        let args = [&["serve", "web.blasto"][..], &trial, &[invalid]].concat();
        let result = work.output(&args);
        assert!(!result.status.success() && result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("unexpected argument"));
    }
    let result = work.output(&[&["serve", "web.blasto"][..], &trial].concat());
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("interactive terminal"));
    assert!(!work.0.join("target").exists());
}

// A CGI host provides one request as environment variables and reads stdout.
fn check_cgi(request: &mut Command, status: u16, json: &str) {
    let output = request.output().unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    let response = String::from_utf8(output.stdout).unwrap();
    let (head, body) = response
        .split_once("\r\n\r\n")
        .expect("CGI header terminator");
    let headers: Vec<_> = head.split("\r\n").collect();
    assert!(
        headers
            .iter()
            .any(|h| h.starts_with(&format!("Status: {status} "))),
        "{response}"
    );
    assert!(headers.contains(&"Content-Type: application/json; charset=utf-8"));
    assert!(headers.contains(&"Cache-Control: no-store"));
    assert!(headers.contains(&"X-Content-Type-Options: nosniff"));
    let length = format!("Content-Length: {}", body.len());
    assert!(headers.contains(&length.as_str()));
    assert_eq!(headers.contains(&"Allow: GET"), status == 405);
    assert_eq!(body, format!("{json}\n"));
}

#[test]
fn cgi_serves_one_request_with_the_declared_routes_and_limits() {
    let work = Work::new();
    let file = "shop.blasto";
    let name = format!("shop.cgi{}", std::env::consts::EXE_SUFFIX);
    fs::write(
        work.0.join(file),
        r#"
@GET "/" -> message
fn hello() -> str !pure { "Café \"shop\"\nOpen" }
@GET "/seats" (guests <= 8) -> seats
fn seats(guests: u8, staff: u8) -> u16 !pure { u16(guests) + u16(staff) }
@GET "/split" -> share
fn split(count: u8) -> u8 !pure { 12 / count }
fn main() { print("main must not run") }
"#,
    )
    .unwrap();
    work.ok(&["build", file, "--release", "--emit=cgi", "-o", &name]);
    let request = || {
        let mut command = Command::new(work.0.join(&name));
        command
            .env_clear()
            .current_dir(&work.0)
            .env("REQUEST_METHOD", "GET")
            .env("SCRIPT_NAME", "/cgi-bin/shop.cgi");
        command
    };
    let welcome = r#"{"message":"Café \"shop\"\nOpen"}"#;
    check_cgi(&mut request(), 200, welcome);
    check_cgi(
        request()
            .env("PATH_INFO", "")
            .env("REQUEST_URI", "/cgi-bin/shop.cgi"),
        200,
        welcome,
    );
    check_cgi(
        request().env("PATH_INFO", "/").env("CONTENT_LENGTH", "0"),
        200,
        welcome,
    );
    check_cgi(
        request()
            .env("PATH_INFO", "/seats")
            .env("QUERY_STRING", "staff=1&guests=08")
            .env("REQUEST_URI", "/cgi-bin/shop.cgi/seats?staff=1&guests=08"),
        200,
        r#"{"seats":9}"#,
    );
    check_cgi(
        request().env("PATH_INFO", "/missing"),
        404,
        r#"{"error":"not_found"}"#,
    );
    check_cgi(
        request().env("REQUEST_METHOD", "POST"),
        405,
        r#"{"error":"method_not_allowed"}"#,
    );
    check_cgi(
        request()
            .env("PATH_INFO", "/split")
            .env("QUERY_STRING", "count=0"),
        500,
        r#"{"error":"calculation_failed"}"#,
    );
    check_cgi(
        request()
            .env("PATH_INFO", "/split")
            .env("QUERY_STRING", "count=3"),
        200,
        r#"{"share":4}"#,
    );

    let bad = r#"{"error":"invalid_request"}"#;
    check_cgi(request().env_remove("REQUEST_METHOD"), 400, bad);
    for uri in [
        "/cgi-bin/shop.cgi/%73plit?count=3",
        "/cgi-bin/shop.cgi/split?count=4",
    ] {
        check_cgi(
            request()
                .env("PATH_INFO", "/split")
                .env("QUERY_STRING", "count=3")
                .env("REQUEST_URI", uri),
            400,
            bad,
        );
    }
    for (key, value) in [
        ("CONTENT_LENGTH", "1"),
        ("CONTENT_LENGTH", "-1"),
        ("HTTP_TRANSFER_ENCODING", "chunked"),
        ("TRANSFER_ENCODING", "chunked"),
        ("PATH_INFO", "/%73eats"),
        ("PATH_INFO", "/../seats"),
        ("PATH_INFO", "//seats"),
        ("PATH_INFO", "seats"),
        ("REQUEST_URI", "/cgi-bin/shop.cgi/wrong"),
    ] {
        check_cgi(request().env(key, value), 400, bad);
    }
    for query in [
        "guests=5",
        "guests=9&staff=1",
        "guests=5&staff=256",
        "guests=5&staff=-1",
        "guests=5&staff=1&staff=2",
        "guests=5&staff=1&extra=0",
        "guests=%35&staff=1",
        "guests=5&staff=",
        "guests=5&staff=1&",
        &format!("guests={}&staff=1", "0".repeat(8193)),
    ] {
        check_cgi(
            request()
                .env("PATH_INFO", "/seats")
                .env("QUERY_STRING", query),
            400,
            bad,
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        check_cgi(
            request().env("QUERY_STRING", std::ffi::OsStr::from_bytes(b"\xff")),
            400,
            bad,
        );
    }
}

#[test]
fn cgi_build_rejects_invalid_flags_and_keeps_the_previous_binary() {
    let work = Work::new();
    let file = "service.blasto";
    let path = work.0.join(file);
    let dest = work.0.join("service.cgi");
    fs::write(&dest, "original").unwrap();
    let input = r#"@GET "/" fn hello() -> u8 !pure { 1 } fn main() {}"#;
    fs::write(&path, input).unwrap();
    work.ok(&["build", file, "--emit=cgi"]);
    assert!(work.0.join("target/blasto/debug/service.cgi").is_file());
    fs::write(work.0.join("service.txt"), input).unwrap();
    assert!(!work
        .output(&["build", "service.txt", "--emit=cgi"])
        .status
        .success());
    assert!(!work
        .output(&["build", file, "--emit=cgi", "-o", "output.blasto"])
        .status
        .success());
    assert!(!work.0.join("output.blasto").exists());
    let build = ["build", file, "--emit=cgi", "-o", "service.cgi"];
    for extra in [
        &["--target", "wasm32-wasip1"][..],
        &["--emit=server"],
        &["--port", "3000"],
        &["--watch-ms", "100"],
        &["--function", "hello"],
    ] {
        assert!(
            !work.output(&[&build[..], extra].concat()).status.success(),
            "{extra:?}"
        );
    }
    for source in [
        "fn main() {}",
        r#"@GET "/" fn hello() -> u8 !pure { 1 } fn main() { print(unknown) }"#,
    ] {
        fs::write(&path, source).unwrap();
        assert!(!work.output(&build).status.success());
        assert_eq!(fs::read_to_string(&dest).unwrap(), "original");
    }
}

#[test]
fn worker_build_rejects_invalid_inputs_without_overwriting_files() {
    let work = Work::new();
    fs::write(work.0.join("empty.blasto"), "fn main() {}").unwrap();
    let out = work.output(&["build", "empty.blasto", "--emit=worker", "-o", "bundle"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no @GET routes"));
    assert!(!work.0.join("bundle").exists());
    fs::write(
        work.0.join("service.blasto"),
        include_str!("../examples/web.blasto"),
    )
    .unwrap();
    fs::create_dir(work.0.join("bundle")).unwrap();
    fs::write(work.0.join("bundle/worker.mjs"), "keep me").unwrap();
    let out = work.output(&["build", "service.blasto", "--emit=worker", "-o", "bundle"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("new directory"));
    assert_eq!(
        fs::read_to_string(work.0.join("bundle/worker.mjs")).unwrap(),
        "keep me"
    );
    let out = work.output(&[
        "build",
        "service.blasto",
        "--emit=worker",
        "--target",
        "x86_64-unknown-linux-gnu",
    ]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("wasm32-wasip1"));
}

#[test]
fn isolated_checks_cannot_go_online_or_edit_source() {
    let work = Work::new();
    for args in [
        &["fix", "--isolate", "--model", "demo", "--json"][..],
        &[
            "fix",
            "--isolate",
            "--reply",
            "saved.json",
            "--apply",
            "--json",
        ],
        &["fix", "--reply", "--isolate", "--json"],
        &["fix", "--model", "--isolate", "--json"],
        &[
            "fix",
            "--function",
            "--isolate",
            "--reply",
            "saved.json",
            "--json",
        ],
        &["run", "--isolate"],
        &["test", "--isolate", "--isolate", "--json"],
        &["replay", "--isolate", "--json"],
        &[
            "replay",
            "--isolate",
            "--function",
            "total",
            "--model",
            "demo",
            "--json",
        ],
        &[
            "replay",
            "--isolate",
            "--function",
            "total",
            "--hidden-tests",
            "private",
            "--json",
        ],
        &[
            "replay",
            "--isolate",
            "--function",
            "total",
            "--reply",
            "answer",
            "--apply",
            "--json",
        ],
    ] {
        let result = work.output(args);
        assert!(!result.status.success());
        if args.contains(&"--json") {
            assert!(String::from_utf8_lossy(&result.stdout).contains(r#""code":"usage""#));
        }
    }
    if !cfg!(feature = "bundled-sdk") {
        for args in [
            &["test", "--isolate", "--json"][..],
            &[
                "replay",
                "--isolate",
                "--function",
                "total",
                "--offline",
                "--json",
            ],
            &[
                "replay",
                "--isolate",
                "--function",
                "total",
                "--reply",
                "answer",
                "--json",
            ],
        ] {
            let result = work.output(args);
            assert!(!result.status.success());
            assert!(String::from_utf8_lossy(&result.stdout).contains(r#""code":"isolation""#));
        }
    }
}

#[test]
fn model_choice_is_private_and_always_opt_in() {
    let work = Work::new();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&work.0)
            .env("HOME", &work.0)
            .env("USERPROFILE", &work.0)
            .env("OPENAI_API_KEY", "fixture-key")
            .args(args)
            .output()
            .unwrap()
    };
    let file = work.0.join(".blasto/ai");
    assert!(!run(&["fix", "--configured"]).status.success());
    assert!(!file.exists());
    for (name, model) in [
        ("ollama", "qwen2.5-coder:7b"),
        ("gemini", "gemini-demo"),
        ("anthropic", "claude-demo"),
        ("openai", "demo"),
    ] {
        let out = run(&["connect", "ai", name, model]);
        assert!(out.status.success(), "{out:?}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("fixture-key"));
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!("{name}\n{model}\n")
        );
    }
    for (name, model) in [
        ("other", "demo"),
        ("ollama", "demo:cloud"),
        ("ollama", "http://invalid"),
        ("openai", "sk-example"),
        ("gemini", "AIzaExample"),
        ("anthropic", "invalid\nkey"),
    ] {
        let out = run(&["connect", "ai", name, model]);
        assert!(!out.status.success());
        assert!(!String::from_utf8_lossy(&out.stderr).contains(model));
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "openai\ndemo\n");
    assert!(String::from_utf8_lossy(&run(&["fix"]).stderr).contains("--model"));
    for flags in [
        &["--model", "demo"][..],
        &["--remote", "openai"],
        &["--provider", "ollama"],
        &["--isolate"],
        &["--port", "1234"],
        &["--reply", "response.json"],
        &["--configured"],
    ] {
        let mut args = vec!["fix", "--configured"];
        args.extend(flags);
        let out = run(&args);
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("--configured"));
    }
    assert!(!run(&["replay", "--configured"]).status.success());
    #[cfg(unix)]
    {
        use std::os::unix::fs::{symlink, PermissionsExt};
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(file.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        let invalid = run(&["fix", "--configured"]);
        assert!(String::from_utf8_lossy(&invalid.stderr).contains("only you"));
        let target = work.0.join("other");
        fs::rename(&file, &target).unwrap();
        symlink(&target, &file).unwrap();
        assert!(!run(&["connect", "ai", "ollama", "demo"]).status.success());
        assert_eq!(fs::read_to_string(target).unwrap(), "openai\ndemo\n");
    }
}

#[cfg(unix)]
#[test]
fn github_status_hides_credentials_and_login_needs_a_terminal() {
    use std::os::unix::fs::PermissionsExt;
    let work = Work::new();
    let gh = work.0.join("gh");
    fs::write(
        &gh,
        r#"#!/bin/sh
echo "$*" >> calls
echo private-status-output >&2
echo private-status-output
[ "$*" = "auth status --hostname github.com" ] || exit 11
[ -z "$GH_TOKEN$GITHUB_TOKEN$OPENAI_API_KEY$BLASTO_REMOTE_KEY$BLASTO_ALERT_TOKEN$GH_DEBUG" ] || exit 12
[ -f logged-in ]
"#,
    )
    .unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o700)).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&work.0)
            .env("PATH", &work.0)
            .env("GH_TOKEN", "fixture")
            .env("GITHUB_TOKEN", "fixture")
            .env("OPENAI_API_KEY", "fixture")
            .env("BLASTO_REMOTE_KEY", "fixture")
            .env("BLASTO_ALERT_TOKEN", "fixture")
            .env("GH_DEBUG", "api")
            .args(["connect", "github"])
            .output()
            .unwrap()
    };
    let out = run();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("terminal"));
    fs::write(work.0.join("logged-in"), "").unwrap();
    let out = run();
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("private-status-output"));
    assert_eq!(
        fs::read_to_string(work.0.join("calls")).unwrap(),
        "auth status --hostname github.com\n".repeat(2)
    );
}

#[test]
fn reading_prompt_uses_parsed_names_and_quotes_inputs_without_running_code() {
    let work = Work::new();
    let source = concat!(
        "// fn main(wrong: str) {}\n",
        "fn main(\n  name: str, // customer\n  extra: i8, paid: bool, code: u64) {\n",
        "    print(name);\n    fail(\"never run\");\n}\n"
    );
    fs::write(work.0.join("demo.blasto"), source).unwrap();
    let data = work.ok(&[
        "doc",
        "--read-prompt",
        "demo.blasto",
        "--json",
        "--",
        "Lee\n\"茶\"",
        "-03",
        "true",
        "+18446744073709551615",
    ]);
    let answer: serde_json::Value = serde_json::from_str(&data).unwrap();
    let question = format!("{source}name = \"Lee\\n\\\"茶\\\"\"\nextra = -3\npaid = true\ncode = 18446744073709551615\nOutput:");
    assert_eq!(
        answer,
        serde_json::json!({
            "schema":"blasto.read-prompt.v1", "ok":true, "messages":[
                {"role":"system", "content":include_str!("../benchmarks/open-model/contexts/reading.txt")},
                {"role":"user", "content":question}
            ]
        })
    );
    fs::write(
        work.0.join("demo.blasto"),
        "fn main(value: str) { print(value) }",
    )
    .unwrap();
    let prompt = work.ok(&[
        "doc",
        "--json",
        "demo.blasto",
        "--read-prompt",
        "--",
        "--json",
    ]);
    let answer: serde_json::Value = serde_json::from_str(&prompt).unwrap();
    assert!(answer["messages"][1]["content"]
        .as_str()
        .unwrap()
        .contains("value = \"--json\""));
    fs::write(work.0.join("demo.blasto"), "fn main() {}").unwrap();
    let prompt = work.ok(&["doc", "--json", "demo.blasto", "--read-prompt"]);
    let answer: serde_json::Value = serde_json::from_str(&prompt).unwrap();
    assert_eq!(answer["messages"][1]["content"], "fn main() {}\nOutput:");
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), 1);
}

#[test]
fn reading_prompt_rejects_bad_inputs_and_incompatible_modes() {
    let work = Work::new();
    for (source, inputs, error) in [
        ("fn main(n: u8) {}", &["256"][..], "inputs"),
        ("fn main(n: u8) {}", &["-1"], "inputs"),
        ("fn main(n: i8) {}", &["-129"], "inputs"),
        ("fn main(ok: bool) {}", &["yes"], "inputs"),
        ("fn main(a: str) {}", &[], "inputs"),
        ("fn main() {}", &["extra"], "inputs"),
        ("fn main(@stdin data: str) {}", &[], "inputs"),
        ("fn main() { print(missing) }", &[], "compile"),
    ] {
        fs::write(work.0.join("demo.blasto"), source).unwrap();
        let out = work.output(
            &[
                &["doc", "--read-prompt", "--json", "demo.blasto", "--"][..],
                inputs,
            ]
            .concat(),
        );
        assert!(!out.status.success(), "{source}");
        let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(data["code"], error, "{source}");
        assert!(data.get("messages").is_none());
    }
    for args in [
        &["doc", "--read-prompt", "--json"][..],
        &["doc", "--read-prompt", "demo.blasto"],
        &["doc", "--read-prompt", "demo.blasto", "--", "--json"],
        &[
            "doc",
            "--read-prompt",
            "demo.blasto",
            "--json",
            "--agent=read",
        ],
        &[
            "doc",
            "--read-prompt",
            "demo.blasto",
            "--json",
            "--builtins",
        ],
        &["doc", "--read-prompt", "demo.blasto", "--json", "--openapi"],
        &[
            "doc",
            "--read-prompt",
            "demo.blasto",
            "--json",
            "--affected",
            "f",
        ],
        &[
            "doc",
            "--read-prompt",
            "demo.blasto",
            "--json",
            "--read-prompt",
        ],
    ] {
        let out = work.output(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("usage") || !out.stderr.is_empty());
    }
}

#[test]
fn print_keeps_spaces_literal_braces_and_argument_order() {
    let work = Work::new();
    let source = r#"fn next(n: u32) -> u32 { n + 1 }
fn main(name: str, stop: u32) {
    print(text.trim(name), ": ", next(stop), "/", stop, " ", stop > 0);
    print(name, name);
    print("{", "{}", "}", "🚲", "");
    print("done")
}"#;
    fs::write(work.0.join("main.blasto"), source).unwrap();
    let expected = "Bus: 4/3 true\n Bus  Bus \n{{}}🚲\ndone\n";
    for flags in [&[][..], &["--release"][..]] {
        let mut args = vec!["run", "main.blasto"];
        args.extend_from_slice(flags);
        args.extend(["--", " Bus ", "3"]);
        assert_eq!(work.ok(&args), expected);
    }
    let repeated = vec!["1"; 64].join(", ");
    let many = format!("fn main() {{ print({repeated}) }}");
    fs::write(work.0.join("main.blasto"), many).unwrap();
    assert_eq!(work.ok(&["run", "main.blasto"]), "1".repeat(64) + "\n");
}

#[test]
fn print_checks_each_value_and_rejects_empty_or_excess_arguments() {
    let work = Work::new();
    let too_many = vec!["1"; 65].join(", ");
    for broken in [
        "",
        ", 1",
        "1,",
        "1,,2",
        "1 2",
        "1, missing",
        "1, [1, 2]",
        &too_many,
    ] {
        let source = format!("fn main() {{\n    print({broken})\n}}");
        fs::write(work.0.join("main.blasto"), &source).unwrap();
        let result = work.output(&["check", "main.blasto", "--json", "--suggest"]);
        assert!(!result.status.success(), "{broken}");
        let info: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(info["ok"], false);
        assert!(info.get("edits").is_none(), "{info}");
        if broken == too_many {
            assert!(info["message"].as_str().unwrap().contains("64"));
        }
    }
}

#[test]
fn typed_locals_work_with_main_inputs_and_pure_helpers() {
    let work = Work::new();
    let file = "total.blasto";
    let source = r#"fn total(count: u32) -> u32 !pure {
    let price: u32 = 3;
    let mut sum: u32 = 0;
    for i in 0..count {
        sum = sum + price;
    }
    sum
}
test total(2) == 6
fn main(name: str, count: u32) {
    let amount: u32 = total(count);
    let ready: bool = amount > 0;
    let label: str = if ready { name } else { "Empty" };
    print(label, " ", amount, " ", ready)
}"#;
    fs::write(work.0.join(file), source).unwrap();
    assert_eq!(work.ok(&["run", file, "--", "茶", "4"]), "茶 12 true\n");
    assert_eq!(
        work.ok(&["run", file, "--release", "--", "Tea", "0"]),
        "Empty 0 false\n"
    );
    assert_eq!(work.ok(&["test", file]), "1 passed, 0 failed\n");
}

#[test]
fn typed_locals_allow_shadowing_reuse_and_both_kinds_of_list() {
    let work = Work::new();
    let source = r#"fn main() {
    let mut = 3;
    let mut: u16 = mut + 1;
    let mut prices: [u16] = [];
    prices.push(mut);
    let fixed = [mut, prices[0]];
    let mut name: str = text.trim(" Tea ");
    let original: str = name;
    let mut changed: bool = false;
    if name == "Tea" {
        name = text.upper(name);
        changed = name != original;
    }
    if changed {
        let name: u16 = fixed[0] + fixed[1];
        print(name)
    }
    print(original, " ", name)
}"#;
    fs::write(work.0.join("prices.blasto"), source).unwrap();
    assert_eq!(work.ok(&["prices.blasto"]), "8\nTea TEA\n");
}

#[test]
fn typed_locals_constrain_integer_literals_at_each_width() {
    let work = Work::new();
    let source = r#"fn main() {
    let a: u8 = 255;
    let b: u16 = 65535;
    let c: u32 = 4294967295;
    let d: u64 = 18446744073709551615;
    let e: i8 = -128;
    let f: i16 = -32768;
    let g: i32 = -2147483648;
    let h: i64 = -9223372036854775808;
    print(a, " ", b, " ", c, " ", d);
    print(e, " ", f, " ", g, " ", h)
}"#;
    fs::write(work.0.join("limits.blasto"), source).unwrap();
    assert_eq!(
        work.ok(&["limits.blasto"]),
        "255 65535 4294967295 18446744073709551615\n-128 -32768 -2147483648 -9223372036854775808\n"
    );
}

#[test]
fn typed_locals_reject_unsupported_types_mismatches_and_out_of_range_values() {
    let work = Work::new();
    for (body, code, line) in [
        ("let x: f64 = 1;", "parse", 3),
        ("let x: Item = Item(price: 1);", "parse", 3),
        ("let mut x: Item = Item(price: 1);", "parse", 3),
        ("let x: [u8] = [1];", "parse", 3),
        ("let x: u8 = [1];", "compile", 3),
        ("let x: str = false;", "compile", 3),
        ("let mut x: bool = 1;", "compile", 3),
        (r#"let x: u8 = "3";"#, "compile", 3),
        ("let x: u16 = n;", "compile", 3),
        ("let x: u8 = 256;", "compile", 3),
        ("let mut x: i8 = -129;", "compile", 3),
        ("let x: u32 = -1;", "compile", 3),
        ("let x: u8 = 1;\nlet y: u16 = x;", "compile", 4),
        ("let mut x: u8 = 1;\nx = 256;", "compile", 4),
        ("let x: bool = true;\nx = false;", "compile", 4),
    ] {
        let source = format!("record Item {{ price: u8 }}\nfn main(n: u8) {{\n{body}\n}}");
        fs::write(work.0.join("bad.blasto"), source).unwrap();
        let result = work.output(&["check", "bad.blasto", "--json"]);
        assert!(!result.status.success(), "{body}");
        let error: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(error["code"], code, "{body}: {error}");
        assert_eq!(error["line"], line, "{body}: {error}");
    }
}
