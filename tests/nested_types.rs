//! Records, lists, maps and sets inside each other. Each program goes through
//! the real CLI and has its output compared exactly.
#[path = "support/program.rs"]
mod program;
use program::*;

const ORDER: &str = "interface Address { city: string; zip: string; }
interface Customer { name: string; address: Address; tags: string[]; }
interface Item { name: string; price: u32; }
interface Order { customer: Customer; items: Item[]; stock: Map<string, u32>; seen: Set<u8>; grid: u32[][]; groups: Map<string, Item[]>; }
interface Page<T> { items: T[]; next: string; }";

const MAKE: &str = r#"const stock = new Map<string, u32>();
stock.set("tea", 3);
const groups: Map<string, Item[]> = new Map();
groups.set("hot", [{ name: "Tea", price: 4 }]);
groups.set("cold", []);
const order: Order = {
    customer: { name: "Sam", address: { city: "Lima", zip: "15001" }, tags: ["new", "vip"] },
    items: [{ name: "Tea", price: 4 }, { name: "Milk", price: 3 }],
    stock, seen: new Set([2, 1]), grid: [[1, 2], [], [3]], groups,
};
"#;

const JSON: &str = r#"{"customer":{"name":"Sam","address":{"city":"Lima","zip":"15001"},"tags":["new","vip"]},"items":[{"name":"Tea","price":4},{"name":"Milk","price":3}],"stock":{"tea":3},"seen":[1,2],"grid":[[1,2],[],[3]],"groups":{"cold":[],"hot":[{"name":"Tea","price":4}]}}"#;

