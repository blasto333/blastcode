//! `blasto:csv`: rows of text cells, as JSON text on the Blasto side.
use super::{Function, Input, Module, WorkerHost};

const JSON: &[Input] = &[Input::Text("jsonText")];
const TEXT: &[Input] = &[Input::Text("csvText")];

pub(super) static MODULE: Module = Module {
    name: "csv",
    uses_http: false,
    functions: &[
        Function {
            name: "parse",
            rust: "blasto_csv_parse",
            inputs: TEXT,
        },
        Function {
            name: "parseRecords",
            rust: "blasto_csv_parse_records",
            inputs: TEXT,
        },
        Function {
            name: "stringify",
            rust: "blasto_csv_stringify",
            inputs: JSON,
        },
        Function {
            name: "stringifyRecords",
            rust: "blasto_csv_stringify_records",
            inputs: JSON,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("read", "parse"),
        ("write", "stringify"),
        ("parseWithHeader", "parseRecords"),
        ("parseObjects", "parseRecords"),
        ("stringifyObjects", "stringifyRecords"),
        ("format", "stringify"),
    ],
    runtime: include_str!("csv.rs.template"),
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
    include!("csv.rs.template");

    fn rows(text: &str) -> Result<String, String> {
        blasto_csv_parse(text.into())
    }

    fn records(text: &str) -> Result<String, String> {
        blasto_csv_parse_records(text.into())
    }

    #[test]
    fn quotes_keep_commas_quotes_and_line_breaks_in_one_cell() {
        for (text, json) in [
            ("", "[]"),
            ("\n\r\n", "[]"),
            ("Tea", r#"[["Tea"]]"#),
            ("Tea,3\nMilk,2\n", r#"[["Tea","3"],["Milk","2"]]"#),
            ("Tea,3\r\nMilk,2\r\n", r#"[["Tea","3"],["Milk","2"]]"#),
            ("a,\n,b", r#"[["a",""],["","b"]]"#),
            ("\"\"", r#"[[""]]"#),
            ("\"\",", r#"[["",""]]"#),
            (" a , b ", r#"[[" a "," b "]]"#),
            ("\"Tea, hot\",\"5\"\" cup\"", r#"[["Tea, hot","5\" cup"]]"#),
            ("\"one\r\ntwo\",x\ny,z", r#"[["one\r\ntwo","x"],["y","z"]]"#),
            ("\u{feff}caf\u{e9},1", "[[\"caf\u{e9}\",\"1\"]]"),
            ("007,1.50", r#"[["007","1.50"]]"#),
        ] {
            assert_eq!(rows(text), Ok(json.into()), "{text:?}");
        }
        for (text, reason) in [
            ("a\n\"b", "line 2: a quoted cell has no closing quote"),
            ("\"a\nb\"c", "line 2: put a comma after the closing quote"),
            ("\"a\" ,b", "line 1: put a comma after the closing quote"),
        ] {
            assert_eq!(rows(text), Err(reason.into()), "{text:?}");
        }
        let reason = rows("x\n\n5\" cup").unwrap_err();
        assert!(reason.starts_with("line 3: put quotes around"), "{reason}");
    }

    #[test]
    fn a_header_names_the_cells_in_each_record() {
        let json = r#"[{"name":"Tea","price":"3"},{"name":"","price":""}]"#;
        assert_eq!(records("name,price\nTea,3\n,\n"), Ok(json.into()));
        for text in ["", "name,price", "name,price\r\n"] {
            assert_eq!(records(text), Ok("[]".into()), "{text:?}");
        }
        for (text, reason) in [
            ("a,b,a\n1,2,3", "line 1: two columns have the same name"),
            (
                "a,b\n\"1\n\",2\n3",
                "line 4: the row has 1 cells but the header has 2",
            ),
        ] {
            assert_eq!(records(text), Err(reason.into()), "{text:?}");
        }
        // Long names are repeated in each record.
        let large = format!("{}\n{}", "n".repeat(10_000), "1\n".repeat(200));
        assert!(records(&large).unwrap_err().contains("1 MiB"));
    }

    #[test]
    fn rows_and_records_survive_a_round_trip() {
        for json in [
            "[]",
            r#"[[""]]"#,
            r#"[["",""]]"#,
            r#"[[" a","b "],["Tea, hot","5\" cup"],["one\r\ntwo","\r"]]"#,
            "[[\"\\ufeffa\",\"\u{1f375}\"]]",
        ] {
            let text = blasto_csv_stringify(json.into()).unwrap();
            assert_eq!(rows(&text), Ok(json.into()), "{text:?}");
        }
        let json = r#"[{"full name":"Ada, L","city":""},{"full name":"\"Bo\"","city":"Oslo"}]"#;
        let text = blasto_csv_stringify_records(json.into()).unwrap();
        assert_eq!(text, "full name,city\n\"Ada, L\",\n\"\"\"Bo\"\"\",Oslo");
        assert_eq!(records(&text), Ok(json.into()));
        let one = r#"[{"note":""},{"note":"x"}]"#;
        let text = blasto_csv_stringify_records(one.into()).unwrap();
        assert_eq!(records(&text), Ok(one.into()));
    }

    #[test]
    fn numbers_booleans_and_missing_values_become_cells() {
        let text = blasto_csv_stringify(r#"[["Tea",3,1.50,true,false,null]]"#.into());
        assert_eq!(text, Ok("Tea,3,1.50,true,false,".into()));
        // Records can list their fields in a different order.
        let json = r#"[{"a":1,"b":2},{"b":3,"a":null}]"#;
        let text = blasto_csv_stringify_records(json.into());
        assert_eq!(text, Ok("a,b\n1,2\n,3".into()));
        for json in ["{}", "[1]", "[[]]", "[[[1]]]", "[[{}]]", "[[1],", "", "3"] {
            assert!(blasto_csv_stringify(json.into()).is_err(), "{json}");
        }
        for json in [
            "{}",
            "[[1]]",
            "[{}]",
            r#"[{"a":[1]}]"#,
            r#"[{"a":1},{"b":1}]"#,
            r#"[{"a":1},{}]"#,
            r#"[{"a":1},{"a":1,"b":2}]"#,
        ] {
            assert!(blasto_csv_stringify_records(json.into()).is_err(), "{json}");
        }
    }

    // The csv, yaml and toml modules share this reader.
    #[test]
    fn shared_json_values_are_read_exactly() {
        for json in [
            "null",
            "[true,false,null,-0,1.50,2E+10,12345678901234567890123]",
            r#"{"b":{"":[]},"a":[{}]}"#,
            r#""a\"\\\n\r\t\u0001\u2028\ufeff""#,
        ] {
            let value = blasto_value_read(json).unwrap();
            assert_eq!(blasto_value_json(&value), Ok(json.into()));
        }
        let escapes = blasto_value_read(r#" "\/\b\f\u00e9\ud83c\udf75" "#).unwrap();
        let json = "\"/\\u0008\\u000c\u{e9}\u{1f375}\"";
        assert_eq!(blasto_value_json(&escapes), Ok(json.into()));
        for json in [
            "",
            "[",
            "[1,]",
            "[1 2]",
            "{",
            "{a:1}",
            "{\"a\"}",
            "{\"a\":1,}",
            "01",
            "1.",
            ".5",
            "+1",
            "1e",
            "-",
            "NaN",
            "True",
            "'a'",
            "\"a",
            "\"\n\"",
            r#""\x""#,
            r#""\u12""#,
            r#""\ud83c""#,
            r#""\ud83cx""#,
            r#""\udf75""#,
            "1 2",
            "[1]]",
            r#"{"a":1,"a":2}"#,
        ] {
            assert!(blasto_value_read(json).is_err(), "{json}");
        }
        let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(blasto_value_read(&nested(65)).is_ok());
        let deep = blasto_value_read(&nested(66));
        assert_eq!(deep.err(), Some(BLASTO_VALUE_DEEP.into()));
        let large = format!("\"{}\"", "x".repeat(BLASTO_VALUE_LIMIT));
        assert!(blasto_value_read(&large).is_err());
        assert!(rows(&large).is_err());
        // Each tab takes two characters in the result.
        let tabs = "\t".repeat(BLASTO_VALUE_LIMIT * 3 / 4);
        assert!(rows(&tabs).unwrap_err().contains("the result exceeds"));
    }
}
