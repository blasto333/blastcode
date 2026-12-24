//! Read and write CSV, YAML and TOML files through the CLI. These modules are
//! plain Rust, so they work in tests and on every target.
#[path = "support/program.rs"]
mod program;
use program::*;

const TESTS: &str = r#"import { parse, parseRecords, stringify, stringifyRecords } from "blasto:csv";

interface Row { name: string; price: string; }

function names(text: string): string {
    const rows: Row[] = JSON.parse(parseRecords(text));
    return rows.map(row => row.name).join("|");
}

function cell(text: string, row: u32, column: u32): string {
    const rows: string[][] = JSON.parse(parse(text));
    return rows[row][column];
}

function reason(text: string): string {
    if (const rows: string = parse(text)) { return rows; } else (const problem) { return problem; }
}

@GET("/prices")
function prices(): string {
    const rows: Row[] = [{ name: "Tea, hot", price: "3" }, { name: "Milk", price: "" }];
    return stringifyRecords(JSON.stringify(rows));
}

test(names("name,price\n\"Tea, hot\",3\r\nMilk,2\n") === "Tea, hot|Milk");
test(cell("a,\"say \"\"hi\"\"\"\nb,\"two\nlines\"", 0, 1) === "say \"hi\"");
test(cell("a,b\nc,\"two\nlines\"", 1, 1) === "two\nlines");
test(reason("a\n\"b") === "line 2: a quoted cell has no closing quote");
test(prices() === "name,price\n\"Tea, hot\",3\nMilk,");
test(names(prices()) === "Tea, hot|Milk");
test(stringify("[[\"Tea\", 3, true, null]]") === "Tea,3,true,");
test((stringify("[1]") ?? "no rows") === "no rows");

function main(): void {
    console.log(prices());
}
"#;

fn shop(module: &str) -> String {
    let source = r#"import { parse, stringify } from "blasto:FORMAT";

interface Address { city: string; zip: string; }
interface Item { name: string; price: u32; tags: string[]; }
interface Shop { name: string; open: boolean; address: Address; items: Item[]; sizes: Map<string, float>; }

function read(text: string): Shop {
    const shop: Shop = JSON.parse(parse(text));
    return shop;
}

function write(shop: Shop): string {
    return stringify(JSON.stringify(shop));
}

function reason(text: string): string {
    if (const json: string = parse(text)) { return json; } else (const problem) { return problem; }
}

function example(): Shop {
    const sizes: Map<string, float> = new Map();
    sizes.set("small cup", 0.2);
    return {
        name: "Corner \"cafe\"", open: true, address: { city: "Oslo", zip: "0150" },
        items: [{ name: "Tea: hot", price: 3, tags: ["a # b", ""] }, { name: "yes", price: 2, tags: [] }],
        sizes,
    };
}

@GET("/shop")
function page(): string {
    return write(example());
}

test(read(write(example())) === example());
test(write(read(page())) === page());
CASES
function main(): void {
    console.log(page());
}
"#;
    let cases = match module {
        "yaml" => {
            r##"test(parse("# menu\ntea: 3\nlist:\n  - a\n  - {b: ~}\n") === "{\"tea\":3,\"list\":[\"a\",{\"b\":null}]}");
test(parse("note: |\n  one\n  two\n") === "{\"note\":\"one\\ntwo\\n\"}");
test(reason("a: 1\na: 2") === "line 2: this name already has a value");
test(stringify("[1, \"1\"]") === "- 1\n- \"1\"");"##
        }
        _ => {
            r#"test(parse("tea = 3 # cups\n[[list]]\na.b = 'c'\n") === "{\"tea\":3,\"list\":[{\"a\":{\"b\":\"c\"}}]}");
test(parse("day = 2026-12-23") === "{\"day\":\"2026-12-23\"}");
test(reason("a = 1\na = 2") === "line 2: this name already has a value");
test((stringify("[1]") ?? "not an object") === "not an object");"#
        }
    };
    source.replace("FORMAT", module).replace("CASES", cases)
}

