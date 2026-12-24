//! `blasto:regex`: search text with a pattern through regex or `RegExp`.
use super::{Function, Input, Module, WorkerHost};

const SEARCH: &[Input] = &[Input::Text("pattern"), Input::Text("text")];

pub(super) static MODULE: Module = Module {
    name: "regex",
    uses_http: false,
    functions: &[
        Function {
            name: "isMatch",
            rust: "blasto_regex_is_match",
            inputs: SEARCH,
        },
        Function {
            name: "find",
            rust: "blasto_regex_find",
            inputs: SEARCH,
        },
        Function {
            name: "replaceAll",
            rust: "blasto_regex_replace_all",
            inputs: &[
                Input::Text("pattern"),
                Input::Text("text"),
                Input::Text("replacement"),
            ],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("test", "isMatch"),
        ("matches", "isMatch"),
        ("match", "find"),
        ("replace", "replaceAll"),
    ],
    runtime: include_str!("regex.rs.template"),
    offline: include_str!("regex_offline.rs.template"),
    native: include_str!("regex_native.rs.template"),
    crates: include_str!("regex.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("regex_worker.rs.template"),
        javascript: include_str!("regex_worker.mjs.template"),
    }),
};

// Compile the same checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("regex.rs.template");
    include!("regex_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_replacement_is_read_the_same_way_everywhere() {
        for (replacement, parts) in [
            ("tea", r#"["tea"]"#),
            ("", r#"[""]"#),
            ("$2, $1a", r#"["",2,", ",1,"a"]"#),
            ("$10", r#"["",1,"0"]"#),
            ("$$5 $ $x$", r#"["$5 $ $x$"]"#),
            ("$$$1", r#"["$",1,""]"#),
        ] {
            let result = blasto_regex_replace_all("(a)".into(), "a".into(), replacement.into());
            let data = message(result);
            assert_eq!(data["module"], "regex");
            assert_eq!(data["action"], "replaceAll");
            assert_eq!(data["parts"].to_string(), parts, "{replacement}");
        }
        let data = message(blasto_regex_find("[0-9]+".into(), "table 5".into()));
        assert_eq!(data["action"], "find");
        assert_eq!(data["pattern"], "[0-9]+");
        assert_eq!(data["text"], "table 5");
        assert_eq!(data["reasons"][1], BLASTO_REGEX_MISSING);
    }

    #[test]
    fn long_inputs_give_a_reason() {
        let check = |pattern: &str, text: &str| blasto_regex_is_match(pattern.into(), text.into());
        let large = "x".repeat(BLASTO_REGEX_LIMIT);
        assert_eq!(check(&"x".repeat(4096), &large), Ok(false));
        assert!(check(&"x".repeat(4097), "").is_err());
        assert!(check("x", &(large + "x")).is_err());
        assert!(check("x", "a\0b").is_err());
    }
}
