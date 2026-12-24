//! `blasto:yaml`: YAML 1.2 text to and from JSON text.
use super::{Function, Input, Module, WorkerHost};

const JSON: &[Input] = &[Input::Text("jsonText")];
const TEXT: &[Input] = &[Input::Text("yamlText")];

pub(super) static MODULE: Module = Module {
    name: "yaml",
    uses_http: false,
    functions: &[
        Function {
            name: "parse",
            rust: "blasto_yaml_parse",
            inputs: TEXT,
        },
        Function {
            name: "stringify",
            rust: "blasto_yaml_stringify",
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
    runtime: include_str!("yaml.rs.template"),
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
    include!("yaml.rs.template");

    fn parse(text: &str) -> Result<String, String> {
        blasto_yaml_parse(text.into())
    }

    #[test]
    fn a_settings_file_becomes_one_object() {
        let text = r#"# Shop settings
---
name: Corner cafe   # shown on the page
open: true
url: https://example.com/#menu
owner:
  name: "Ada: owner"
  address:
      city: Oslo
hours: [7, 19]
items:
- name: Tea
  tags:
    - hot
    - green
-
  name: Milk
  tags: []
matrix:
  - - 1
    - 2
  - [3, 4]
size: {cups: 2, "big": false, note: null, bare}
empty:
last: ~
...
"#;
        let json = concat!(
            r#"{"name":"Corner cafe","open":true,"url":"https://example.com/#menu","#,
            r#""owner":{"name":"Ada: owner","address":{"city":"Oslo"}},"hours":[7,19],"#,
            r#""items":[{"name":"Tea","tags":["hot","green"]},{"name":"Milk","tags":[]}],"#,
            r#""matrix":[[1,2],[3,4]],"size":{"cups":2,"big":false,"note":null,"bare":null},"#,
            r#""empty":null,"last":null}"#
        );
        assert_eq!(parse(text), Ok(json.into()));
        assert_eq!(parse(&text.replace('\n', "\r\n")), Ok(json.into()));
        assert_eq!(parse(&format!("\u{feff}{text}")), Ok(json.into()));
        for text in ["", "\n# nothing here\n", "---\n", "---\n..."] {
            assert_eq!(parse(text), Ok("null".into()), "{text:?}");
        }
        let long = parse("[one\n  two,\n\n 3 # note\n , {a\n b: c}]");
        assert_eq!(long, Ok(r#"["one two",3,{"a b":"c"}]"#.into()));
        // JSON is also YAML.
        assert_eq!(parse(json), Ok(json.into()));
        assert_eq!(
            parse("{\n \"a\":[1,\n  2 # two\n ]\n}"),
            Ok(r#"{"a":[1,2]}"#.into())
        );
    }

    #[test]
    fn plain_words_keep_their_yaml_1_2_meaning() {
        for (yaml, json) in [
            ("no", r#""no""#),
            ("on", r#""on""#),
            ("False", "false"),
            ("NULL", "null"),
            ("nULL", r#""nULL""#),
            ("12", "12"),
            ("+12", "12"),
            ("-012", "-12"),
            ("000", "0"),
            ("0x1F", "31"),
            ("0o17", "15"),
            ("12345678901234567890123", "12345678901234567890123"),
            ("1.50", "1.50"),
            ("1.", "1.0"),
            ("-.5", "-0.5"),
            ("1.e+3", "1.0e+3"),
            ("1.2.3", r#""1.2.3""#),
            (".", r#"".""#),
            ("1e", r#""1e""#),
            ("0x", r#""0x""#),
            ("12:30", r#""12:30""#),
            ("2024-01-02", r#""2024-01-02""#),
            ("1_000", r#""1_000""#),
            ("-a", r#""-a""#),
            ("a#b", r#""a#b""#),
            ("a, [b]", r#""a, [b]""#),
            ("'it''s'", r#""it's""#),
            ("'a\\n'", r#""a\\n""#),
            (
                r#""\x41\u00e9\ud83c\udf75\/\e""#,
                "\"A\u{e9}\u{1f375}/\\u001b\"",
            ),
            (r#""""#, r#""""#),
            ("caf\u{e9}", "\"caf\u{e9}\""),
        ] {
            assert_eq!(parse(yaml), Ok(json.into()), "{yaml}");
            let list = format!("a:\n- {yaml} # note\n");
            assert_eq!(parse(&list), Ok(format!("{{\"a\":[{json}]}}")), "{yaml}");
        }
        let names = "1: a\ntrue: b\n\"c d\": e\n'f' : g\n? h\n";
        assert!(parse(names).is_err());
        let names = "1: a\ntrue: b\n\"c: d\": e\n'f' : g\na b: h\n";
        let json = r#"{"1":"a","true":"b","c: d":"e","f":"g","a b":"h"}"#;
        assert_eq!(parse(names), Ok(json.into()));
    }

    #[test]
    fn long_text_keeps_or_joins_its_lines() {
        for (yaml, json) in [
            ("|\n  one\n   two\n\n  three\n", r#""one\n two\n\nthree\n""#),
            ("|-\n  one\n  two\n\n", r#""one\ntwo""#),
            ("|+\n  one\n\n", r#""one\n\n""#),
            ("|+\n  one\n", r#""one\n""#),
            ("|\n  # not a comment\n", r##""# not a comment\n""##),
            ("|1-\n   one\n", r#""  one""#),
            ("| # note\n\n  one\n", r#""\none\n""#),
            (">\n  one\n  two\n\n  three\n", r#""one two\nthree\n""#),
            (">-\n  one\n    two\n  three\n", r#""one\n  two\nthree""#),
            ("|\n", r#""""#),
            ("one\n  two\n\n  three # note\n", r#""one two\nthree""#),
            (
                "\"one\n  two\n\n  three \\\n  four\\n\"\n",
                r#""one two\nthree four\n""#,
            ),
            ("'one\n  two'\n", r#""one two""#),
        ] {
            let text = format!("a: {yaml}b: 1\n");
            let want = format!("{{\"a\":{json},\"b\":1}}");
            assert_eq!(parse(&text), Ok(want), "{yaml:?}");
        }
        assert_eq!(parse("- |\n one\n- 2"), Ok(r#"["one\n",2]"#.into()));
        assert_eq!(parse("one\ntwo"), Ok(r#""one two""#.into()));
    }

    #[test]
    fn a_mistake_names_its_line() {
        for (text, line, reason) in [
            ("a: 1\na: 2", 2, "already has a value"),
            ("{a: 1, a: 2}", 1, "already has a value"),
            ("a: 1\n  b: 2", 2, "check the spaces"),
            ("a:\n    b: 1\n  c: 2", 3, "check the spaces"),
            ("a:\n  - 1\n - 2", 3, "check the spaces"),
            ("- 1\n  - 2\nb: 1", 3, "check the spaces"),
            ("- 1\nb: 1", 2, "check the spaces"),
            ("b: 1\n- 1", 2, "cannot share"),
            ("a: 1\nb", 2, "expected a name"),
            ("a:\n\tb: 1", 2, "not tabs"),
            ("a: b: c", 1, "put quotes around"),
            ("a: - 1", 1, "start a list"),
            ("a: &x 1", 1, "anchors"),
            ("a: 1\nb: *x", 2, "aliases"),
            ("a: !!str 1", 1, "tags"),
            ("a: @x", 1, "put quotes around"),
            ("a: %x", 1, "put quotes around"),
            ("? a", 1, "plain name"),
            ("%YAML 1.2\n---\na: 1", 1, "directives"),
            ("a: 1\n---\nb: 2", 2, "one document"),
            ("a: 1\n...\nb: 2", 3, "one document"),
            ("a: \"b", 1, "closing quote"),
            ("a: \"b\" c", 1, "new line"),
            ("a: \"\\q\"", 1, "escape"),
            ("a: [1, 2", 1, "closing bracket"),
            ("a: [\"1\" 2]", 1, "comma"),
            ("a: [{]", 1, "expected a value"),
            ("a: [b: 1]", 1, "comma"),
            ("a: [1] 2", 1, "new line"),
            ("a: | b", 1, "line after"),
            ("a: .inf", 1, ".inf"),
            ("a: 0xfffffffffffffffff", 1, "64 bits"),
            ("a: \u{1}", 1, "control character"),
        ] {
            let error = parse(text).unwrap_err();
            assert!(
                error.starts_with(&format!("line {line}: ")),
                "{text}: {error}"
            );
            assert!(error.contains(reason), "{text}: {error}");
        }
        for deep in [
            "[".repeat(5000),
            "- ".repeat(5000) + "1",
            "{a: ".repeat(5000),
        ] {
            assert!(parse(&deep).unwrap_err().contains("64 levels"));
        }
    }

    #[test]
    fn values_survive_a_round_trip() {
        let json = concat!(
            r#"{"name":"Corner cafe","code":"007","open":"yes","none":null,"empty":"","#,
            r#""list":[],"map":{},"rate":1.50,"items":[{"name":"Tea","tags":["a: b","- c"]},"#,
            r#"{"name":"é"}],"grid":[[1,2],[[]],[]],"a b: c":"line\nbreak\t# x "}"#
        );
        let yaml = r#"name: Corner cafe
code: "007"
open: "yes"
none: null
empty: ""
list: []
map: {}
rate: 1.50
items:
  - name: Tea
    tags:
      - "a: b"
      - "- c"
  - name: é
grid:
  - - 1
    - 2
  - - []
  - []
"a b: c": "line\nbreak\t# x ""#;
        let text = blasto_yaml_stringify(json.into()).unwrap();
        assert_eq!(text, yaml.replace("\r\n", "\n"));
        assert_eq!(parse(&text), Ok(json.into()));
        for json in [
            "null",
            "3",
            r#""1e3""#,
            r#""~""#,
            r#"" a""#,
            r#""a ""#,
            r#""---""#,
            r#""\u0085\u2028\ufeff""#,
            r##"["NO","n","Null","0x1","+1","-","?",":","a:","#"]"##,
            r#"[[[["x"]]],{"":{"":""}}]"#,
        ] {
            let text = blasto_yaml_stringify(json.into()).unwrap();
            assert_eq!(parse(&text), Ok(json.into()), "{text}");
        }
        // Each level adds spaces, so a small input can give a long result.
        let row = "[".repeat(60) + "1" + &",1".repeat(9000) + &"]".repeat(60);
        let error = blasto_yaml_stringify(row).unwrap_err();
        assert!(error.contains("the result exceeds 1 MiB"));
    }
}
