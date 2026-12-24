//! Floats, bytes, maps, sets, enums, `match` and type parameters. Each program
//! goes through the real CLI, is built as a native binary and has its output
//! compared exactly.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto types {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("main.blasto"), source).unwrap();
        Self(root)
    }

    fn command(&self, args: &[&str]) -> Output {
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

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

/// Build and run a program, then check every line it prints.
fn prints(source: &str, args: &[&str], expected: &[&str]) {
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
fn main_prints(declarations: &str, body: &str, expected: &[&str]) {
    let source = format!("{declarations}\nfunction main(): void {{\n{body}\n}}\n");
    prints(&source, &[], expected);
}

fn tests_pass(source: &str, count: u64) {
    let work = Work::new(source);
    let output = work.command(&["test", "main.blasto", "--json"]);
    let report = text(output.stdout);
    let report: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["tests"], count, "{report}");
}

/// The program must not compile. Check where and why.
fn rejected(source: &str, line: u64, code: &str, problem: &str) {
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

fn main_rejected(declarations: &str, body: &str, line: u64, code: &str, problem: &str) {
    let source = format!("{declarations}\nfunction main(): void {{\n{body}\n}}\n");
    rejected(&source, line, code, problem);
}

/// The program compiles and then stops with a message.
fn stops(body: &str, problem: &str) {
    let work = Work::new(&format!("function main(): void {{\n{body}\n}}\n"));
    let output = work.command(&["run", "main.blasto"]);
    assert!(!output.status.success(), "{body}");
    let stderr = text(output.stderr);
    assert_eq!(stderr.trim(), problem, "{body}");
}

const SHAPE: &str = "enum Shape { Circle(radius: float), Rect(width: float, height: float), Point }
function area(shape: Shape): float {
    return match (shape) {
        Shape.Circle(radius) => 3.14 * radius * radius,
        Shape.Rect(width, height) => width * height,
        Shape.Point => 0.0,
    };
}";

#[test]
fn floats_calculate_compare_and_print() {
    main_prints(
        "function half(n: float): float { return n / 2.0; }\nfunction same(n: f64): f64 { return n; }",
        r#"console.log(3.14, " ", 0.5, " ", -2.5, " ", 1.0, " ", 1.5e3, " ", 25e-1);
        console.log(half(5.0), " ", same(1.25) + 1.0, " ", 2.0 - 0.5 * 3.0, " ", -7.5 % 2.0);
        console.log(1.5 < 2.5, " ", 1.5 === 1.5, " ", 2.0 !== 2.0, " ", 2.5 >= 3.0);
        console.log(`Total ${0.1 + 0.2}`);
        let n = 10.0;
        n += 2.5; n -= 0.5; n *= 2.0; n /= 5.0; n %= 3.0;
        console.log(n, " ", -n);
        const zero = 0.0;
        console.log(-zero, " ", zero === -zero);"#,
        &[
            "3.14 0.5 -2.5 1 1500 2.5",
            "2.5 2.25 0.5 -1.5",
            "true true false false",
            "Total 0.30000000000000004",
            "1.7999999999999998 -1.7999999999999998",
            "0 true",
        ],
    );
}

#[test]
fn floats_work_in_inputs_lists_interfaces_and_json() {
    let source = r#"interface Reading { place: string; temp: float; }
function average(temps: float[]): float {
    return temps.reduce((sum, temp) => sum + temp, 0.0) / float(temps.length);
}
function main(price: float, count: u8): void {
    console.log(price * float(count));
    const temps: float[] = JSON.parse("[1, 2.5, -3e1]");
    temps.push(0.5);
    console.log(average(temps), " ", JSON.stringify(temps));
    const saved: Reading = JSON.parse("{\"place\":\"Lima\",\"temp\":21.5}");
    console.log(saved.temp + 0.5, " ", JSON.stringify(saved));
    if (const wrong: float[] = JSON.parse("[1e999]")) { console.log(wrong.length); }
    else { console.log("too large"); }
}
test(average([1.0, 2.0]) === 1.5);
"#;
    prints(
        source,
        &["2.5", "3"],
        &[
            "7.5",
            "-6.5 [1,2.5,-30,0.5]",
            r#"22 {"place":"Lima","temp":21.5}"#,
            "too large",
        ],
    );
    tests_pass(source, 1);

    let work = Work::new(source);
    for wrong in ["NaN", "inf", "1e999", "+1", "1.", ".5", "", "0x1"] {
        let output = work.command(&["run", "main.blasto", "--", wrong, "3"]);
        assert_eq!(output.status.code(), Some(2), "{wrong}");
        assert!(text(output.stderr).contains("price: float"), "{wrong}");
    }
}

#[test]
fn float_conversions_are_exact_or_fail() {
    main_prints(
        "",
        r#"const count: u32 = 3;
        console.log(float(count) / 2.0, " ", float("2.25"), " ", float(true));
        console.log(float("soon") ?? 0.5, " ", float("NaN") ?? 0.5);
        if (const n = float("1e3")) { console.log(n); } else { console.log("no"); }
        const large: i64 = 9007199254740993;
        console.log(float(large) ?? -1.0);
        console.log(float(170141183460469231731687303715884105727) ?? -1.0);
        console.log(u32(4.0), " ", u8(Math.round(2.5)), " ", i32(Math.floor(-2.5)));
        if (const n = u8(2.5)) { console.log(n); } else { console.log("not whole"); }
        console.log(Math.ceil(2.1), Math.trunc(-2.9), Math.sqrt(6.25), Math.abs(-1.5));
        console.log(Math.min(1.5, 2.5), Math.max(3, 4), Math.clamp(5.5, 0.0, 1.0));"#,
        &[
            "1.5 2.25 1",
            "0.5 0.5",
            "1000",
            "-1",
            "-1",
            "4 3 -3",
            "not whole",
            "3-22.51.5",
            "1.541",
        ],
    );
}

#[test]
fn floats_never_become_infinite_or_nan() {
    stops(
        "const zero = 0.0;\nconsole.log(1.0 / zero);",
        "division by zero in main at line 3, column 17",
    );
    stops(
        "const zero = 0.0;\nconsole.log(1.0 % zero);",
        "remainder by zero in main at line 3, column 17",
    );
    stops(
        "const big = 1e308;\nconsole.log(big * 10.0);",
        "float result out of range in main at line 3, column 17",
    );
    stops(
        "let big = 1e308;\nbig += big;",
        "float result out of range in main at line 3, column 5",
    );
    stops(
        "console.log(Math.sqrt(-1.0));",
        "square root of a negative number in main at line 2, column 13",
    );
    stops(
        "console.log(float(\"tea\"));",
        "invalid or inexact float in main at line 2, column 13",
    );
}

#[test]
fn floats_and_integers_never_mix() {
    for (body, line, code, problem) in [
        ("console.log(1.5 + 1);", 3, "compile", "expected `float`"),
        ("const n: float = 2;", 3, "compile", "expected `float`"),
        ("const n: u32 = 2.5;", 3, "compile", "found `float`"),
        (
            "const n: u32 = 2;\nconsole.log(n < 2.5);",
            4,
            "compile",
            "found `float`",
        ),
        ("let n = 1.5;\nn++;", 4, "compile", "need an integer"),
        ("console.log(1e999);", 3, "parse", "too large for a float"),
        (
            "console.log(\"a\" + 1.5);",
            3,
            "compile",
            "expected `string`",
        ),
        ("const n: number = 1;", 3, "parse", "or use float"),
    ] {
        main_rejected("", body, line, code, problem);
    }
}

#[test]
fn bytes_hold_encode_and_compare_data() {
    main_prints(
        "interface File { name: string; data: bytes; }
        function join(a: bytes, b: bytes): bytes { return a + b; }",
        r#"const raw = Bytes.fromString("Café");
        console.log(raw.length, " ", raw[0], " ", raw.at(-1) ?? 0, " ", raw[9] ?? 7);
        console.log(Bytes.toHex(raw), " ", Bytes.toBase64(raw), " ", Bytes.toBase64Url(raw));
        console.log(Bytes.toString(raw.slice(0, 3)), " ", raw.slice(4, 99).length);
        console.log(raw === Bytes.fromString("Café"), " ", raw !== raw.slice(0, 2));
        console.log(Bytes.toString(join(Bytes.from([72]), Bytes.fromHex("69"))));
        console.log(Bytes.fromBase64("Pz8+").length, " ", Bytes.fromBase64Url("Pz8-") === Bytes.fromString("??>"));
        let all = Bytes.fromString("a");
        all += Bytes.fromString("b");
        let sum: u32 = 0;
        for (const byte of all) { sum += u32(byte); }
        console.log(sum, " ", all.map(byte => byte + 1).length);
        const file: File = { name: "a.txt", data: all };
        const saved = JSON.stringify(file);
        const back: File = JSON.parse(saved);
        console.log(saved, " ", back === file);
        const list: bytes[] = [all, raw];
        console.log(list.length, " ", list[1].length);"#,
        &[
            "5 67 169 7",
            "436166c3a9 Q2Fmw6k= Q2Fmw6k",
            "Caf 1",
            "true true",
            "Hi",
            "3 true",
            "195 2",
            r#"{"name":"a.txt","data":"YWI="} true"#,
            "2 5",
        ],
    );
}

#[test]
fn invalid_encoded_text_gives_a_reason() {
    main_prints(
        "function why(text: string): string {
            if (const raw: bytes = Bytes.fromHex(text)) { return Bytes.toHex(raw); }
            else (const reason) { return reason; }
        }",
        r#"console.log(why("4869"), ", ", why("486"), ", ", why("zz"));
        for (const text of ["SGk", "SGl=", "SG k", "SGk=="]) {
            console.log(Bytes.toHex(Bytes.fromBase64(text) ?? Bytes.fromString("")), "-");
        }
        for (const text of ["SGk=", "Pz8+", "SGl"]) {
            console.log(Bytes.toHex(Bytes.fromBase64Url(text) ?? Bytes.fromString("")), "-");
        }
        console.log(Bytes.toString(Bytes.from([255])) ?? "not text");"#,
        &[
            "4869, the text is not valid hex, the text is not valid hex",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "not text",
        ],
    );
    stops(
        "const raw = Bytes.fromHex(\"zz\");\nconsole.log(raw.length);",
        "the text is not valid hex in main at line 2, column 13",
    );
    main_rejected(
        "",
        "const raw: bytes = \"tea\";",
        3,
        "compile",
        "expected `bytes`, found `string`",
    );
    main_rejected(
        "",
        "console.log(Bytes.fromString(\"tea\"));",
        3,
        "compile",
        "cannot print this value directly",
    );
}

#[test]
fn maps_store_look_up_and_loop_in_key_order() {
    main_prints(
        "function tally(words: string[]): Map<string, i64> {
            const counts = new Map<string, i64>();
            for (const word of words) { counts.set(word, (counts.get(word) ?? 0) + 1); }
            return counts;
        }
        function total(counts: Map<string, i64>): i64 {
            let sum: i64 = 0;
            for (const [_, count] of counts) { sum += count; }
            return sum;
        }
        function renamed(counts: Map<string, i64>, name: string): Map<string, i64> {
            let copy = counts;
            copy.set(name, 9);
            return copy;
        }
        interface Item { name: string; price: float; }",
        r#"const counts = tally(["tea", "milk", "tea"]);
        for (const [word, count] of counts) { console.log(word, " ", count); }
        console.log(counts.size, counts.length, " ", counts.has("tea"), " ", total(counts));
        console.log(counts.keys().join(","), " ", JSON.stringify(counts.values()), " ", JSON.stringify(counts));
        const more = renamed(counts, "rice");
        console.log(more.size, counts.size, " ", more === counts, " ", counts === tally(["tea", "tea", "milk"]));
        console.log(counts.delete("tea"), " ", counts.delete("tea"), " ", counts.size);
        if (const count = counts.get("tea")) { console.log(count); } else { console.log("none"); }
        const items: Map<u32, Item> = new Map();
        items.set(2, { name: "Tea", price: 2.5 });
        items.set(1, { name: "Milk", price: 1.5 });
        for (const [id, item] of items) { console.log(id, " ", item.name, " ", item.price); }
        items.delete(1);
        console.log(items.size);"#,
        &[
            "milk 1",
            "tea 2",
            "22 true 3",
            r#"milk,tea [1,2] {"milk":1,"tea":2}"#,
            "32 false true",
            "true false 1",
            "none",
            "1 Milk 1.5",
            "2 Tea 2.5",
            "1",
        ],
    );
}

