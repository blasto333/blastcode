//! Apply check's suggestions in a test client without running any program.
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn check(source: &str, suggest: bool, status: i32) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto edits {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("cart.blasto");
    fs::write(&path, source).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
    cmd.current_dir(&dir).arg("check");
    if suggest {
        cmd.arg("--suggest");
    }
    let output = cmd.args(["--json", "cart.blasto"]).output().unwrap();
    let contents = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(contents, source);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[derive(Deserialize)]
struct Edit {
    start: usize,
    end: usize,
    replace: String,
}

fn suggestions(source: &str) -> Vec<Edit> {
    let ordinary = check(source, false, 1);
    assert!(ordinary.get("edits").is_none());
    let mut suggested = check(source, true, 1);
    let edits = suggested.as_object_mut().unwrap().remove("edits");
    assert_eq!(suggested, ordinary);
    serde_json::from_value(edits.unwrap_or_else(|| json!([]))).unwrap()
}

fn assert_rewrite(source: &str, expected: &str, count: usize) {
    let mut edits = suggestions(source);
    assert_eq!(edits.len(), count);
    edits.sort_by_key(|edit| edit.start);
    let mut fixed = String::new();
    let mut cursor = 0;
    for edit in edits {
        assert!(cursor <= edit.start && edit.start <= edit.end);
        // Every span refers to the original UTF-8 bytes, even after a longer replacement.
        fixed.push_str(&source[cursor..edit.start]);
        fixed.push_str(&edit.replace);
        cursor = edit.end;
    }
    fixed.push_str(&source[cursor..]);
    assert_eq!(fixed, expected);
    assert_eq!(check(&fixed, false, 0), json!({"ok": true}));
}

#[test]
fn updates_preserve_utf8_crlf_comments_and_strings() {
    let source = concat!(
        "function main(): void {\r\n",
        "    let total = 5;\r\n",
        "    const price = 3;\r\n",
        "    console.log(\"café total += 8; name.strip()\"); // total -= 2; prices.len()\r\n",
        "    total += price;\r\n",
        "    total -= 1;\r\n",
        "    const label = \" Total \";\r\n",
        "    console.log(label.strip(), total);\r\n",
        "}\r\n",
    );
    let expected = source.replace("label.strip()", "label.trim()");
    assert_rewrite(source, &expected, 1);
    assert_eq!(check(&expected, true, 0), json!({"ok":true}));
}

#[test]
fn suggest_functions_only_for_unknown_methods() {
    let source = r#"function menu.label(): string { return "Tea"; }
function main(): void {
    const name = menu.label();
    const suffix = "ea";
    const prices = [3, 4];
    console.log(name.strip());
    console.log(name.ends_with(suffix));
    console.log(prices.len());
}"#;
    let expected = source
        .replace("name.strip()", "name.trim()")
        .replace("name.ends_with(suffix)", "name.endsWith(suffix)")
        .replace("prices.len()", "prices.length");
    assert_rewrite(source, &expected, 3);
    assert_eq!(check(&expected, true, 0), json!({"ok": true}));
}

#[test]
fn suggest_ascii_case_calls_without_rewriting_helpers_or_comments() {
    let source = r#"function main(name: string, menu: string): void {
    console.log("café name.lower()", menu.lower());
    console.log(name.upper(), name.lower()); // name.upper()
}
function menu.lower(): string { return "Tea"; }"#;
    let expected = source.replace(
        "console.log(name.upper(), name.lower());",
        "console.log(name.toUpperCase(), name.toLowerCase());",
    );
    assert_rewrite(source, &expected, 2);
    for method in ["lower", "upper"] {
        let program =
            format!("function main(city: string): void {{ console.log(city.{method}()); }}");
        let report = check(&program, false, 1);
        let hint = report["hint"].as_str().unwrap();
        assert!(
            hint.contains("name.toLowerCase()")
                && hint.contains("name.toUpperCase()")
                && hint.contains("ASCII")
        );
        assert!(!hint.contains("city"));
        assert!(report["docs"]
            .as_str()
            .unwrap()
            .ends_with("#text-functions"));
    }
}

