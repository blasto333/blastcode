//! `blasto:json`: read and tidy JSON text through serde_json or a Worker's
//! `JSON`. Use the built-in `JSON.parse` to fill an interface.
use super::{Function, Input, Module, WorkerHost};

const JSON: &[Input] = &[Input::Text("jsonText")];

pub(super) static MODULE: Module = Module {
    name: "json",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_json_get",
            inputs: &[Input::Text("jsonText"), Input::Text("pointer")],
        },
        Function {
            name: "pretty",
            rust: "blasto_json_pretty",
            inputs: JSON,
        },
        Function {
            name: "minify",
            rust: "blasto_json_minify",
            inputs: JSON,
        },
        Function {
            name: "validate",
            rust: "blasto_json_validate",
            inputs: JSON,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("pointer", "get"),
        ("format", "pretty"),
        ("stringify", "minify"),
        ("isValid", "validate"),
    ],
    runtime: include_str!("json.rs.template"),
    offline: include_str!("json_offline.rs.template"),
    native: include_str!("json_native.rs.template"),
    crates: include_str!("json.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("json_worker.rs.template"),
        javascript: include_str!("json_worker.mjs.template"),
    }),
};

// Run the same code that goes into every native program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("json.rs.template");
    include!("json_native.rs.template");

    #[test]
    fn a_pointer_finds_one_value() {
        let menu = r#"{"items":[{"name":"Mint \"tea\"","price":3}],"a/b":{"~":null},"open":true}"#;
        let get = |pointer: &str| blasto_json_get(menu.into(), pointer.into());
        for (pointer, value) in [
            ("/items/0/name", "Mint \"tea\""),
            ("/items/0/price", "3"),
            ("/a~1b", r#"{"~":null}"#),
            ("/a~1b/~0", "null"),
            ("/open", "true"),
        ] {
            assert_eq!(get(pointer), Ok(value.into()), "{pointer}");
        }
        for pointer in ["/items/1", "/items/00", "/items/-", "/open/x", "/Open", "/"] {
            let missing = Err(BLASTO_JSON_MISSING.into());
            assert_eq!(get(pointer), missing, "{pointer}");
        }
        for pointer in ["items", "/a~b", "/a~"] {
            assert!(get(pointer).unwrap_err().contains("start the pointer"));
        }
        assert!(blasto_json_get("[1".into(), String::new()).is_err());
        assert!(blasto_json_get(r#""a\u0000b""#.into(), String::new()).is_err());
    }

    #[test]
    fn a_long_number_is_never_rounded() {
        let long = "[12345678901234567890123, 1.50]";
        let get = |pointer: &str| blasto_json_get(long.into(), pointer.into());
        for pointer in ["", "/0"] {
            assert_eq!(get(pointer), Err(BLASTO_JSON_LARGE.into()));
        }
        assert_eq!(get("/1"), Ok("1.5".into()));
        let id = "18446744073709551615";
        assert_eq!(blasto_json_get(id.into(), String::new()), Ok(id.into()));
        let short = blasto_json_minify(long.into());
        assert_eq!(short, Ok("[12345678901234567890123,1.50]".into()));
    }

    #[test]
    fn layout_changes_only_the_spaces_between_values() {
        let json = "{ \"a b\" : [ 1,\t{ } , [ ] ,\"x, \\\" [\\\\\" ],\r\n\"c\":{\"d\":[[true]]}}";
        let short = r#"{"a b":[1,{},[],"x, \" [\\"],"c":{"d":[[true]]}}"#;
        let tidy = r#"{
  "a b": [
    1,
    {},
    [],
    "x, \" [\\"
  ],
  "c": {
    "d": [
      [
        true
      ]
    ]
  }
}"#
        .replace("\r\n", "\n");
        assert_eq!(blasto_json_minify(json.into()), Ok(short.into()));
        assert_eq!(blasto_json_pretty(json.into()), Ok(tidy.clone()));
        assert_eq!(blasto_json_pretty(short.into()), Ok(tidy.clone()));
        assert_eq!(blasto_json_minify(tidy), Ok(short.into()));
        for json in ["5", "\"a  b\"", "null"] {
            assert_eq!(blasto_json_pretty(json.into()), Ok(json.into()));
        }
    }

    #[test]
    fn mistakes_and_large_text_give_an_answer() {
        for (json, valid) in [("{}", true), ("[1,]", false), ("", false), ("{a:1}", false)] {
            assert_eq!(blasto_json_validate(json.into()), Ok(valid), "{json}");
            assert_eq!(blasto_json_pretty(json.into()).is_ok(), valid, "{json}");
        }
        let large = format!("\"{}\"", "x".repeat(BLASTO_JSON_LIMIT));
        assert!(blasto_json_validate(large).is_err());
        // Each item gets a line of its own, so this result would be too long.
        let wide = format!("[{}1]", "1,".repeat(BLASTO_JSON_LIMIT / 3));
        assert!(blasto_json_minify(wide.clone()).is_ok());
        assert!(blasto_json_pretty(wide).unwrap_err().contains("1 MiB"));
    }
}

// Inspect the message a Worker would get.
#[cfg(test)]
#[allow(dead_code)]
mod worker {
    use crate::json::quoted;

    include!("json.rs.template");
    include!("json_worker.rs.template");

    // Answer as a Worker does for valid JSON.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        let data: serde_json::Value = serde_json::from_str(request).unwrap();
        assert_eq!(data["module"], "json");
        assert_eq!(data["reasons"][1], BLASTO_JSON_MISSING);
        if data["action"] == "validate" {
            return Ok("true".into());
        }
        Ok(format!("{} {}", data["json"], data["pointer"]))
    }

    #[test]
    fn a_worker_reads_values_and_rust_keeps_the_layout() {
        let get = blasto_json_get("[1]".into(), "/0".into());
        assert_eq!(get, Ok(r#""[1]" "/0""#.into()));
        assert_eq!(blasto_json_validate("[1]".into()), Ok(true));
        assert_eq!(blasto_json_pretty("[1]".into()), Ok("[\n  1\n]".into()));
        assert_eq!(blasto_json_minify("[ 1 ]".into()), Ok("[1]".into()));
        // JavaScript accepts more levels than Rust does.
        let deep = "[".repeat(128) + &"]".repeat(128);
        assert!(blasto_json_pretty(deep).unwrap_err().contains("levels"));
    }
}
