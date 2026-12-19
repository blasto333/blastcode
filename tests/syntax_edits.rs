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
        "fn main() {\r\n",
        "    let mut total = 5;\r\n",
        "    let price = 3;\r\n",
        "    print(\"café total += 8; name.trim()\"); // total -= 2; prices.len()\r\n",
        "    total += price;\r\n",
        "    total -= 1;\r\n",
        "    print(total)\r\n",
        "}\r\n",
    );
    let expected = source
        .replace("total += price;", "total = total + price;")
        .replace("total -= 1;", "total = total - 1;");
    assert_rewrite(source, &expected, 2);
}

#[test]
fn suggest_functions_only_for_unknown_methods() {
    let source = r#"fn menu.trim() -> str { "Tea" }
fn main() {
    let name = menu.trim();
    let suffix = "ea";
    let prices = [3, 4];
    print(name.trim());
    print(name.ends_with(suffix));
    print(prices.len())
}"#;
    let expected = source
        .replace("name.trim()", "text.trim(name)")
        .replace("name.ends_with(suffix)", "text.ends_with(name, suffix)")
        .replace("prices.len()", "len(prices)");
    assert_rewrite(source, &expected, 3);
    assert_eq!(check(&expected, true, 0), json!({"ok": true}));
}

#[test]
fn suggest_ascii_case_calls_without_rewriting_helpers_or_comments() {
    let source = r#"fn main(name: str, menu: str) {
    print("café name.lower()", menu.lower());
    print(name.upper(), name.lower()); // name.upper()
}
fn menu.lower() -> str { "Tea" }"#;
    let expected = source.replace(
        "print(name.upper(), name.lower())",
        "print(text.upper(name), text.lower(name))",
    );
    assert_rewrite(source, &expected, 2);
    for method in ["lower", "upper"] {
        let program = format!("fn main(city: str) {{ print(city.{method}()) }}");
        let report = check(&program, false, 1);
        let hint = report["hint"].as_str().unwrap();
        assert!(hint.contains(&format!("text.{method}(name)")) && hint.contains("ASCII"));
        assert!(!hint.contains("city"));
        assert!(report["docs"]
            .as_str()
            .unwrap()
            .ends_with("#text-functions"));
    }
}

#[test]
fn count_text_only_for_exact_iterator_calls() {
    let source = r#"fn main(note: str) {
    print("café note.chars().count()", note.chars().count()); // note.bytes().count()
    print(note.bytes().count())
}"#;
    let expected = source
        .replace(", note.chars().count()", ", text.chars(note)")
        .replace("print(note.bytes().count())", "print(text.bytes(note))");
    assert_rewrite(source, &expected, 2);
    for program in [
        "fn main(s: str) { print(s.chars()) }",
        "fn main(s: str) { print(s.bytes()) }",
        "fn main(s: str) { print(s.chars().count(1)) }",
        "fn main(s: str) { print(s.chars(1).count()) }",
        "fn main(s: str) { print(s.chars() // keep\n.count()) }",
        "fn main(s: str) { print(s.bytes().count(// keep\n)) }",
        "fn main(s: u32) { print(s.chars().count()) }",
        "fn main(s: str) { print(s.chars().count()); print(missing) }",
        "test s.bytes().count() == 1 fn main(s: str) {}",
        "fn main(s: str) { print(s.chars().count()) } fn s.chars() -> i64 { 1 }",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
}

#[test]
fn repeat_only_text_with_a_literal_count() {
    let source = r#"fn main(stripe: str) {
    print(stripe.repeat(0), stripe.repeat(12)); // stripe.repeat(3)
    print("stripe.repeat(1)")
}"#;
    let expected = source
        .replace("stripe.repeat(0)", "text.repeat(stripe, 0)")
        .replace("stripe.repeat(12)", "text.repeat(stripe, 12)");
    assert_rewrite(source, &expected, 2);
    for program in [
        "fn main(s: str) { print(s.repeat()) }",
        "fn main(s: str) { print(s.repeat(-1)) }",
        "fn main(s: str) { print(s.repeat(1 + 2)) }",
        "fn main(s: str) { print(s.repeat(// keep\n3)) }",
        "fn main(s: str, n: i64) { print(s.repeat(n)) }",
        "fn main(s: u32) { print(s.repeat(3)) }",
        "fn main(s: str) { print(s.repeat(3)); print(bad) }",
        "test s.repeat(3) == 3 fn main(s: str) {}",
        "fn main(s: str) { print(s.repeat(3)) } fn s.repeat() -> i64 { 1 }",
    ] {
        assert!(suggestions(program).is_empty(), "{program}");
    }
}