#[test]
fn sets_keep_one_of_each_value() {
    main_prints(
        "function unique(names: string[]): Set<string> { return new Set<string>(names); }
        function shared(a: Set<string>, b: Set<string>): u32 {
            let count: u32 = 0;
            for (const name of a.values()) { if (b.has(name)) { count += 1; } }
            return count;
        }",
        r#"const seen = new Set<string>();
        seen.add("b"); seen.add("a"); seen.add("b");
        console.log(seen.size, seen.length, " ", seen.values().join(","), " ", seen.has("c"));
        console.log(shared(seen, unique(["b", "c", "b"])), " ", JSON.stringify(seen));
        if (seen.delete("a")) { console.log("gone ", seen.size); }
        const numbers = new Set<i8>();
        numbers.add(3); numbers.add(-1);
        console.log(numbers.values()[0]);"#,
        &["22 a,b false", r#"1 ["a","b"]"#, "gone 1", "-1"],
    );
}

#[test]
fn a_full_map_or_set_stops_the_program() {
    stops(
        "const all = new Map<u32, u32>();\nfor (let i: u32 = 0; i < 1025; i++) {\nall.set(i, i);\n}",
        "map limit exceeded (1024 entries) in main at line 4, column 5",
    );
    stops(
        "const all = new Set<u32>();\nfor (let i: u32 = 0; i < 1025; i++) {\nall.add(i);\n}",
        "set limit exceeded (1024 values) in main at line 4, column 5",
    );
}

#[test]
fn map_and_set_mistakes_are_explained() {
    let map = "const counts = new Map<string, u32>();\n";
    for (body, line, code, problem) in [
        ("counts.get(\"a\");", 4, "parse", ".get()"),
        ("console.log(counts.get(\"a\"));", 4, "parse", ".get()"),
        ("counts.set(1, 2);", 4, "compile", "expected `string`"),
        ("counts.set(\"a\", \"b\");", 4, "compile", "expected `u32`"),
        (
            "counts.add(\"a\");",
            4,
            "compile",
            "`.add()` requires a Set",
        ),
        ("console.log(counts);", 4, "compile", "cannot print"),
        (
            "console.log([1].has(1));",
            4,
            "compile",
            "`.has()` requires a Map or a Set",
        ),
        (
            "for (const name of counts) {}",
            4,
            "compile",
            "`const [key, value] of map`",
        ),
        (
            "const all = new Map<Set<u8>, u32>();",
            4,
            "parse",
            "a Map key or Set value",
        ),
        (
            "const all = new Map<float, u32>();",
            4,
            "parse",
            "A Map key or Set value",
        ),
        (
            "const all = new Map<string, Set<u8>>();\nall.set(\"a\", 1);",
            5,
            "compile",
            "expected `Set<u8>`, found integer",
        ),
        ("const all = new Date();", 4, "parse", "`new` makes a Map"),
    ] {
        main_rejected("", &format!("{map}{body}"), line, code, problem);
    }
    rejected(
        "function add(all: Set<u8>): u32 {\n    all.add(1);\n    return all.size;\n}\nfunction main(): void {}",
        2,
        "compile",
        "cannot change its parameter `all`",
    );
}

#[test]
fn enums_and_match_choose_by_variant() {
    main_prints(
        &format!(
            "{SHAPE}
interface Drawing {{ name: string; shape: Shape; }}
function name(shape: Shape): string {{
    return match (shape) {{ Shape.Point => \"dot\", Shape.Rect(width, _) => `wide ${{width}}`, _ => \"other\" }};
}}"
        ),
        r#"console.log(area(Shape.Circle(2.0)), " ", area(Shape.Rect(2.0, 1.5)), " ", area(Shape.Point));
        console.log(name(Shape.Point), " ", name(Shape.Rect(3.0, 1.0)), " ", name(Shape.Circle(1.0)));
        const shapes = [Shape.Point, Shape.Circle(1.0)];
        console.log(shapes.map(area).reduce((a, b) => a + b, 0.0), " ", shapes[0] === Shape.Point, " ", Shape.Circle(1.0) === Shape.Circle(2.0));
        const drawing: Drawing = { name: "a", shape: Shape.Rect(1.0, 2.5) };
        const saved = JSON.stringify(drawing);
        const back: Drawing = JSON.parse(saved);
        console.log(saved, " ", back === drawing);
        const list: Shape[] = JSON.parse("[\"Point\",{\"Circle\":{\"radius\":2}}]");
        console.log(list.length, " ", JSON.stringify(list));
        for (const text of ["\"Oval\"", "\"Circle\"", "{\"Circle\":{}}", "{\"Circle\":{\"radius\":\"a\"}}", "{}"]) {
            if (const shape: Shape = JSON.parse(text)) { console.log(area(shape)); } else { console.log("bad"); }
        }"#,
        &[
            "12.56 3 0",
            "dot wide 3 other",
            "3.14 true false",
            r#"{"name":"a","shape":{"Rect":{"width":1,"height":2.5}}} true"#,
            r#"2 ["Point",{"Circle":{"radius":2}}]"#,
            "bad",
            "bad",
            "bad",
            "bad",
            "bad",
        ],
    );
}

#[test]
fn match_works_with_numbers_text_and_statements() {
    let source = r#"enum Step { Skip, Stop, Take(count: u32) }
function size(count: i32): string {
    match (count) {
        0 => { return "none"; }
        1 | 2 => { return "few"; }
        -1 => { return "owed"; }
        _ => { return "many"; }
    }
}
function run(steps: Step[]): u32 {
    let total: u32 = 0;
    for (const step of steps) {
        match (step) {
            Step.Skip => { continue; }
            Step.Stop => { break; }
            Step.Take(count) => {
                const twice = count * 2;
                total += twice;
            }
        }
    }
    return total;
}
function drink(name: string, hot: boolean): string {
    return match (name) {
        "tea" | "coffee" => match (hot) { true => "mug", false => "glass" },
        _ => "cup",
    };
}
test(size(0) === "none");
test(size(2) === "few");
test(size(-1) === "owed");
test(size(7) === "many");
test(run([Step.Take(2), Step.Skip, Step.Take(3), Step.Stop, Step.Take(9)]) === 10);
test(drink("tea", true) === "mug");
test(drink("coffee", false) === "glass");
test(drink("water", true) === "cup");
function main(): void {}"#;
    tests_pass(source, 8);
}

#[test]
fn a_match_must_handle_every_case() {
    let start = "const shape = Shape.Point;\n";
    for (arms, problem) in [
        (
            "Shape.Circle(_) => 1, Shape.Point => 2",
            "does not handle `Shape.Rect`",
        ),
        (
            "Shape.Point => 2",
            "does not handle `Shape.Circle`, `Shape.Rect`",
        ),
        ("_ => 1, Shape.Point => 2", "can never run"),
        (
            "Shape.Point => 1, Shape.Point => 2, _ => 3",
            "already handles `Shape.Point`",
        ),
        ("Shape.Oval => 1, _ => 2", "no variant `Oval`"),
        ("Shape.Circle => 1, _ => 2", "holds 1 value"),
        ("Shape.Rect(a) => 1, _ => 2", "holds 2 values"),
        ("Shape.Rect(a, a) => 1, _ => 2", "different name"),
        ("Shape.Point() => 1, _ => 2", "pattern"),
        ("Shape.Point => 1, 3 => 2, _ => 3", "same enum"),
        ("Other.Point => 1, _ => 2", "unknown enum `Other`"),
        ("shape => 1", "expected a pattern"),
        ("Shape.Point => 1 _ => 2", "commas"),
    ] {
        let body = format!("{start}console.log(match (shape) {{ {arms} }});");
        // The declarations take nine lines and main adds one.
        let work = Work::new(&format!("{SHAPE}\nfunction main(): void {{\n{body}\n}}"));
        let output = work.command(&["check", "main.blasto", "--json"]);
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false, "{arms}");
        assert_eq!(error["line"], 11, "{arms}: {error}");
        if arms != "Shape.Point() => 1, _ => 2" {
            let message = error["message"].as_str().unwrap();
            assert!(message.contains(problem), "{arms}: {error}");
        }
    }
    for (body, line, code, problem) in [
        (
            "console.log(match (3) { 3 => 1 });",
            3,
            "parse",
            "needs a final `_` arm",
        ),
        (
            "console.log(match (true) { true => 1 });",
            3,
            "parse",
            "does not handle `false`",
        ),
        (
            "console.log(match (1.5) { 1.5 => 1, _ => 2 });",
            3,
            "parse",
            "cannot be a float",
        ),
        (
            "console.log(match (1) { \"a\" => 1, _ => 2 });",
            3,
            "compile",
            "",
        ),
        (
            "console.log(match (1) {\n1 => \"a\",\n_ => 2,\n});",
            5,
            "compile",
            "expected `string`, found integer",
        ),
        (
            "match (1) {\n1 => console.log(1),\n_ => {}\n}",
            4,
            "parse",
            "in braces",
        ),
    ] {
        main_rejected("", body, line, code, problem);
    }
}

#[test]
fn enum_mistakes_are_explained() {
    for (source, line, code, problem) in [
        (
            "enum Tree {\n    Leaf,\n    Node(left: Tree),\n}",
            1,
            "parse",
            "cannot contain itself",
        ),
        ("enum Empty {}", 1, "parse", "at least one variant"),
        ("enum Light { Red, Red }", 1, "parse", "duplicate variant"),
        ("enum Light { red }", 1, "parse", "uppercase"),
        ("enum Light { Red = 1 }", 1, "parse", "not a number"),
        ("enum Light { Red(u32) }", 1, "parse", "give it a type"),
        ("enum Light<T> { Red }", 1, "parse", "type parameters"),
        (
            "enum Light { Red }\ninterface Light { a: u8; }",
            2,
            "parse",
            "duplicate type name",
        ),
        (
            "enum Light { Red(on: boolean) }\nfunction a(): Light { return Light.Red(1); }",
            2,
            "compile",
            "expected `boolean`",
        ),
        (
            "enum Light { Red(on: boolean) }\nfunction a(): Light { return Light.Red; }",
            2,
            "parse",
            "needs 1 value",
        ),
    ] {
        rejected(
            &format!("{source}\nfunction main(): void {{}}"),
            line,
            code,
            problem,
        );
    }
}

#[test]
fn type_parameters_stand_for_any_value() {
    main_prints(
        "enum Light { Red, Green }
        interface Box<T> { value: T; }
        interface Pair<A, B> { left: A; right: B; }
        function identity<T>(value: T): T { return value; }
        function swap<A, B>(pair: Pair<A, B>): Pair<B, A> { return { left: pair.right, right: pair.left }; }
        function open<T>(box: Box<T>): T { return box.value; }
        function last<T>(items: T[], other: T): T { return items.at(-1) ?? other; }
        function count<T>(items: T[], wanted: T): u32 {
            let found: u32 = 0;
            for (const item of items) { if (item === wanted) { found += 1; } }
            return found;
        }
        function bump<K>(counts: Map<K, u32>, key: K): Map<K, u32> {
            let next = counts;
            next.set(key, (next.get(key) ?? 0) + 1);
            return next;
        }
        function cart.pick<T>(first: T, second: T, one: boolean): T { return one ? first : second; }
        function save<T>(value: T): string { return JSON.stringify(value); }",
        r#"console.log(identity<string>("hi"), " ", identity(3), " ", identity(true), " ", identity(2.5));
        console.log(identity(Light.Red) === Light.Red);
        const swapped = swap({ left: "a", right: 7 });
        console.log(swapped.left + 1, " ", swapped.right);
        const deep: Box<Box<string>> = { value: { value: "deep" } };
        console.log(open(open(deep)), " ", save(deep));
        console.log(last(["a", "b"], "z"), " ", count([1, 2, 1], 1));
        const boxes: Box<u32>[] = JSON.parse("[{\"value\":4}]");
        console.log(open(last(boxes, { value: 0 })));
        console.log(bump(bump(new Map<string, u32>(), "a"), "a").get("a") ?? 0);
        console.log(cart.pick<string>("x", "y", false), cart.pick(1, 2, true));
        console.log([1, 2].map(identity).length);"#,
        &[
            "hi 3 true 2.5",
            "true",
            "8 a",
            r#"deep {"value":{"value":"deep"}}"#,
            "b 2",
            "4",
            "2",
            "y1",
            "2",
        ],
    );
}

#[test]
fn type_parameter_mistakes_are_explained() {
    for (source, line, code, problem) in [
        (
            "function add<T>(a: T, b: T): T {\n    return a + b;\n}",
            2,
            "compile",
            "can stand for any type",
        ),
        (
            "function same<T>(a: T): T { return a; }\nfunction b(): u32 { return same(\"a\"); }",
            2,
            "compile",
            "expected `u32`, found `string`",
        ),
        (
            "function same<T>(a: T): T { return a; }\nfunction b(): u32 { return same<string>(1); }",
            2,
            "compile",
            "",
        ),
        (
            "function same<T>(a: T): T { return a; }\nfunction b(): u32 { return same<u32, u32>(1); }",
            2,
            "parse",
            "`same` needs 1 type argument",
        ),
        (
            "function one(a: u32): u32 { return a; }\nfunction b(): u32 { return one<u32>(1); }",
            2,
            "parse",
            "takes no type arguments",
        ),
        (
            "function none<T>(a: u32): u32 { return a; }",
            1,
            "parse",
            "use type parameter `T`",
        ),
        (
            "function low<t>(a: t): t { return a; }",
            1,
            "parse",
            "uppercase",
        ),
        ("interface Box<T> { a: u32; }", 1, "parse", "use type parameter `T`"),
        (
            "interface Box<T> { value: T; }\nfunction a(b: Box): u32 { return 1; }",
            2,
            "parse",
            "`Box` needs 1 type argument",
        ),
        (
            "interface Box<T> { value: T; }\nfunction a(): Box<string> { return { value: 1 }; }",
            2,
            "compile",
            "expected `string`",
        ),
    ] {
        rejected(
            &format!("{source}\nfunction main(): void {{}}"),
            line,
            code,
            problem,
        );
    }
    rejected(
        "function main<T>(value: string): void {}",
        1,
        "parse",
        "only a helper or an interface",
    );
}

#[test]
fn new_words_are_still_free_for_existing_names() {
    main_prints(
        "interface Size { size: u32; get: u32; }
        function float(cups: u32): u32 { return cups + 1; }
        function match(cups: u32): u32 { return cups * 2; }
        function counts.get(name: string): u32 { return 9; }",
        r#"const enum = 1; const bytes = 2; const new = 3; const f64 = 4; const counts = 5;
        const box: Size = { size: 6, get: 7 };
        console.log(float(1), match(2), enum, bytes, new, f64, counts, box.size, box.get, counts.get("a"));
        console.log(enum < f64, match(3));"#,
        &["2412345679", "true6"],
    );
}

#[test]
fn modules_docs_and_reviews_include_the_new_types() {
    let work = Work::new(
        "import { Size, Box, cost } from \"./sizes.blasto\";
function main(): void {
    const box: Box<Size> = { value: Size.Big(2) };
    console.log(cost(box.value));
}",
    );
    let sizes = "export enum Size { Small, Big(cups: u32) }
export interface Box<T> { value: T; }
export function identity<T>(value: T): T { return value; }
export function cost(size: Size): float {
    return match (size) { Size.Small => 1.5, Size.Big(cups) => 1.25 * float(cups) };
}
";
    fs::write(work.0.join("sizes.blasto"), sizes).unwrap();
    let output = work.command(&["run", "main.blasto"]);
    assert_eq!(text(output.stdout), "2.5\n");

    let docs = text(work.command(&["doc", "main.blasto", "--json"]).stdout);
    let docs: Value = serde_json::from_str(&docs).unwrap();
    assert_eq!(docs["enums"][0]["name"], "Size");
    assert_eq!(docs["enums"][0]["variants"][1], "Big(cups: u32)");
    assert_eq!(docs["records"][0]["type_parameters"][0], "T");
    let signatures = docs["functions"].to_string();
    assert!(signatures.contains("function identity<T>(value: T): T"));

    let map = work.command(&["map", ".", "--find", "Size", "--source", "--json"]);
    let map: Value = serde_json::from_slice(&map.stdout).unwrap();
    assert_eq!(map["matches"][0]["kind"], "enum");
    assert_eq!(
        map["matches"][0]["source"],
        "export enum Size { Small, Big(cups: u32) }"
    );

    let private = sizes.replacen("export enum", "enum", 1);
    fs::write(work.0.join("sizes.blasto"), private).unwrap();
    let output = work.command(&["check", "main.blasto", "--json"]);
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["ok"], false, "{error}");
    assert!(error["message"].as_str().unwrap().contains("Size"));

    let before = "enum Light { Red }\nfunction main(): void {}\n";
    fs::write(work.0.join("before.blasto"), before).unwrap();
    let after = before.replace("Red", "Red, Green");
    fs::write(work.0.join("after.blasto"), after).unwrap();
    let diff = work.command(&["diff", "before.blasto", "after.blasto", "--json"]);
    let diff: Value = serde_json::from_slice(&diff.stdout).unwrap();
    assert_eq!(diff["api_changed"], true);
    assert_eq!(diff["enums"][0]["kind"], "changed");
}

#[test]
fn rust_blocks_and_doc_tests_can_use_the_new_values() {
    let source = r#"enum Light { Red }
/// test(half(5.0) === 2.5);
function half(n: float): float { return rust(float) { n / 2.0 }; }
function size(raw: bytes): u32 { return rust(u32) { raw.len() as u32 }; }
test(half(1.0) === 0.5);
test(size(Bytes.fromString("Tea")) === 3);
function main(): void { console.log(rust(float) { f64::NAN }); }"#;
    tests_pass(source, 2);
    let work = Work::new(source);
    let output = work.command(&["test", "main.blasto", "--doc", "--json"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], true, "{report}");
    let output = work.command(&["run", "main.blasto"]);
    assert!(!output.status.success());
    assert!(text(output.stderr).contains("float result out of range"));
    main_prints(
        "",
        r#"const zero = rust { -0.0f64 };
        console.log(zero, " ", JSON.stringify([zero, Math.abs(-0.0)]));"#,
        &["0 [0,0]"],
    );
}

#[test]
fn floats_normalize_zero_and_check_integer_boundaries() {
    main_prints(
        "",
        r#"console.log(JSON.stringify([Math.ceil(-0.1), Math.round(-0.1), Math.trunc(-0.1)]));
        console.log(Math.round(-2.5), " ", i64(-9223372036854775808.0));
        if (const n = i64(9223372036854775808.0)) { console.log(n); } else { console.log("signed overflow"); }
        if (const n = u64(18446744073709551616.0)) { console.log(n); } else { console.log("unsigned overflow"); }
        const values: float[] = JSON.parse("[-0,0.25,1E+2]");
        console.log(JSON.stringify(values));
        for (const json of ["[-01]", "[1e+]", "[+1]"]) {
            if (const bad: float[] = JSON.parse(json)) { console.log(bad.length); } else { console.log("bad"); }
        }"#,
        &[
            "[0,0,0]",
            "-3 -9223372036854775808",
            "signed overflow",
            "unsigned overflow",
            "[0,0.25,100]",
            "bad",
            "bad",
            "bad",
        ],
    );
}

#[test]
fn bytes_slices_and_json_preserve_only_canonical_base64() {
    main_prints(
        "",
        r#"const raw = Bytes.fromString("é");
        console.log(raw.slice(2, 1).length, " ", raw.slice(3, 4).length);
        console.log(Bytes.toString(raw.slice(0, 1)) ?? "split");
        const data: bytes[] = JSON.parse('["","/w=="]');
        console.log(JSON.stringify(data), " ", Bytes.toBase64Url(data[1]));
        for (const json of ['["/x=="]', '["_w=="]', '["A==="]', '["/w"]']) {
            if (const bad: bytes[] = JSON.parse(json)) { console.log(bad.length); } else { console.log("bad"); }
        }"#,
        &[
            "0 0",
            "split",
            r#"["","\/w=="] _w"#,
            "bad",
            "bad",
            "bad",
            "bad",
        ],
    );
}

#[test]
fn bytes_limits_apply_to_the_result() {
    stops(
        "const half = Bytes.fromString(\"x\".repeat(524288));\nconst full = half + half;\nconst extra = full + Bytes.from([1]);",
        "bytes result exceeds 1 MiB in main at line 4, column 20",
    );
    stops(
        "const raw = Bytes.fromString(\"x\".repeat(786433));\nconsole.log(Bytes.toBase64(raw).length);",
        "text result exceeds 1 MiB in main at line 3, column 13",
    );
}
