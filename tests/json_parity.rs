//! Check the same Blasto program against typed serde_json values on each target.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    name: String,
    count: u8,
    bought: bool,
}

#[test]
fn native() {
    compare("native");
}

#[test]
#[ignore = "requires Node.js 22+ and rustup target add wasm32-wasip1"]
fn wasi() {
    compare("wasm32-wasip1");
}

struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compare(target: &str) {
    let dir = std::env::temp_dir().join(format!("blasto json {target} {}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let work = Work(dir);
    let mut build = Command::new(env!("CARGO_BIN_EXE_blasto"));
    build.args(["build", "benchmarks/json-parity/parity.blasto", "--release"]);
    let exe = if target == "native" {
        work.0
            .join(format!("parity{}", std::env::consts::EXE_SUFFIX))
    } else {
        build.args(["--target", target]);
        work.0.join("parity.wasm")
    };
    let output = build.arg("-o").arg(&exe).output().unwrap();
    assert!(output.status.success(), "{target} build: {output:?}");

    let run = |mode: &str, input: &str| -> Vec<Value> {
        let mut runner = if target == "native" {
            Command::new(&exe)
        } else {
            let mut node = Command::new("node");
            node.args(["--no-warnings", "tests/wasi.mjs"]).arg(&exe);
            node
        };
        let output = runner.args([mode, input]).output().unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{target} {mode} {input:?}: {output:?}"
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        stdout
            .lines()
            .map(|line| {
                serde_json::from_str(line).unwrap_or_else(|err| {
                    panic!("{target} {mode} {input:?}: invalid output {line:?}: {err}")
                })
            })
            .collect()
    };

    let mut encoded = 0;
    for input in ["", "Café / Cafe\u{301} 🍵", "\"\\/\n\r\t\u{8}\u{c}\u{1f}"] {
        let tea = Item {
            name: input.into(),
            count: 2,
            bought: false,
        };
        let milk = Item {
            name: "Milk".into(),
            count: 1,
            bought: true,
        };
        let expected = json!([
            input,
            -7,
            true,
            [input, "", input],
            [false, true],
            [1, 0, 1],
            tea,
            [tea],
            [],
            [tea, milk]
        ]);
        let actual = run("encode", input);
        encoded += actual.len();
        assert_eq!(Value::Array(actual), expected, "{target} encode {input:?}");
    }

    let mut decoded = 0;
    let mut differences = Vec::new();
    for &input in LISTS {
        let actual = run("decode", input);
        let expected = [
            ("string", decode::<String>(input)),
            ("boolean", decode::<bool>(input)),
            ("i8", decode::<i8>(input)),
            ("i16", decode::<i16>(input)),
            ("i32", decode::<i32>(input)),
            ("i64", decode::<i64>(input)),
            ("u8", decode::<u8>(input)),
            ("u16", decode::<u16>(input)),
            ("u32", decode::<u32>(input)),
            ("u64", decode::<u64>(input)),
            ("Item", decode::<Item>(input)),
        ];
        assert_eq!(actual.len(), expected.len(), "{target} decode {input:?}");
        decoded += actual.len();
        for (got, (kind, reference)) in actual.into_iter().zip(expected) {
            if got != reference {
                println!("{target} [{kind}] {input}: Blasto {got}, serde_json {reference}");
                differences.push((input, kind, got, reference));
            }
        }
    }
    println!("{target}: {encoded} encodings, {decoded} list checks, {} differences (null means rejection)", differences.len());

    // Pin both sides of each difference, including the rejected input.
    let mut known = vec![];
    for kind in ["i8", "i16", "i32", "i64"] {
        known.push(("[-0]", kind, json!([0]), Value::Null));
    }
    known.push((
        POSITIONAL,
        "Item",
        Value::Null,
        json!([{"name":"Tea","count":2,"bought":false}]),
    ));
    assert_eq!(
        differences, known,
        "{target}: (input, type, Blasto, serde_json)"
    );
}

// Deserialize from the original text so escaped duplicate keys stay visible.
// Only lists can succeed, so null unambiguously represents a rejected input.
fn decode<T: DeserializeOwned + Serialize>(input: &str) -> Value {
    serde_json::to_value(serde_json::from_str::<Vec<T>>(input).ok()).unwrap()
}

const POSITIONAL: &str = r#"[["Tea",2,false]]"#;
const LISTS: &[&str] = &[
    "[]",
    " \r\n[ ]\t",
    "",
    " \t",
    "null",
    "{}",
    "[",
    "[1",
    "[1 2]",
    "[1,]",
    "[] tail",
    "[null]",
    "[[1]]",
    "[true,false,true]",
    "[true,0]",
    "[0,1,0]",
    r#"["Café","Cafe\u0301","caf\u00e9","🍵","\ud83c\udf75",""]"#,
    r#"["\"\\\/\b\f\n\r\t\u0000\u001f"]"#,
    r#"["ok","\q"]"#,
    r#"["\ud800"]"#,
    r#"["\udc00"]"#,
    r#"["\u12"]"#,
    "[\"a\nb\"]",
    "[-128,127]",
    "[0,255]",
    "[-129,128]",
    "[256]",
    "[-32768,32767]",
    "[65535]",
    "[-2147483648,2147483647]",
    "[4294967295]",
    "[-9223372036854775808,9223372036854775807]",
    "[18446744073709551615]",
    "[-9223372036854775809]",
    "[18446744073709551616]",
    "[-0]",
    "[01]",
    "[1.0]",
    "[1e0]",
    r#"[1,"2"]"#,
    r#"[{"bought":false,"\u006eame":"Café \"Tea\"","count":2},{"name":"","count":255,"bought":true}]"#,
    r#"[{"name":"Tea","count":2}]"#,
    r#"[{"name":"Tea","count":2,"bought":true,"more":1}]"#,
    r#"[{"name":"Tea","\u006eame":"Milk","count":2,"bought":true}]"#,
    r#"[{"name":"Tea","count":256,"bought":true}]"#,
    r#"[{"name":"Tea","count":2,"bought":"true"}]"#,
    POSITIONAL,
];
