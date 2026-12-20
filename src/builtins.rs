//! The names available in Blasto. No lookup of arbitrary Rust crates or symbols.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Ty {
    Int,
    Bool,
    Str,
}

impl std::fmt::Display for Ty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Int => "i64",
            Self::Bool => "bool",
            Self::Str => "str",
        })
    }
}

pub(crate) struct Builtin {
    pub name: &'static str,
    // Generic arguments (lists or JSON values) are checked by the emitted Rust.
    pub inputs: &'static [Option<Ty>],
    pub result: Ty,
    example: &'static str,
    description: &'static str,
}

use Ty::{Bool, Int, Str};
const TABLE: &[Builtin] = &[
    Builtin {
        name: "text.join",
        example: "text.join([\"Tea\", \" time\"])",
        description: "Join a list of strings without a separator.",
        inputs: &[None],
        result: Str,
    },
    // The frontend compiles this literal directly so variables are type checked.
    Builtin {
        name: "html.template",
        example: "html.template(\"<p>Tea</p>\")",
        description: "Build HTML from a string literal. Insert plain text with {{ name }}.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "html.escape",
        example: "html.escape(\"Tea & milk\")",
        description: "Escape special characters for HTML text.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "json.encode",
        example: "json.encode([4, 3, 2])",
        description: "Encode an integer, boolean, string, record or list as JSON.",
        inputs: &[None],
        result: Str,
    },
    Builtin {
        name: "text.bytes",
        example: "text.bytes(\"Café\")",
        description: "Count UTF-8 bytes.",
        inputs: &[Some(Str)],
        result: Int,
    },
    Builtin {
        name: "text.chars",
        example: "text.chars(\"Café\")",
        description: "Count Unicode scalar values.",
        inputs: &[Some(Str)],
        result: Int,
    },
    Builtin {
        name: "text.slice",
        example: "text.slice(\"Café\", 2, 2)",
        description:
            "Read up to count characters from a zero-based start. Both numbers must be nonnegative.",
        inputs: &[Some(Str), Some(Int), Some(Int)],
        result: Str,
    },
    Builtin {
        name: "text.replace",
        example: "text.replace(\"Tea\", \"Tea\", \"Coffee\")",
        description:
            "Replace each non-overlapping match. An empty search leaves the text unchanged.",
        inputs: &[Some(Str), Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.repeat",
        example: "text.repeat(\"Hi\", 2)",
        description: "Repeat text a nonnegative number of times.",
        inputs: &[Some(Str), Some(Int)],
        result: Str,
    },
    Builtin {
        name: "text.lower",
        example: "text.lower(\"TEA\")",
        description: "Change ASCII letters to lowercase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.upper",
        example: "text.upper(\"tea\")",
        description: "Change ASCII letters to uppercase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.trim",
        example: "text.trim(\"  Tea  \")",
        description: "Remove spaces, tabs, line breaks, vertical tabs and NUL from both ends.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.contains",
        example: "text.contains(\"Iced tea\", \"tea\")",
        description: "Check for an exact match anywhere in the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.starts_with",
        example: "text.starts_with(\"Iced tea\", \"Iced\")",
        description: "Check the beginning of the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.ends_with",
        example: "text.ends_with(\"Iced tea\", \"tea\")",
        description: "Check the end of the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.strip_prefix",
        example: "text.strip_prefix(\"Iced tea\", \"Iced \")",
        description: "Remove one exact match from the start. Otherwise return the original text.",
        inputs: &[Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.strip_suffix",
        example: "text.strip_suffix(\"Iced tea\", \" tea\")",
        description: "Remove one exact match from the end. Otherwise return the original text.",
        inputs: &[Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "math.abs",
        example: "math.abs(-3)",
        description: "Return the absolute value. The smallest i64 causes overflow.",
        inputs: &[Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.min",
        example: "math.min(4, 7)",
        description: "Return the smaller number.",
        inputs: &[Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.max",
        example: "math.max(4, 7)",
        description: "Return the larger number.",
        inputs: &[Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.clamp",
        example: "math.clamp(12, 0, 10)",
        description: "Keep a number between two limits. The lower limit must come first.",
        inputs: &[Some(Int), Some(Int), Some(Int)],
        result: Int,
    },
];

pub(crate) fn find(name: &str) -> Option<&'static Builtin> {
    TABLE.iter().find(|entry| entry.name == name)
}

// Reserve the whole library namespace, including names added in future.
pub(crate) fn is_namespace(name: &str) -> bool {
    TABLE.iter().any(|entry| {
        entry
            .name
            .split_once('.')
            .is_some_and(|(prefix, _)| prefix == name)
    })
}

#[derive(serde::Serialize)]
struct Entry {
    name: &'static str,
    inputs: Vec<String>,
    result: String,
    example: &'static str,
    description: &'static str,
}

fn catalog() -> Vec<Entry> {
    let mut functions: Vec<_> = TABLE
        .iter()
        .map(|f| Entry {
            name: f.name,
            inputs: f
                .inputs
                .iter()
                .map(|ty| match ty {
                    Some(t) => t.to_string(),
                    None if f.name == "text.join" => "[str]".into(),
                    None => "value".into(),
                })
                .collect(),
            result: f.result.to_string(),
            example: f.example,
            description: f.description,
        })
        .collect();
    // These calls have contextual types and use separate parser paths.
    functions.extend([
        Entry {
            name: "len",
            inputs: vec!["[T]".into()],
            result: "u32".into(),
            example: "len([4, 3, 2])",
            description: "Count the items in a list. A helper named len overrides this function.",
        },
        Entry {
            name: "json.decode",
            inputs: vec!["str".into()],
            result: "[T]".into(),
            example: r#"let mut prices: [u32] = json.decode("[4,3,2]");"#,
            description: "Start a typed list of up to 1,024 values or flat records. With if let, else (too_big) binds true for a size limit and false for invalid data.",
        },
        Entry {
            name: "text.split",
            inputs: vec!["str".into(), "str".into()],
            result: "[str]".into(),
            example: r#"let mut items: [str] = text.split("Tea,Milk", ",");"#,
            description: "Start a typed list of up to 1,024 parts. Use a nonempty separator. Empty parts stay in the list.",
        },
    ]);
    functions.sort_by_key(|f| f.name);
    functions
}

pub(crate) fn print_catalog(json: bool) {
    let functions = catalog();
    if json {
        let functions = serde_json::to_string(&functions).expect("static library catalog");
        println!(r#"{{"ok":true,"schema":"blasto.builtins.v1","functions":{functions}}}"#);
    } else {
        for f in functions {
            println!("{}({}) -> {}", f.name, f.inputs.join(", "), f.result);
            println!("  {}\n  {}", f.description, f.example);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_the_compiler_and_contains_valid_examples() {
        let entries = catalog();
        assert_eq!(entries.len(), TABLE.len() + 3);
        assert!(entries.windows(2).all(|pair| pair[0].name < pair[1].name));
        for entry in entries {
            if let Some(function) = find(entry.name) {
                assert_eq!(entry.inputs.len(), function.inputs.len());
                assert_eq!(entry.result, function.result.to_string());
            } else {
                assert!(matches!(entry.name, "len" | "text.split" | "json.decode"));
            }
            let example = entry.example;
            assert!(example.contains(&format!("{}(", entry.name)));
            let statement = if example.starts_with("let ") {
                example.to_string()
            } else {
                format!("print({example})")
            };
            crate::frontend::translate(&format!("fn main() {{ {statement} }}")).unwrap();
        }
    }

    #[test]
    fn builtin_lookup_does_not_take_a_program_or_other_doc_mode() {
        let parse =
            |args: &[&str]| crate::Options::parse("doc", args.iter().map(|s| s.to_string()));
        let opts = parse(&["--json", "--builtins"]).unwrap();
        assert!(opts.json && opts.builtins);
        for args in [
            &["--builtins", "main.blasto"][..],
            &["--builtins", "--openapi"],
            &["--affected", "price", "--builtins"],
            &["--builtins", "--release"],
            &["--builtins", "--builtins"],
        ] {
            assert!(parse(args).is_err());
        }
    }
}
