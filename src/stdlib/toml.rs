//! `blasto:toml`: TOML 1.0 text to and from JSON text.
use super::{Function, Input, Module, WorkerHost};

const JSON: &[Input] = &[Input::Text("jsonText")];
const TEXT: &[Input] = &[Input::Text("tomlText")];

pub(super) static MODULE: Module = Module {
    name: "toml",
    uses_http: false,
    functions: &[
        Function {
            name: "parse",
            rust: "blasto_toml_parse",
            inputs: TEXT,
        },
        Function {
            name: "stringify",
            rust: "blasto_toml_stringify",
            inputs: JSON,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("format", "stringify"),
        ("decode", "parse"),
        ("encode", "stringify"),
        ("load", "parse"),
        ("dump", "stringify"),
    ],
    runtime: include_str!("toml.rs.template"),
    // The runtime does all the work, so it is the same in tests and on every
    // target.
    offline: "",
    native: "",
    crates: "",
    worker: Some(WorkerHost {
        rust: "",
        javascript: "",
    }),
};

// Run the same code that goes into every program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("value.rs.template");
    include!("toml.rs.template");

    fn parse(text: &str) -> Result<String, String> {
        blasto_toml_parse(text.into())
    }

    #[test]
    fn a_settings_file_becomes_one_object() {
        let text = r#"# Shop settings
name = "Corner cafe"   # shown on the page
open = true
"opening hours" = [7, 19,]
site.address.city = "Oslo"
site.phone = '555-0100'

[owner]
name = "Ada"
since = 2024-02-29

[stock.tea]
count = 1_000

[[items]]
name = "Tea"
tags = [
  "hot", # one per line
  "green",
]
[items.size]
cups = 2

[[items]]
name = "Milk"
price = { amount = 1.50, currency.code = "NOK" }
"#;
        let json = concat!(
            r#"{"name":"Corner cafe","open":true,"opening hours":[7,19],"#,
            r#""site":{"address":{"city":"Oslo"},"phone":"555-0100"},"#,
            r#""owner":{"name":"Ada","since":"2024-02-29"},"stock":{"tea":{"count":1000}},"#,
            r#""items":[{"name":"Tea","tags":["hot","green"],"size":{"cups":2}},"#,
            r#"{"name":"Milk","price":{"amount":1.50,"currency":{"code":"NOK"}}}]}"#
        );
        assert_eq!(parse(text), Ok(json.into()));
        let windows = text.replace('\n', "\r\n");
        assert_eq!(parse(&windows), Ok(json.into()));
        assert_eq!(parse(&format!("\u{feff}{text}")), Ok(json.into()));
        assert_eq!(parse("\n# nothing here"), Ok("{}".into()));
    }

    #[test]
    fn each_kind_of_value_has_one_json_form() {
        for (toml, json) in [
            ("+5", "5"),
            ("-0", "-0"),
            ("0xFf", "255"),
            ("0o17", "15"),
            ("0b1_01", "5"),
            ("-9223372036854775808", "-9223372036854775808"),
            ("5e+22", "5e+22"),
            ("-1_0.2_5E-0_1", "-10.25E-01"),
            ("[]", "[]"),
            ("{}", "{}"),
            ("[ [1, 2], [\"a\"] ]", r#"[[1,2],["a"]]"#),
            (
                r#""a\tb\"\\\u00e9\U0001f375""#,
                "\"a\\tb\\\"\\\\\u{e9}\u{1f375}\"",
            ),
            (r#"'C:\new "x"'"#, r#""C:\\new \"x\"""#),
            ("\"\"\"\none\ntwo\"\"\"", r#""one\ntwo""#),
            ("\"\"\"one \\\n\n   two\"\"\"", r#""one two""#),
            ("\"\"\"say \"\"hi\"\"\"\"\"", r#""say \"\"hi\"\"""#),
            ("'''\na\\b\n'c''''", r#""a\\b\n'c'""#),
            ("\"\"", "\"\""),
            ("\"\"\"\"\"\"", "\"\""),
            ("07:32:00.5", r#""07:32:00.5""#),
            ("1979-05-27 07:32:00", r#""1979-05-27 07:32:00""#),
            (
                "1979-05-27T07:32:00.99-07:00",
                r#""1979-05-27T07:32:00.99-07:00""#,
            ),
            ("1979-05-27t07:32:00z", r#""1979-05-27t07:32:00z""#),
        ] {
            let text = format!("a = {toml} # note");
            assert_eq!(parse(&text), Ok(format!("{{\"a\":{json}}}")), "{toml}");
        }
        for toml in [
            "",
            "Tea",
            "01",
            "+-1",
            "--1",
            "1.",
            ".5",
            "1__0",
            "_1",
            "1_",
            "0x",
            "0x_1",
            "-0x1",
            "1e",
            "1_e5",
            "1e_5",
            "1._5",
            "9223372036854775808",
            "0xffffffffffffffff",
            "inf",
            "-nan",
            "True",
            "[1 2]",
            "[1",
            "[,]",
            "{a = 1,}",
            "{a = 1",
            "{a = 1\n}",
            "{a = 1, a = 2}",
            "{a.b = 1, a = 2}",
            "{a = {b = 1}, a.c = 2}",
            "\"a",
            "\"a\nb\"",
            "'a",
            "\"\"\"a\"\"",
            "\"\"\"a\"\"\"\"\"\"",
            r#""\x""#,
            r#""\ud800""#,
            "\"\u{1}\"",
            "1 2",
            "2023-02-29",
            "2024-13-01",
            "24:00:00",
            "07:32",
            "2024-01-01T",
            "2024-01-01T07:32:00+25:00",
            "2024-01-01 07:32:00.",
        ] {
            assert!(parse(&format!("a = {toml}")).is_err(), "{toml}");
        }
    }

    #[test]
    fn tables_can_grow_only_where_toml_allows_it() {
        for (text, json) in [
            ("[a.b]\nc = 1\n[a]\nd = 2", r#"{"a":{"b":{"c":1},"d":2}}"#),
            (
                "[a]\nb.c = 1\nb.d = 2\n[a.b.e]",
                r#"{"a":{"b":{"c":1,"d":2,"e":{}}}}"#,
            ),
            (
                "[[a]]\n[a.b]\n[[a]]\n[a.b]\nc = 1",
                r#"{"a":[{"b":{}},{"b":{"c":1}}]}"#,
            ),
            (
                "[[a.b]]\n[[a.b.c]]\nd = 1",
                r#"{"a":{"b":[{"c":[{"d":1}]}]}}"#,
            ),
            ("[ a . 'b.c' ]\n1 = 2", r#"{"a":{"b.c":{"1":2}}}"#),
        ] {
            assert_eq!(parse(text), Ok(json.into()), "{text}");
        }
        for (text, line) in [
            ("a = 1\na = 2", 2),
            ("[a]\n[a]", 2),
            ("a = 1\n[a]", 2),
            ("a = 1\n[a.b]", 2),
            ("a = {}\n[a.b]", 2),
            ("a = [{}]\n[[a]]", 2),
            ("[a]\n[[a]]", 2),
            ("[[a]]\n[a]", 2),
            ("[a]\nb.c = 1\n[a.b]", 3),
            ("[a.b]\nc = 1\n[a]\nb.d = 2", 4),
            ("a.b = 1\na.b.c = 2", 2),
            ("[a", 1),
            ("[]", 1),
            ("[[a]", 1),
            ("[a] b = 1", 1),
            ("= 1", 1),
            ("a", 1),
            ("a = 1 b = 2", 1),
            ("caf\u{e9} = 1", 1),
            ("a = 1 # \u{7}", 1),
            ("a = 1\r", 1),
        ] {
            let reason = parse(text).unwrap_err();
            assert!(
                reason.starts_with(&format!("line {line}: ")),
                "{text}: {reason}"
            );
        }
        let deep = "a = ".to_owned() + &"[".repeat(5000);
        assert!(parse(&deep).unwrap_err().contains("64 levels"));
        let names = "[".to_owned() + &"a.".repeat(5000) + "a]";
        assert!(parse(&names).unwrap_err().contains("64 levels"));
    }

    #[test]
    fn an_object_survives_a_round_trip() {
        let json = concat!(
            r#"{"items":[{"name":"Tea","sizes":[1,2]},{"name":"Milk","parts":[{"a":1}]}],"#,
            r#""owner":{"home":{"city":"Oslo"}},"name":"A \"B\"\n","empty":{},"none":[],"#,
            r#""mixed":[1,{"a b":true,"c":{}}],"rate":1.5,"gone":null}"#
        );
        let toml = r#"name = "A \"B\"\n"
none = []
mixed = [1, { "a b" = true, c = {} }]
rate = 1.5

[[items]]
name = "Tea"
sizes = [1, 2]

[[items]]
name = "Milk"

[[items.parts]]
a = 1

[owner.home]
city = "Oslo"

[empty]"#;
        let text = blasto_toml_stringify(json.into()).unwrap();
        assert_eq!(text, toml.replace("\r\n", "\n"));
        let read = |json: &str| serde_json::from_str::<serde_json::Value>(json).unwrap();
        let mut expected = read(json);
        // TOML has no null, so an empty field is left out.
        expected.as_object_mut().unwrap().remove("gone");
        assert_eq!(read(&parse(&text).unwrap()), expected);

        assert_eq!(blasto_toml_stringify("{}".into()), Ok(String::new()));
        let inline = blasto_toml_stringify(r#"{"a":[{"b":null},1]}"#.into());
        assert_eq!(inline, Ok("a = [{}, 1]".into()));
        for json in [
            "[]",
            "3",
            r#"{"a":[null]}"#,
            r#"{"a":9223372036854775808}"#,
            "{",
        ] {
            assert!(blasto_toml_stringify(json.into()).is_err(), "{json}");
        }
    }
}