#[test]
fn skip_invalid_or_ambiguous_case_calls() {
    for source in [
        "fn main(n: u32) { print(n.lower()) }",
        "fn main(s: str) { print(s.upper(s)) }",
        "fn main(s: str) { print(s.lower(// keep this\n)) }",
        "fn main(s: str) { print(s.to_lowercase()) }",
        "fn main(s: str) { print(s.upper()); print(missing) }",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn withhold_all_edits_when_the_whole_file_would_still_fail() {
    for source in [
        "fn main() { let total = 2; total += 1; }",
        "fn main() { let mut n = 1; n += 1; print(missing) }",
        "fn main() { let price = 1; print(price.trim()) }",
        "fn main() { let mut n = 1; n -= 1; let m = 2; m += 1; }",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn preserve_declared_functions_and_leave_tests_alone() {
    let code = r#"fn main() {
    let name = menu.trim();
    let prefix = "T";
    print(name.starts_with(prefix))
}
fn menu.trim() -> str { "Tea" }"#;
    assert_rewrite(
        code,
        &code.replace("name.starts_with(prefix)", "text.starts_with(name, prefix)"),
        1,
    );
    for code in [
        "fn main() { let prices = [1, 2]; print(prices.len()) } fn len(values: [i32]) -> u32 !pure { 77 }",
        "test item.trim() == \"Tea\" fn main() { let item = \"Tea\"; print(item.trim()) }",
        "fn main() { let mut x = 9; x -= 2 + 3; print(x) }",
    ] {
        assert!(suggestions(code).is_empty(), "{code}");
    }
}

#[test]
fn join_only_text_parts_without_changing_arithmetic_or_comments() {
    let source = r#"fn main(code: str, count: u32) {
    print(count + 1);
    print("Gate " + code); // Keep "A" + code
    print(code + " → " + text.upper(code));
    print("A+B" + "C")
}"#;
    let expected = source
        .replace(r#""Gate " + code"#, r#"text.join(["Gate ", code])"#)
        .replace(
            r#"code + " → " + text.upper(code)"#,
            r#"text.join([code, " → ", text.upper(code)])"#,
        )
        .replace(r#""A+B" + "C""#, r#"text.join(["A+B", "C"])"#);
    assert_rewrite(source, &expected, 3);
}

#[test]
fn text_calls_preserve_escaped_literals_and_declared_helpers() {
    let source = r#"fn main(line: str, word: str) {
    print(menu.contains("Tea"));
    print(line.contains(word));
    print(line.starts_with("A, B"));
    print(line.ends_with("\""));
    print(line.replace("(", word));
    print(line.replace(word, "é"))
}
fn menu.contains(item: str) -> bool !pure { item == "Tea" }"#;
    let expected = source
        .replace("line.contains(word)", "text.contains(line, word)")
        .replace(
            r#"line.starts_with("A, B")"#,
            r#"text.starts_with(line, "A, B")"#,
        )
        .replace(r#"line.ends_with("\"")"#, r#"text.ends_with(line, "\"")"#)
        .replace(
            r#"line.replace("(", word)"#,
            r#"text.replace(line, "(", word)"#,
        )
        .replace(
            r#"line.replace(word, "é")"#,
            r#"text.replace(line, word, "é")"#,
        );
    assert_rewrite(source, &expected, 5);
}

#[test]
fn recover_simple_single_quoted_replace_arguments_only() {
    let source = r#"fn main(box: str) {
    print("café ", box.replace('_', ' ')); // box.replace('_', ' ')
    print(box.replace(',','('))
}"#;
    let expected = source
        .replacen("box.replace('_', ' ')", r#"text.replace(box, "_", " ")"#, 1)
        .replace("box.replace(',','(')", r#"text.replace(box, ",", "(")"#);
    assert_rewrite(source, &expected, 2);
    for source in [
        r#"fn main(box: str) { print(box.replace('ab', ' ')) }"#,
        r#"fn main(box: str) { print(box.replace('\n', ' ')) }"#,
        r#"fn main(box: str) { print(box.replace('"', ' ')) }"#,
        r#"fn main(box: str) { print(box.replace('é', ' ')) }"#,
        r#"fn main(box: str) { print(box.replace('_', " ")) }"#,
        r#"fn main(box: str) { print(box.replace('_', ' ', 'x')) }"#,
        r#"fn main(box: str) { print(box.replace('_', // keep
            ' ')) }"#,
        r#"fn main(box: str) { print(box.replace(// keep
            '_', ' ')) }"#,
        r#"fn main(box: str) { print(box.replace('_', ' ')) }
            fn box.replace(a: str, b: str) -> str { a }"#,
        r#"fn main(box: u32) { print(box.replace('_', ' ')) }"#,
        r#"test box.replace('_', ' ') == " " fn main() {}"#,
        r#"fn main() { print('_') }"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn skip_ambiguous_joins_and_calls_that_could_drop_comments_or_change_tests() {
    for source in [
        r#"fn main(a: str, b: str) { print(a + b) }"#,
        r#"fn main(a: str) { print("hi" + a - "x") }"#,
        r#"fn main(a: str) { print(a + // keep this
            "test") }"#,
        r#"fn main(a: str) { print(a // keep this
            + "test") }"#,
        r#"fn main(a: str) { print(a.replace("x", // keep this
            "y")) }"#,
        r#"fn main(a: str) { print(a.contains(text.lower(a))) }"#,
        r#"fn main(a: str) { print(a.contains("x", "y")) }"#,
        r#"fn main(n: u32) { print("Gate " + n) }"#,
        r#"fn main(n: u32) { print(n.contains("Tea")) }"#,
        r#"test "A" + "B" == "AB" fn main() {}"#,
        r#"fn main(a: str) { print("hi" + a); print(missing) }"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn one_join_respects_the_list_literal_limit() {
    let parts = ["\"a\""; 65];
    let program = |n| format!("fn main() {{ print({}) }}", parts[..n].join(" + "));
    let expected = format!(
        "fn main() {{ print(text.join([{}])) }}",
        parts[..64].join(", ")
    );
    assert_rewrite(&program(64), &expected, 1);
    assert!(suggestions(&program(65)).is_empty());
}