#[test]
fn formats_run_in_tests() {
    tests_pass(TESTS, 8);
    for module in ["yaml", "toml"] {
        tests_pass(&shop(module), 6);
    }
}

#[test]
#[ignore = "requires the wasm32-wasip1 Rust target and Node.js 22+"]
fn formats_run_on_wasi() {
    wasi_tests_pass(TESTS, 8);
    for module in ["yaml", "toml"] {
        wasi_tests_pass(&shop(module), 6);
    }
}

#[test]
fn a_program_writes_readable_files() {
    prints(TESTS, &[], &["name,price", "\"Tea, hot\",3", "Milk,"]);
    prints(
        &shop("yaml"),
        &[],
        &[
            r#"name: "Corner \"cafe\"""#,
            "open: true",
            "address:",
            "  city: Oslo",
            "  zip: \"0150\"",
            "items:",
            "  - name: \"Tea: hot\"",
            "    price: 3",
            "    tags:",
            "      - \"a # b\"",
            "      - \"\"",
            "  - name: \"yes\"",
            "    price: 2",
            "    tags: []",
            "sizes:",
            "  small cup: 0.2",
        ],
    );
    prints(
        &shop("toml"),
        &[],
        &[
            r#"name = "Corner \"cafe\"""#,
            "open = true",
            "",
            "[address]",
            "city = \"Oslo\"",
            "zip = \"0150\"",
            "",
            "[[items]]",
            "name = \"Tea: hot\"",
            "price = 3",
            "tags = [\"a # b\", \"\"]",
            "",
            "[[items]]",
            "name = \"yes\"",
            "price = 2",
            "tags = []",
            "",
            "[sizes]",
            "\"small cup\" = 0.2",
        ],
    );
}

#[test]
fn formats_build_without_warnings_or_packages() {
    for source in [TESTS, &shop("yaml"), &shop("toml")] {
        no_warnings(source);
        let work = Work::new(source);
        let args = ["build", "main.blasto", "--emit=asm", "-o", "main.s"];
        let output = work.command(&args);
        assert!(output.status.success(), "{output:?}");
    }
}

#[test]
fn an_unhandled_mistake_names_the_module_and_the_line() {
    for (module, file, problem) in [
        (
            "csv",
            "a,b\\n\\\"c",
            "blasto:csv: line 2: a quoted cell has no closing quote",
        ),
        ("yaml", "a: 1\\n\\tb: 2", "blasto:yaml: line 2: "),
        (
            "toml",
            "a = 1\\nb = secret",
            "blasto:toml: line 2: expected a value",
        ),
    ] {
        let source = format!(
            "import {{ parse }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log(parse(\"{file}\"));\n}}"
        );
        let work = Work::new(&source);
        let output = work.command(&["run", "main.blasto"]);
        assert!(!output.status.success(), "{source}");
        let stderr = text(output.stderr);
        assert!(stderr.contains(problem), "{stderr}");
        assert!(!stderr.contains("secret"), "{stderr}");
    }
}

#[test]
fn wrong_types_and_names_stop_the_check() {
    for (module, name, call, problem) in [
        ("csv", "parse", "parse(5)", "expected `string`"),
        (
            "yaml",
            "stringify",
            "stringify()",
            "use `stringify(jsonText)`",
        ),
        (
            "toml",
            "parse",
            "parse(\"\", \"\")",
            "use `parse(tomlText)`",
        ),
    ] {
        let source = format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
        );
        let work = Work::new(&source);
        let output = work.command(&["check", "main.blasto", "--json"]);
        assert!(!output.status.success(), "{call}");
        let report = text(output.stdout);
        assert!(report.contains(problem), "{report}");
        assert!(report.contains("\"line\":3"), "{report}");
    }
}