#[test]
fn count_text_and_withhold_imprecise_or_commented_edits() {
    let source = r#"function main(note: string): void {
    console.log("café note.len()", note.len()); // note.bytes()
    console.log(note.length(), note.chars(), note.bytes());
}"#;
    let expected = source
        .replace(", note.len()", ", note.length")
        .replace("console.log(note.length(),", "console.log(note.length,");
    assert_rewrite(source, &expected, 2);
    for program in [
        "function main(s: string): void { console.log(s.chars().count(1)); }",
        "function main(s: string): void { console.log(s.chars(1).count()); }",
        "function main(s: string): void { console.log(s.chars() // keep\n.count()); }",
        "function main(s: string): void { console.log(s.bytes().count(// keep\n)); }",
        "function main(s: u32): void { console.log(s.len()); }",
        "function main(s: string): void { console.log(s.len()); console.log(missing); }",
        "test(s.len() === 1); function main(s: string): void {}",
        "function main(s: string): void { console.log(s.len(1)); } function s.len(): i64 { return 1; }",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
}

#[test]
fn repeat_is_a_normal_method_and_never_needs_a_rewrite() {
    for program in [
        "function main(s: string): void { console.log(s.repeat(0), s.repeat(12)); }",
        "function main(s: string): void { console.log(s.repeat(-1)); }",
        "function main(s: string): void { console.log(s.repeat(1 + 2)); }",
        "function main(s: string): void { console.log(s.repeat(// keep\n3)); }",
        "function main(s: string, n: i64): void { console.log(s.repeat(n)); }",
    ] {
        assert_eq!(check(program, true, 0), json!({"ok":true}));
    }
    for program in [
        "function main(s: string): void { console.log(s.repeat()); }",
        "function main(s: u32): void { console.log(s.repeat(3)); }",
        "function main(s: string): void { console.log(s.repeat(3)); console.log(bad); }",
        "test(s.repeat(3) === 3); function main(s: string): void {}",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
}

#[test]
fn skip_invalid_or_ambiguous_case_calls() {
    for source in [
        "function main(n: u32): void { console.log(n.lower()); }",
        "function main(s: string): void { console.log(s.upper(s)); }",
        "function main(s: string): void { console.log(s.lower(// keep this\n)); }",
        "function main(s: string): void { console.log(s.to_lowercase()); }",
        "function main(s: string): void { console.log(s.upper()); console.log(missing); }",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn withhold_all_edits_when_the_whole_file_would_still_fail() {
    for source in [
        "function main(): void { const total = 2; total += 1; }",
        "function main(): void { let n = 1; n += 1; console.log(missing); }",
        "function main(): void { const price = 1; console.log(price.trim()); }",
        "function main(): void { let n = 1; n -= 1; const m = 2; m += 1; }",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn preserve_declared_functions_and_leave_tests_alone() {
    let code = r#"function main(): void {
    const name = menu.label();
    const prefix = "T";
    console.log(name.starts_with(prefix));
}
function menu.label(): string { return "Tea"; }"#;
    assert_rewrite(
        code,
        &code.replace("name.starts_with(prefix)", "name.startsWith(prefix)"),
        1,
    );
    for code in [
        "function main(): void { const prices = [1, 2]; console.log(prices.len()); } function prices.len(): string { return 77; }",
        "test(item.trim() === \"Tea\"); function main(): void { const item = \"Tea\"; console.log(item.trim()); }",
        "function main(): void { const x = 9; x -= 2 + 3; console.log(x); }",
    ] {
        assert!(suggestions(code).is_empty(), "{code}");
    }
}

#[test]
fn valid_text_and_integer_addition_never_need_a_rewrite() {
    let source = r#"function main(code: string, count: u32): void {
    console.log(count + 1);
    console.log("Gate " + code); // Keep "A" + code
    console.log(code + " → " + code);
    console.log("A+B" + "C");
}"#;
    assert_eq!(check(source, true, 0), json!({"ok": true}));
}

#[test]
fn text_calls_preserve_escaped_literals_and_declared_helpers() {
    let source = r#"function main(line: string, word: string): void {
    console.log(menu.contains("Tea"));
    console.log(line.contains(word));
    console.log(line.starts_with("A, B"));
    console.log(line.ends_with("\""));
    console.log(line.replaceAll("(", word));
    console.log(line.replaceAll(word, "é"));
}
function menu.contains(item: string): boolean { return item === "Tea"; }"#;
    let expected = source
        .replace("line.contains(word)", "line.includes(word)")
        .replace(r#"line.starts_with("A, B")"#, r#"line.startsWith("A, B")"#)
        .replace(r#"line.ends_with("\"")"#, r#"line.endsWith("\"")"#);
    assert_rewrite(source, &expected, 3);
}

#[test]
fn single_quoted_strings_are_checked_without_rewriting_values() {
    let source = r#"function main(box: string): void {
    console.log("café ", box.replaceAll('_', ' ')); // box.replaceAll('_', ' ')
    console.log(box.replaceAll(',','('));
    console.log(box.starts_with('é'));
}"#;
    let expected = source.replace("box.starts_with('é')", "box.startsWith('é')");
    assert_rewrite(source, &expected, 1);
    // A JavaScript replace call changes just the first match. Do not
    // guess that a caller wanted replaceAll instead.
    for source in [
        r#"function main(box: string): void { console.log(box.replace('ab', ' ')); }"#,
        r#"function main(box: string): void { console.log(box.replace('\n', ' ')); }"#,
        r#"function main(box: string): void { console.log(box.replace('"', ' ')); }"#,
        r#"function main(box: string): void { console.log(box.replace('é', ' ')); }"#,
        r#"function main(box: string): void { console.log(box.replace('_', " ")); }"#,
        r#"function main(box: string): void { console.log(box.replace('_', ' ', 'x')); }"#,
        r#"function main(box: string): void { console.log(box.replace('_', // keep
            ' ')); }"#,
        r#"function main(box: string): void { console.log(box.replace(// keep
            '_', ' ')); }"#,
        r#"function main(box: u32): void { console.log(box.replace('_', ' ')); }"#,
        r#"test(box.replace('_', ' ') === " "); function main(): void {}"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn accept_text_addition_in_tests_and_across_comments() {
    for source in [
        r#"function main(a: string, b: string): void { console.log(a + b); }"#,
        r#"function main(a: string): void { console.log(a + // keep this
            "test"); }"#,
        r#"function main(a: string): void { console.log(a // keep this
            + "test"); }"#,
        r#"test("A" + "B" === "AB"); function main(): void {}"#,
    ] {
        assert_eq!(check(source, true, 0), json!({"ok": true}));
    }
}