#[test]
fn bound_the_number_of_changes_and_support_same_line_edits() {
    let program = |times| {
        format!(
            "fn main() {{ print(\"茶\"); let mut x = 0; {}print(x) }}",
            "x += 1; ".repeat(times)
        )
    };
    let eight = program(8);
    assert_rewrite(&eight, &eight.replace("x +=", "x = x +"), 8);
    assert!(suggestions(&program(9)).is_empty());
}

#[test]
fn suggest_separators_between_print_lines_in_the_same_block() {
    let source = concat!(
        "fn main(name: str, message: str) {\r\n",
        "    print(name) // café print(1)\r\n",
        "    // Keep this line.\r\n",
        "    print(text.lower(message))\r\n",
        "    print(\"print(name)\")\r\n",
        "}\r\n",
    );
    let expected = source
        .replace("print(name) //", "print(name); //")
        .replace("print(text.lower(message))", "print(text.lower(message));");
    assert_rewrite(source, &expected, 2);
    assert_eq!(check(&expected, true, 0), json!({"ok": true}));

    // A method edit ends immediately before the closing parenthesis.
    let nested = "fn main(s: str) { if true { print(s.trim())\nprint(2) } print(3) }";
    assert_rewrite(
        nested,
        &nested.replace("print(s.trim())", "print(text.trim(s));"),
        2,
    );
}

#[test]
fn withhold_print_separators_for_other_statements_or_broken_copies() {
    for source in [
        "fn main() { print(1) print(2) }",
        "fn main() { print(1)\nlet x = 2; print(x) }",
        "fn main() { print(1)\nprintable(2) }",
        "fn main() { print(1)\nprint(missing) }",
        "fn main() { print(1)\nprint() }",
        "fn main() { print(1)\nprint(2) print(3) }",
        "fn f() -> u32 { print(1)\nprint(2) } fn main() {}",
        "test print(1)\nprint(2) == 3 fn main() {}",
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
    let program = |n| format!("fn main() {{ {}print(2) }}", "print(1)\n".repeat(n));
    let eight = program(8);
    assert_rewrite(&eight, &eight.replace("print(1)", "print(1);"), 8);
    assert!(suggestions(&program(9)).is_empty());
}

#[test]
fn suggest_only_a_helpers_final_named_result() {
    let source = r#"// café
fn example(a: u32) -> u32 { let total = a + 2; return total; }
fn label(s: str) -> str !pure { return s; }
test example(1) == 3
fn main() { print(label("return total;"), example(2)) }"#;
    let expected = source
        .replacen("return total;", "total", 1)
        .replace("return s;", "s");
    assert_rewrite(source, &expected, 2);
    for source in [
        "fn main(x: u32) { return x; }",
        "test return x; == 3 fn main() {}",
        "fn f(x: u32) -> u32 { return x; x } fn main() {}",
        "fn f(x: u32) -> u32 { if x == 0 { return x; } x } fn main() {}",
        "fn f(x: u32) -> u32 { return x + 1; } fn main() {}",
        "fn f(x: u32) -> u32 { return x } fn main() {}",
        "fn f(x: u32) -> u32 { return // keep\nx; } fn main() {}",
        "fn f(x: u32) -> u32 { return x // keep\n; } fn main() {}",
        "fn f(x: u32) -> u32 { return x; // keep\n} fn main() {}",
        "fn f(x: u32) -> bool { return x; } fn main() {}",
        "fn f(x: u32) -> u32 { return missing; } fn main() {}",
        "fn f(x: u32) -> u32 { let return = 1; return x; } fn main() {}",
        "fn f(return: u32, x: u32) -> u32 { return x; } fn main() {}",
        "fn f(x: u32) -> u32 { return x; } fn return() -> u32 { 3 } fn main() {}",
        "fn pay.f(x: u32) -> u32 { return x; } fn main() {}",
        r#"@GET "/fee" fn fee() -> u32 !pure { let x = 1; return x; } fn main() {}"#,
    ] {
        assert!(suggestions(source).is_empty(), "{source}");
    }
}

#[test]
fn preserve_return_as_a_name() {
    let code = "fn return(return: u32) -> u32 { return } fn main() { let return = 3; print(return(return)) }";
    assert_eq!(check(code, true, 0), json!({"ok": true}));
    let with_error = code.replace(
        "print(return(return))",
        "print(return(return)); let mut n = 1; n += 2;",
    );
    assert_rewrite(&with_error, &with_error.replace("n +=", "n = n +"), 1);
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