#[test]
fn records_hold_records_lists_maps_and_sets() {
    let body = format!(
        r#"{MAKE}console.log(order.customer.address.city, " ", order.customer.tags[1], " ", order.items[1].name);
console.log(total(order), " ", order.stock.get("tea") ?? 0, " ", order.seen.has(2), " ", order.grid[2][0]);
if (const hot = order.groups.get("hot")) {{ console.log(hot[0].price); }} else {{ console.log("none"); }}
for (const item of order.items) {{ console.log(item.name, " ", item.price); }}
for (const row of order.grid) {{ console.log(row.length); }}
console.log((order.grid[9] ?? []).length, " ", order.grid[0][9] ?? 7);
const moved = move(order.customer, "Rome");
console.log(moved.address.city, " ", order.customer.address.city, " ", moved === order.customer);"#
    );
    let functions = format!(
        "{ORDER}
function total(order: Order): u32 {{ return order.items.reduce((sum, item) => sum + item.price, 0); }}
function move(customer: Customer, city: string): Customer {{
    return {{ name: customer.name, address: {{ city, zip: \"0\" }}, tags: customer.tags }};
}}"
    );
    main_prints(
        &functions,
        &body,
        &[
            "Lima vip Milk",
            "7 3 true 3",
            "4",
            "Tea 4",
            "Milk 3",
            "2",
            "0",
            "1",
            "0 7",
            "Rome Lima false",
        ],
    );
}

#[test]
fn nested_values_survive_a_json_round_trip() {
    let body = format!(
        r#"{MAKE}const json = JSON.stringify(order);
console.log(json);
const back: Order = JSON.parse(json);
console.log(back === order, " ", JSON.stringify(back) === json);
const page: Page<Page<Item>> = {{ items: [{{ items: [{{ name: "Tea", price: 4 }}], next: "b" }}], next: "" }};
const again: Page<Page<Item>> = JSON.parse(JSON.stringify(page));
console.log(again.items[0].items[0].name, " ", again === page);
const rows: string[][] = JSON.parse(" [ [\"a\", \"b\"], [] ] ");
console.log(rows.length, " ", rows[0][1], " ", JSON.stringify(rows));
const cups: Map<u8, u32[]> = JSON.parse("{{\"2\":[5],\"1\":[]}}");
console.log(JSON.stringify(cups));
const deep: u32[][][] = [[[1], [2, 3]], []];
console.log(JSON.stringify(deep), " ", deep[0][1][1]);"#
    );
    main_prints(
        ORDER,
        &body,
        &[
            JSON,
            "true true",
            "Tea true",
            r#"2 b [["a","b"],[]]"#,
            r#"{"1":[],"2":[5]}"#,
            "[[[1],[2,3]],[]] 3",
        ],
    );
}

#[test]
fn a_bad_nested_value_is_named_by_its_place() {
    let reason = r#"function reason(json: string): string {
    if (const order: Order = JSON.parse(json)) { return "ok"; } else { return "bad"; }
}"#;
    let read = |json: &str| format!("console.log(reason({json:?}));\n");
    let mut body = read(JSON);
    for (from, to) in [
        ("\"price\":3", "\"price\":-3"),
        ("\"city\":\"Lima\",", ""),
        ("[1,2],[],[3]", "[1,2],3"),
        ("\"tea\":3", "\"tea\":\"3\""),
        ("\"vip\"", "null"),
    ] {
        assert!(JSON.contains(from));
        body += &read(&JSON.replacen(from, to, 1));
    }
    main_prints(
        &format!("{ORDER}\n{reason}"),
        &body,
        &["ok", "bad", "bad", "bad", "bad", "bad"],
    );
    for (json, place) in [
        (
            r#"{"items":[{"name":"a","price":1},{"name":"b","price":-1}]}"#,
            "items[1].price",
        ),
        (r#"{"items":[{"name":"private"}]}"#, "items[0]"),
    ] {
        let source = format!(
            "{ORDER}\ninterface Cart {{ items: Item[]; }}\nfunction main(): void {{ const cart: Cart = JSON.parse({json:?}); console.log(cart.items.length); }}"
        );
        let work = Work::new(&source);
        let output = work.command(&["run", "main.blasto"]);
        assert!(!output.status.success());
        let stderr = text(output.stderr);
        assert!(stderr.contains(&format!("'{place}'")), "{stderr}");
        assert!(!stderr.contains("private"), "{stderr}");
    }
}

#[test]
fn growing_lists_hold_lists_and_records() {
    main_prints(
        ORDER,
        r#"let rows: u32[][] = [[1], [2]];
rows.push([3, 4]);
rows[0] = [9, 9];
const row = rows[2];
rows[2] = [];
console.log(JSON.stringify(rows), " ", row.length);
let pages: Page<Item>[] = [];
pages.push({ items: [{ name: "Tea", price: 4 }], next: "b" });
console.log(pages[0].items[0].name, " ", pages.map(page => page.items.length)[0]);
const left = ["a"];
const right = ["b", "c"];
const both = [left, right];
console.log(both.map(list => list.length).reduce((sum, n) => sum + n, 0), " ", both[1][0]);
const words = ["a b", "c"].map(line => line.split(" "));
console.log(JSON.stringify(words), " ", words.flatMap(line => line).join("-"));
const tagged = [{ name: "Tea", price: 4 }, { name: "Milk", price: 3 }].filter(item => item.price > 3);
console.log(tagged[0].name);"#,
        &[
            "[[9,9],[2],[]] 2",
            "Tea 1",
            "3 b",
            r#"[["a","b"],["c"]] a-b-c"#,
            "Tea",
        ],
    );
}

#[test]
fn enums_can_carry_lists_and_records_can_hold_enums() {
    main_prints(
        "interface Item { name: string; }
enum Reply { Found(items: Item[], pages: u32[][]), Missing(reason: string) }
interface Log { replies: Reply[]; }
function show(reply: Reply): string {
    return match (reply) {
        Reply.Found(items, pages) => `${items[0].name} ${pages[0][1]}`,
        Reply.Missing(reason) => reason,
    };
}",
        r#"const log: Log = { replies: [Reply.Found([{ name: "Tea" }], [[1, 2]]), Reply.Missing("none")] };
for (const reply of log.replies) { console.log(show(reply)); }"#,
        &["Tea 2", "none"],
    );
}

#[test]
fn nested_values_work_in_tests_and_build_without_warnings() {
    let source = format!(
        r#"{ORDER}
function widest(rows: string[][]): u32 {{ return rows.reduce((most, row) => row.length > most ? row.length : most, 0); }}
test(widest([["a"], ["b", "c"], []]) === 2);
test([[1, 2], [3]] === [[1, 2], [3]]);
test([[1, 2], [3]].map(row => row.length) === [2, 1]);
function main(): void {{
{MAKE}const back: Order = JSON.parse(JSON.stringify(order));
console.log(back.items.length, " ", widest([["a"]]));
}}
"#
    );
    tests_pass(&source, 3);
    no_warnings(&source);
}

#[test]
fn nested_mistakes_are_explained() {
    for (body, line, problem) in [
        (
            "const rows: u32[][] = [[1]];\nrows[0][0] = 5;",
            8,
            "a value inside `rows` is a copy",
        ),
        (
            "const rows: u32[][] = [[1]];\nrows[0].push(5);",
            8,
            "a value inside `rows` is a copy",
        ),
        (
            "const page: Page<Item> = { items: [], next: \"\" };\npage.items.push({ name: \"Tea\", price: 3 });",
            8,
            "as in `let items = page.items;`",
        ),
        (
            "const page: Page<Item> = { next: \"\",\nitems: [{ name: \"Tea\", cost: 3 }] };",
            8,
            "unknown field `cost` in `Item`",
        ),
        (
            "const page: Page<Item> = { next: \"\",\nitems: [{ name: \"Tea\", price: \"3\" }] };",
            7,
            "expected `u32`, found `string`",
        ),
    ] {
        // A wrong type points to the start of its statement.
        let code = if line == 7 { "compile" } else { "parse" };
        main_rejected(ORDER, body, line, code, problem);
    }
    for (source, problem) in [
        (
            "interface Tree { children: Tree[]; }",
            "cannot contain itself",
        ),
        (
            "interface A { b: Map<string, B>; }\ninterface B { a: A[]; }",
            "cannot contain itself",
        ),
    ] {
        let source = format!("{source}\nfunction main(): void {{}}");
        let work = Work::new(&source);
        let output = work.command(&["check", "main.blasto", "--json"]);
        assert!(!output.status.success());
        assert!(text(output.stdout).contains(problem), "{source}");
    }
}

#[test]
fn a_nested_list_has_the_same_limit_as_any_list() {
    let many = |count: usize| format!("[[{}1]]", "1,".repeat(count - 1));
    for (count, expected) in [(1024, "1024"), (1025, "full")] {
        let source = "function main(json: string): void {
    if (const rows: u32[][] = JSON.parse(json)) { console.log(rows[0].length); }
    else (const tooBig) { console.log(tooBig ? \"full\" : \"bad\"); }
}";
        prints(source, &[&many(count)], &[expected]);
    }
}

#[test]
fn nested_maps_require_unique_canonical_json_keys() {
    let read = r#"function read(json: string): string {
    if (const groups: Map<boolean, Map<i8, Set<u8>>> = JSON.parse(json)) {
        return JSON.stringify(groups);
    } else (const full) { return full ? "full" : "bad"; }
}"#;
    let body = [
        r#"{"true":{"10":[3,1,3],"2":[],"-128":[]},"false":{}}"#,
        r#"{"True":{}}"#,
        r#"{"true":{"-0":[]}}"#,
        r#"{"true":{"128":[]}}"#,
        r#"{"true":{"1":[],"\u0031":[]}}"#,
    ]
    .map(|json| format!("console.log(read({json:?}));"))
    .join("\n");
    main_prints(
        read,
        &body,
        &[
            r#"{"false":{},"true":{"-128":[],"2":[],"10":[1,3]}}"#,
            "bad",
            "bad",
            "bad",
            "bad",
        ],
    );
}

#[test]
fn nested_map_and_set_limits_count_distinct_entries() {
    let source = r#"function main(json: string): void {
    if (const groups: Map<u32, Set<u32>> = JSON.parse(json)) {
        groups.set(0, new Set<u32>([7]));
        console.log(groups.size, " ", JSON.stringify(groups.get(0) ?? new Set<u32>()));
    } else (const full) { console.log(full ? "full" : "bad"); }
}"#;
    let keys = (0..1024)
        .map(|i| format!(r#""{i}":[]"#))
        .collect::<Vec<_>>()
        .join(",");
    let values = (0..1024)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    prints(source, &[&format!("{{{keys}}}")], &["1024 [7]"]);
    prints(source, &[&format!(r#"{{{keys},"1024":[]}}"#)], &["full"]);
    prints(source, &[&format!(r#"{{"0":[{values},0]}}"#)], &["1 [7]"]);
    prints(source, &[&format!(r#"{{"0":[{values},1024]}}"#)], &["full"]);
}