#[test]
fn skip_mixed_addition_and_calls_that_could_drop_comments_or_change_tests() {
    for source in [
        r#"function main(a: string): void { console.log("hi" + a - "x"); }"#,
        r#"function main(a: string): void { console.log(a.replace("x", // keep this
            "y")); }"#,
        r#"function main(a: string): void { console.log(a.contains(a.toLowerCase())); }"#,
        r#"function main(a: string): void { console.log(a.contains("x", "y")); }"#,
        r#"function main(n: u32): void { console.log("Gate " + n); }"#,
        r#"function main(n: u32): void { console.log(n + " dollars"); }"#,
        r#"function main(b: boolean): void { console.log("Ready? " + b); }"#,
        r#"function main(n: u32): void { console.log(n.contains("Tea")); }"#,
        r#"function main(a: string): void { console.log("hi" + a); console.log(missing); }"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn literal_join_respects_the_array_item_limit() {
    let parts = ["\"a\""; 65];
    let program = |n| {
        format!(
            "function main(): void {{ console.log([{}].join(\"\")); }}",
            parts[..n].join(", ")
        )
    };
    assert_eq!(check(&program(64), true, 0), json!({"ok": true}));
    assert!(suggestions(&program(65)).is_empty());
}

#[test]
fn declared_helpers_do_not_spend_the_edit_budget() {
    let program = |n| {
        format!(
            "function main(): void {{ const name = \"Name\"; {}{}console.log(name); }} function city.strip(): string {{ return \"Tea\"; }}",
            "console.log(city.strip()); ".repeat(12),
            "console.log(name.strip()); ".repeat(n)
        )
    };
    let eight = program(8);
    assert_rewrite(&eight, &eight.replace("name.strip()", "name.trim()"), 8);
    assert!(suggestions(&program(9)).is_empty());
}

#[test]
fn bound_the_number_of_changes_and_support_same_line_edits() {
    let program = |times| {
        format!(
            "function main(): void {{ console.log(\"茶\"); const x = \"Tea\"; {}console.log(x); }}",
            "console.log(x.lower()); ".repeat(times)
        )
    };
    let eight = program(8);
    assert_rewrite(&eight, &eight.replace("x.lower()", "x.toLowerCase()"), 8);
    assert!(suggestions(&program(9)).is_empty());
}

#[test]
fn suggest_separators_between_print_lines_in_the_same_block() {
    let source = concat!(
        "function main(name: string, message: string): void {\r\n",
        "    console.log(name) // café print(1)\r\n",
        "    // Keep this line.\r\n",
        "    console.log(message.lower());\r\n",
        "    console.log(\"print(name)\");\r\n",
        "}\r\n",
    );
    let expected = source
        .replace("console.log(name) //", "console.log(name); //")
        .replace(
            "console.log(message.lower());",
            "console.log(message.toLowerCase());",
        );
    assert_rewrite(source, &expected, 2);
    assert_eq!(check(&expected, true, 0), json!({"ok": true}));

    // A method edit ends immediately before the closing parenthesis.
    let nested = "function main(s: string): void { if (true) { console.log(s.strip())\nconsole.log(2); } console.log(3); }";
    assert_rewrite(
        nested,
        &nested.replace("console.log(s.strip())", "console.log(s.trim());"),
        2,
    );
}

#[test]
fn withhold_print_separators_for_other_statements_or_broken_copies() {
    for source in [
        "function main(): void { console.log(1) console.log(2); }",
        "function main(): void { console.log(1)\nconst x = 2; console.log(x); }",
        "function main(): void { console.log(1)\nprintable(2) }",
        "function main(): void { console.log(1)\nconsole.log(missing); }",
        "function main(): void { console.log(1)\nconsole.log(); }",
        "function main(): void { console.log(1)\nconsole.log(2) console.log(3); }",
        "function f(): u32 { console.log(1)\nconsole.log(2); } function main(): void {}",
        "test console.log(1)\nconsole.log(2) === 3 function main(): void {}",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
    let program = |n| {
        format!(
            "function main(): void {{ {}console.log(2); }}",
            "console.log(1)\n".repeat(n)
        )
    };
    let eight = program(8);
    assert_rewrite(
        &eight,
        &eight.replace("console.log(1)", "console.log(1);"),
        8,
    );
    assert!(suggestions(&program(9)).is_empty());
}

#[test]
fn suggest_only_a_helpers_final_named_result() {
    let source = r#"// café
function example(a: u32): u32 { const total = a + 2; total; }
function label(s: string): string { s; }
test(example(1) === 3);
function main(): void { console.log(label("return total;"), example(2)); }"#;
    let expected = source
        .replacen("total;", "return total;", 1)
        .replace("{ s; }", "{ return s; }");
    assert_rewrite(source, &expected, 2);
    for source in [
        "function main(x: u32): void { x; }",
        "test(return x; === 3); function main(): void {}",
        "function f(x: u32): u32 { x; x; } function main(): void {}",
        "function f(x: u32): u32 { if (x === 0) { return x; } x; } function main(): void {}",
        "function f(x: u32): u32 { x + 1; } function main(): void {}",
        "function f(x: u32): u32 { return x } function main(): void {}",
        "function f(x: u32): u32 { x // keep\n; } function main(): void {}",
        "function f(x: u32): u32 { x; return // keep;\n} function main(): void {}",
        "function f(x: u32): boolean { x; } function main(): void {}",
        "function f(x: u32): u32 { missing; } function main(): void {}",
        "function f(x: u32): u32 { const return = 1; x; } function main(): void {}",
        "function f(return: u32, x: u32): u32 { x; } function main(): void {}",
        "function pay.f(x: u32): u32 { x; } function main(): void {}",
        r#"@GET("/fee") function fee(): u32 { const x = 1; x; } function main(): void {}"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn reserved_return_is_never_a_correction_target() {
    let code = "function return(return: u32): u32 { return return; } function main(): void { const return = 3; console.log(return(return)); }";
    assert!(suggestions(code).is_empty());
}

#[test]
fn require_opt_in_and_json() {
    for flags in [
        &["check", "--suggest"][..],
        &["check", "--json", "--suggest", "--suggest"],
        &["run", "--suggest"],
        &["test", "--json", "--suggest"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .args(flags)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{flags:?}");
        if flags.contains(&"--json") {
            assert_eq!(
                serde_json::from_slice::<Value>(&output.stdout).unwrap()["code"],
                "usage"
            );
        } else {
            assert!(String::from_utf8_lossy(&output.stderr).contains("--suggest"));
        }
    }
}

fn check_copy(
    source: &str,
    flags: &[&str],
    before: Option<&str>,
    after: Option<&str>,
) -> std::process::Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "blasto copies {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let input = dir.join("cart.blasto");
    let copy = dir.join("fixed.blasto");
    fs::write(&input, source).unwrap();
    if let Some(contents) = before {
        fs::write(&copy, contents).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(["check", "cart.blasto"])
        .args(flags)
        .output()
        .unwrap();
    assert_eq!(fs::read_to_string(&input).unwrap(), source);
    if let Some(expected) = after {
        assert_eq!(fs::read_to_string(&copy).unwrap(), expected);
        fs::remove_file(copy).unwrap();
    }
    fs::remove_file(input).unwrap();
    // No other files, even when a destination with the wrong extension was requested.
    fs::remove_dir(dir).unwrap();
    output
}

fn save_suggestion(source: &str, before: Option<&str>, after: Option<&str>, status: i32) -> Value {
    let flags = ["--json", "--suggest", "--save-as", "fixed.blasto"];
    let output = check_copy(source, &flags, before, after);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn save_as_keeps_the_original_error_and_saves_only_the_checked_source() {
    // Neither the deliberately failing test nor main should run during check.
    let source = r#"function total(price: u32, count: u32): u32 { return price * count; }
test(total(3, 2) === 5);
function main(): void {
    const name = " Café ";
    const shop = name.strip()
    console.log(shop, " $", total(3, 2));
    fail("Do not run");
}"#;
    let fixed = source.replace("name.strip()", "name.trim();");
    let mut report = save_suggestion(source, None, Some(&fixed), 1);
    assert_eq!(report["saved_copy"], "fixed.blasto");
    report.as_object_mut().unwrap().remove("saved_copy");
    assert_eq!(report, check(source, true, 1));
    assert_eq!(report["edits"].as_array().unwrap().len(), 2);
    report.as_object_mut().unwrap().remove("edits");
    assert_eq!(report, check(source, false, 1));
    assert_eq!(check(&fixed, false, 0), json!({"ok": true}));
}

#[test]
fn save_as_only_checks_the_destination_for_a_valid_suggestion() {
    for (source, status) in [
        ("function main(): void { console.log(3); }", 0),
        ("function main(): void { console.log(missing); }", 1),
        (
            "function main(name: u32): void { console.log(name.strip()); }",
            1,
        ),
    ] {
        let original = check(source, false, status);
        for before in [None, Some("keep this file")] {
            assert_eq!(save_suggestion(source, before, before, status), original);
        }
    }
    let source = "function main(name: string): void { console.log(name.strip()); }";
    let before = Some("keep this file");
    let error = save_suggestion(source, before, before, 1);
    assert_eq!(error["code"], "save");
    assert_eq!(error["file"], "fixed.blasto");
    assert_eq!(error["original"], check(source, false, 1));
    assert!(error.get("saved_copy").is_none());
    assert!(error.get("edits").is_none());

    let flags = ["--json", "--suggest", "--save-as", "missing/file.blasto"];
    let output = check_copy(source, &flags, None, None);
    assert!(!output.status.success());
    let io_error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(io_error["file"], "missing/file.blasto");
    assert_eq!(io_error["original"], error["original"]);
    assert!(io_error.get("saved_copy").is_none());

    let flags = ["--json", "--suggest", "--save-as", "cart.blasto"];
    let output = check_copy(source, &flags, None, None);
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["code"], "save");
}

#[test]
fn save_as_requires_json_suggest_and_a_new_blasto_path() {
    let source = "function main(name: string): void { console.log(name.strip()); }";
    for flags in [
        &["--json", "--save-as", "fixed.blasto"][..],
        &["--suggest", "--save-as", "fixed.blasto"],
        &["--json", "--suggest", "--save-as", "fixed.tests"],
        &["--json", "--suggest", "--save-as"],
    ] {
        let output = check_copy(source, flags, None, None);
        assert!(!output.status.success(), "{flags:?}");
        if flags.contains(&"--json") {
            let error: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(error["code"], "usage", "{flags:?}");
        } else {
            assert!(String::from_utf8_lossy(&output.stderr).contains("--json"));
        }
    }
}

#[test]
fn familiar_text_calls_use_one_blasto_spelling() {
    for (method, builtin, arg) in [
        ("strip", "trim", ""),
        ("to_ascii_uppercase", "toUpperCase", ""),
        ("to_ascii_lowercase", "toLowerCase", ""),
        ("starts_with", "startsWith", "\"A\""),
        ("startswith", "startsWith", "\"A\""),
        ("ends_with", "endsWith", "\"Z\""),
        ("endswith", "endsWith", "\"Z\""),
        ("contains", "includes", "\"i\""),
    ] {
        let call = format!("city.{method}({arg})");
        let code = format!("function main(city: string): void {{ console.log({call}); }}");
        let correct = format!("city.{builtin}({arg})");
        assert_rewrite(&code, &code.replace(&call, &correct), 1);
    }
    // Preserve later namespace declarations even beside another error.
    let code = r#"function main(city: string): void { console.log(city.strip(), city.contains("a")); }
function city.strip(): string { return "Town"; }"#;
    assert_rewrite(
        code,
        &code.replace("city.contains(\"a\")", "city.includes(\"a\")"),
        1,
    );
    for program in [
        "function main(city: string): void { console.log(city.strip(\"!\")); }",
        "function main(city: string): void { console.log(city.startsWith(\"A\", 1)); }",
        "function main(city: string): void { console.log(city.toUpperCase(1)); }",
        "function main(city: string): void { console.log(city.includes()); }",
        "function main(city: string): void { console.log(city.endswith(city.toLowerCase())); }",
        "test(city.strip() === \"A\"); function main(city: string): void {}",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
}

#[test]
fn missing_let_separator_preserves_comments_and_the_next_statement() {
    for gap in ["\n", "\r\n", "// café\n", "\u{2003}// Tea\n    "] {
        let source =
            format!("function main(s: string): void {{ const a: string = s.strip(){gap}const b = a{gap}console.log(b); }}");
        let expected = source
            .replace("s.strip()", "s.trim();")
            .replace("b = a", "b = a;");
        assert_rewrite(&source, &expected, 3);
    }
    let source =
        "function plus(n: u32): u32 { const first = n\nconst step = 2; return first + step; } function main(): void {}";
    assert_rewrite(source, &source.replace("n\nconst", "n;\nconst"), 1);
    let array = "function main(): void { let rows: u32[] = []\nconsole.log(rows.length); }";
    assert_rewrite(array, &array.replace("= []", "= [];"), 1);
    for program in [
        "function main(): void { const n = 3 console.log(n); }",
        "function main(): void { const n = 3\nconsole.log(missing); }",
        "function main(): void { const n: boolean = 3\nconsole.log(n); }",
        "function main(): void { const n = 3\nletdown = 2; }",
        "function main(): void { let n = 3\nn = 4; }",
        "function main(): void { const n = 3\n}",
        "test(true === false);\nconst x = 1\nconsole.log(x);",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
    let code = |n| {
        format!(
            "function main(): void {{ {}console.log(2); }}",
            (0..n)
                .map(|i| format!("const n{i} = 2\n"))
                .collect::<String>()
        )
    };
    assert_rewrite(&code(8), &code(8).replace("2\n", "2;\n"), 8);
    assert!(suggestions(&code(9)).is_empty());
}
