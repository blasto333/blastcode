//! The names available in Blasto. No lookup of arbitrary Rust crates or symbols.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Ty {
    Int,
    Bool,
    Str,
    Float,
    Bytes,
}

impl std::fmt::Display for Ty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Int => "i64",
            Self::Bool => "boolean",
            Self::Str => "string",
            Self::Float => "float",
            Self::Bytes => "bytes",
        })
    }
}

pub(crate) struct Builtin {
    // Internal Rust implementation key, also used by the PHP importer.
    pub name: &'static str,
    // The only public spelling recognized by the parser and shown to agents.
    public: &'static str,
    // Generic arguments (lists or JSON values) are checked by the emitted Rust.
    pub inputs: &'static [Option<Ty>],
    pub result: Ty,
    example: &'static str,
    description: &'static str,
}

use Ty::{Bool, Bytes, Float, Int, Str};
const TABLE: &[Builtin] = &[
    Builtin {
        name: "text.join",
        public: "array.join",
        example: r#"["Tea", " time"].join("")"#,
        description: "Join strings with a separator. Omit the separator for a comma.",
        inputs: &[None, Some(Str)],
        result: Str,
    },
    // The frontend compiles this literal directly so variables are type checked.
    Builtin {
        name: "html.template",
        public: "html.template",
        example: "html.template(\"<p>Tea</p>\")",
        description: "Build HTML from a string literal. Insert plain text with {{ name }}.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "html.escape",
        public: "html.escape",
        example: "html.escape(\"Tea & milk\")",
        description: "Escape special characters for HTML text.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "json.encode",
        public: "JSON.stringify",
        example: "JSON.stringify([4, 3, 2])",
        description: "Encode an integer, boolean, string, record or list as JSON.",
        inputs: &[None],
        result: Str,
    },
    Builtin {
        name: "text.bytes",
        public: "string.bytes",
        example: r#""Café".bytes()"#,
        description: "Count UTF-8 bytes.",
        inputs: &[Some(Str)],
        result: Int,
    },
    Builtin {
        name: "text.chars",
        public: "string.chars",
        example: r#""Café".chars()"#,
        description: "Count Unicode scalar values.",
        inputs: &[Some(Str)],
        result: Int,
    },
    Builtin {
        name: "text.slice",
        public: "string.substr",
        example: r#""Café".substr(2, 2)"#,
        description:
            "Read up to count characters from a zero-based start. Both numbers must be nonnegative.",
        inputs: &[Some(Str), Some(Int), Some(Int)],
        result: Str,
    },
    Builtin {
        name: "text_range",
        public: "string.slice",
        example: r#""Café".slice(2, 4)"#,
        description:
            "Read from start up to, but excluding, end. Negative offsets count from the end.",
        inputs: &[Some(Str), Some(Int), Some(Int)],
        result: Str,
    },
    Builtin {
        name: "text.replace",
        public: "string.replaceAll",
        example: r#""Tea".replaceAll("Tea", "Coffee")"#,
        description:
            "Replace each non-overlapping match. An empty search leaves the text unchanged.",
        inputs: &[Some(Str), Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.repeat",
        public: "string.repeat",
        example: r#""Hi".repeat(2)"#,
        description: "Repeat text a nonnegative number of times.",
        inputs: &[Some(Str), Some(Int)],
        result: Str,
    },
    Builtin {
        name: "text.lower",
        public: "string.toLowerCase",
        example: r#""TEA".toLowerCase()"#,
        description: "Change ASCII letters to lowercase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.upper",
        public: "string.toUpperCase",
        example: r#""tea".toUpperCase()"#,
        description: "Change ASCII letters to uppercase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.trim",
        public: "string.trim",
        example: r#""  Tea  ".trim()"#,
        description: "Remove spaces, tabs, line breaks, vertical tabs and NUL from both ends.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.trim_start",
        public: "string.trimStart",
        example: r#""  Tea".trimStart()"#,
        description: "Remove the same characters as trim, only from the start.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.trim_end",
        public: "string.trimEnd",
        example: r#""Tea  ".trimEnd()"#,
        description: "Remove the same characters as trim, only from the end.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.replace_first",
        public: "string.replace",
        example: r#""Tea, Tea".replace("Tea", "Milk")"#,
        description:
            "Replace only the first match. An empty search leaves the text unchanged.",
        inputs: &[Some(Str), Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.lower",
        public: "string.toLower",
        example: r#""TEA".toLower()"#,
        description: "Short for toLowerCase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.upper",
        public: "string.toUpper",
        example: r#""tea".toUpper()"#,
        description: "Short for toUpperCase.",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.pad_start",
        public: "string.padStart",
        example: r#""7".padStart(3, "0")"#,
        description: "Add text before the start until the result has this many characters. Omit the text for spaces.",
        inputs: &[Some(Str), Some(Int), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.pad_end",
        public: "string.padEnd",
        example: r#""Tea".padEnd(6, ".")"#,
        description: "Add text after the end until the result has this many characters. Omit the text for spaces.",
        inputs: &[Some(Str), Some(Int), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.contains",
        public: "string.contains",
        example: r#""Iced tea".contains("tea")"#,
        description: "The same check as includes.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.contains",
        public: "string.includes",
        example: r#""Iced tea".includes("tea")"#,
        description: "Check for an exact match anywhere in the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.starts_with",
        public: "string.startsWith",
        example: r#""Iced tea".startsWith("Iced")"#,
        description: "Check the beginning of the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.ends_with",
        public: "string.endsWith",
        example: r#""Iced tea".endsWith("tea")"#,
        description: "Check the end of the text.",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.strip_prefix",
        public: "string.stripPrefix",
        example: r#""Iced tea".stripPrefix("Iced ")"#,
        description: "Remove one exact match from the start. Otherwise return the original text.",
        inputs: &[Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.strip_suffix",
        public: "string.stripSuffix",
        example: r#""Iced tea".stripSuffix(" tea")"#,
        description: "Remove one exact match from the end. Otherwise return the original text.",
        inputs: &[Some(Str), Some(Str)],
        result: Str,
    },
    Builtin {
        name: "math.abs",
        public: "Math.abs",
        example: "Math.abs(-3)",
        description: "Return the absolute value. The smallest i64 causes overflow.",
        inputs: &[Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.min",
        public: "Math.min",
        example: "Math.min(4, 7)",
        description: "Return the smaller number.",
        inputs: &[Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.max",
        public: "Math.max",
        example: "Math.max(4, 7)",
        description: "Return the larger number.",
        inputs: &[Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.clamp",
        public: "Math.clamp",
        example: "Math.clamp(12, 0, 10)",
        description: "Keep a number between two limits. The lower limit must come first.",
        inputs: &[Some(Int), Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.floor",
        public: "Math.floor",
        example: "Math.floor(2.75)",
        description: "Round a float down to a whole number.",
        inputs: &[Some(Float)],
        result: Float,
    },
    Builtin {
        name: "math.ceil",
        public: "Math.ceil",
        example: "Math.ceil(2.25)",
        description: "Round a float up to a whole number.",
        inputs: &[Some(Float)],
        result: Float,
    },
    Builtin {
        name: "math.round",
        public: "Math.round",
        example: "Math.round(2.5)",
        description: "Round a float to the nearest whole number. Halves move away from zero.",
        inputs: &[Some(Float)],
        result: Float,
    },
    Builtin {
        name: "math.trunc",
        public: "Math.trunc",
        example: "Math.trunc(-2.75)",
        description: "Drop the fraction of a float.",
        inputs: &[Some(Float)],
        result: Float,
    },
    Builtin {
        name: "math.sqrt",
        public: "Math.sqrt",
        example: "Math.sqrt(6.25)",
        description: "Return the square root of a float. A negative number stops the program.",
        inputs: &[Some(Float)],
        result: Float,
    },
    Builtin {
        name: "bytes.from",
        public: "Bytes.from",
        example: "Bytes.from([72, 105]).length",
        description: "Make bytes from a list of u8 numbers.",
        inputs: &[None],
        result: Bytes,
    },
    Builtin {
        name: "bytes.from_string",
        public: "Bytes.fromString",
        example: r#"Bytes.fromString("Café").length"#,
        description: "Get the UTF-8 bytes of text.",
        inputs: &[Some(Str)],
        result: Bytes,
    },
    Builtin {
        name: "bytes.to_string",
        public: "Bytes.toString",
        example: r#"Bytes.toString(Bytes.fromString("Tea")) ?? "Not text""#,
        description:
            "Read bytes as UTF-8 text. Handle bytes that are not text with ?? or an if binding.",
        inputs: &[Some(Bytes)],
        result: Str,
    },
    Builtin {
        name: "bytes.to_hex",
        public: "Bytes.toHex",
        example: r#"Bytes.toHex(Bytes.fromString("Hi"))"#,
        description: "Write bytes as lowercase hex.",
        inputs: &[Some(Bytes)],
        result: Str,
    },
    Builtin {
        name: "bytes.from_hex",
        public: "Bytes.fromHex",
        example: r#"Bytes.fromHex("4869").length"#,
        description: "Read hex text. Handle invalid text with ?? or an if binding.",
        inputs: &[Some(Str)],
        result: Bytes,
    },
    Builtin {
        name: "bytes.to_base64",
        public: "Bytes.toBase64",
        example: r#"Bytes.toBase64(Bytes.fromString("Hi"))"#,
        description: "Write bytes as standard base64 with padding.",
        inputs: &[Some(Bytes)],
        result: Str,
    },
    Builtin {
        name: "bytes.from_base64",
        public: "Bytes.fromBase64",
        example: r#"Bytes.fromBase64("SGk=").length"#,
        description: "Read standard base64. Handle invalid text with ?? or an if binding.",
        inputs: &[Some(Str)],
        result: Bytes,
    },
    Builtin {
        name: "bytes.to_base64_url",
        public: "Bytes.toBase64Url",
        example: r#"Bytes.toBase64Url(Bytes.fromString("Hi"))"#,
        description: "Write bytes as base64url without padding, safe in links.",
        inputs: &[Some(Bytes)],
        result: Str,
    },
    Builtin {
        name: "bytes.from_base64_url",
        public: "Bytes.fromBase64Url",
        example: r#"Bytes.fromBase64Url("SGk").length"#,
        description:
            "Read base64url without padding. Handle invalid text with ?? or an if binding.",
        inputs: &[Some(Str)],
        result: Bytes,
    },
];

pub(crate) fn find(name: &str) -> Option<&'static Builtin> {
    TABLE.iter().find(|entry| entry.name == name)
}

impl Builtin {
    pub(crate) fn public_name(&self) -> &'static str {
        self.public
    }

    // The importer supplies expressions it already parsed and type checked.
    pub(crate) fn call(&self, values: &[String]) -> String {
        if let Some(method) = self.public.strip_prefix("string.") {
            format!("{}.{method}({})", values[0], values[1..].join(", "))
        } else {
            format!("{}({})", self.public, values.join(", "))
        }
    }
}

pub(crate) fn is_namespace(name: &str) -> bool {
    matches!(name, "Bytes" | "JSON" | "Math" | "html")
}

pub(crate) fn static_function(name: &str) -> Option<&'static Builtin> {
    TABLE.iter().find(|entry| entry.public == name)
}

pub(crate) fn method(name: &str) -> Option<&'static Builtin> {
    TABLE
        .iter()
        .find(|entry| entry.public.strip_prefix("string.") == Some(name))
}

pub(crate) fn is_array_callback(name: &str) -> bool {
    matches!(
        name,
        "map"
            | "parallelMap"
            | "filter"
            | "reduce"
            | "some"
            | "every"
            | "find"
            | "findLast"
            | "any"
            | "all"
            | "flatMap"
            | "sortBy"
    )
}

/// Array methods that take values instead of a callback first.
pub(crate) fn is_array_copy(name: &str) -> bool {
    matches!(name, "sort" | "reverse" | "unique" | "chunk" | "zip")
}

/// Methods added after 0.6.0. A program may already have a helper such as
/// `menu.sort`, so a declared helper comes before any of these.
pub(crate) fn is_recent(name: &str) -> bool {
    is_array_copy(name)
        || matches!(
            name,
            "any"
                | "all"
                | "flatMap"
                | "sortBy"
                | "indexOf"
                | "contains"
                | "replace"
                | "trimStart"
                | "trimEnd"
                | "toLower"
                | "toUpper"
                | "padStart"
                | "padEnd"
        )
}

pub(crate) fn is_method(name: &str) -> bool {
    is_array_callback(name)
        || is_array_copy(name)
        || matches!(
            name,
            "at" | "indexOf" | "length" | "join" | "split" | "charAt" | "toString"
        )
        || method(name).is_some()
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
            name: f.public,
            inputs: f
                .inputs
                .iter()
                .map(|ty| match ty {
                    Some(t) => t.to_string(),
                    None if f.name == "text.join" => "string[]".into(),
                    None if f.name == "bytes.from" => "u8[]".into(),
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
            name: "array.length",
            inputs: vec!["T[]".into()],
            result: "u32".into(),
            example: "[4, 3, 2].length",
            description: "Count the items in an array.",
        },
        Entry {
            name: "scalar.toString",
            inputs: vec!["integer | boolean | string".into()],
            result: "string".into(),
            example: "(42).toString()",
            description: "Write an integer in decimal, a boolean as true or false, or keep a string unchanged.",
        },
        Entry {
            name: "string.charAt",
            inputs: vec!["string".into(), "u32".into()],
            result: "string".into(),
            example: r#""Café".charAt(3) ?? "?""#,
            description: "Read one Unicode scalar at a zero-based index. Choose a fallback with ?? or stop on a missing position.",
        },
        Entry {
            name: "string.length",
            inputs: vec!["string".into()],
            result: "u32".into(),
            example: r#""Café".length"#,
            description: "Count Unicode scalar values, including each emoji once per scalar.",
        },
        Entry {
            name: "array.includes",
            inputs: vec!["T[]".into(), "T".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].includes(2)",
            description: "Check for an item of the same type in an array.",
        },
        Entry {
            name: "array.at",
            inputs: vec!["T[]".into(), "i64".into()],
            result: "T".into(),
            example: r#"["Milk", "Tea"].at(-1) ?? "Empty""#,
            description: "Read one item. Count from zero or use -1 for the last item. Handle a missing position with ?? or an if binding with else.",
        },
        Entry {
            name: "array.slice",
            inputs: vec!["T[]".into(), "u32".into(), "u32".into()],
            result: "T[]".into(),
            example: r#"["Milk", "Bread", "Tea"].slice(0, 2).join(", ")"#,
            description: "Copy items from start up to, but excluding, end. Positions past the list stop at its length.",
        },
        Entry {
            name: "array.map",
            inputs: vec!["T[]".into(), "(item: T) => U".into()],
            result: "U[]".into(),
            example: "JSON.stringify([1, 2, 3].map(n => n * 2))",
            description: "Use an arrow or a named helper taking one item. Build an array by applying the callback to each item.",
        },
        Entry {
            name: "array.parallelMap",
            inputs: vec!["T[]".into(), "(item: T) => U".into(), "2..8".into()],
            result: "U[]".into(),
            example: "JSON.stringify([1, 2, 3].parallelMap(n => n * 2, 2))",
            description: "Native host CLI only. Map independent items with 2 to 8 workers in input order. Use .map() for portable code.",
        },
        Entry {
            name: "array.filter",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "T[]".into(),
            example: "JSON.stringify([1, 2, 3].filter(n => n > 1))",
            description: "Use an arrow or a named helper taking one item. Keep only the items that pass the callback.",
        },
        Entry {
            name: "array.some",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].some(n => n > 1)",
            description: "Use an arrow or a named helper taking one item. Stop at the first match. An empty array gives false.",
        },
        Entry {
            name: "array.every",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].every(n => n > 1)",
            description: "Use an arrow or a named helper taking one item. Stop at the first item that fails the check. An empty array gives true.",
        },
        Entry {
            name: "array.find",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "T".into(),
            example: "[1, 2, 3].find(n => n > 1) ?? 0",
            description: "Use an arrow or a named helper taking one item. Get the first match. Handle a missing match with ?? or if (const item = items.find(...)).",
        },
        Entry {
            name: "array.findLast",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "T".into(),
            example: "[4, 0, 6].findLast(price => price <= 5) ?? 5",
            description: "Use an arrow or a named helper taking one item. Search from the end and stop at the first match. Handle a miss with ?? or an if binding with else.",
        },
        Entry {
            name: "array.reduce",
            inputs: vec!["T[]".into(), "(total: U, item: T) => U".into(), "U".into()],
            result: "U".into(),
            example: "[1, 2, 3].reduce((total, n) => total + n, 0)",
            description: "Use an arrow or a named helper taking the total and item. Combine items from left to right, starting with an explicit initial value.",
        },
        Entry {
            name: "JSON.parse",
            inputs: vec!["string".into()],
            result: "interface | T[]".into(),
            example: r#"const prices: u32[] = JSON.parse("[4,3,2]");"#,
            description: "Read one object with a declared interface or a typed array of up to 1,024 items. In a guarded read, else (const tooBig) gives true for a size limit and false for invalid data.",
        },
        Entry {
            name: "string.indexOf",
            inputs: vec!["string".into(), "string".into()],
            result: "u32".into(),
            example: r#""Café tea".indexOf("tea") ?? 0"#,
            description: "Find the position of the first match, counting characters from zero. Handle a missing match with ?? or an if binding with else.",
        },
        Entry {
            name: "array.all",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].all(n => n > 0)",
            description: "The same check as every.",
        },
        Entry {
            name: "array.any",
            inputs: vec!["T[]".into(), "(item: T) => boolean".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].any(n => n > 2)",
            description: "The same check as some.",
        },
        Entry {
            name: "array.chunk",
            inputs: vec!["T[]".into(), "u32".into()],
            result: "T[][]".into(),
            example: "JSON.stringify([1, 2, 3].chunk(2))",
            description: "Split a list into lists of this many items. The last one can be shorter.",
        },
        Entry {
            name: "array.contains",
            inputs: vec!["T[]".into(), "T".into()],
            result: "boolean".into(),
            example: "[1, 2, 3].contains(2)",
            description: "The same check as includes.",
        },
        Entry {
            name: "array.flatMap",
            inputs: vec!["T[]".into(), "(item: T) => U[]".into()],
            result: "U[]".into(),
            example: r#"["a b", "c"].flatMap(line => line.split(" ")).join(",")"#,
            description: "Use an arrow that gives an array for each item. Join the results into one array.",
        },
        Entry {
            name: "array.indexOf",
            inputs: vec!["T[]".into(), "T".into()],
            result: "u32".into(),
            example: r#"["Milk", "Tea"].indexOf("Tea") ?? 0"#,
            description: "Find the position of the first equal item. Handle a missing item with ?? or an if binding with else.",
        },
        Entry {
            name: "array.reverse",
            inputs: vec!["T[]".into()],
            result: "T[]".into(),
            example: "JSON.stringify([1, 2, 3].reverse())",
            description: "Copy the items in the opposite order. The original list stays the same.",
        },
        Entry {
            name: "array.sort",
            inputs: vec!["T[]".into()],
            result: "T[]".into(),
            example: "JSON.stringify([10, 9, 1].sort())",
            description: "Copy numbers, strings or booleans from smallest to largest. The original list stays the same.",
        },
        Entry {
            name: "array.sortBy",
            inputs: vec!["T[]".into(), "(item: T) => number | string | boolean".into()],
            result: "T[]".into(),
            example: "JSON.stringify([1, 2, 3].sortBy(n => 3 - n))",
            description: "Copy the items in the order of the value the callback gives. Equal ones keep their order.",
        },
        Entry {
            name: "array.unique",
            inputs: vec!["T[]".into()],
            result: "T[]".into(),
            example: "JSON.stringify([1, 2, 1].unique())",
            description: "Copy each different item once, in the order it first appears.",
        },
        Entry {
            name: "array.zip",
            inputs: vec!["T[]".into(), "U[]".into(), "(first: T, second: U) => V".into()],
            result: "V[]".into(),
            example: r#"["Tea", "Milk"].zip([4, 3], (name, price) => `${name} $${price}`).join(", ")"#,
            description: "Combine items at the same position. Without the callback, two arrays of one type give pairs as T[][]. Stop at the end of the shorter array.",
        },
        Entry {
            name: "string.split",
            inputs: vec!["string".into(), "string".into()],
            result: "string[]".into(),
            example: r#"const items: string[] = "Tea,Milk".split(",");"#,
            description: "Split on a nonempty separator into up to 1,024 strings, including empty parts.",
        },
        Entry {
            name: "float",
            inputs: vec!["number | boolean | string".into()],
            result: "float".into(),
            example: r#"float("2.5") ?? 0.0"#,
            description: "Convert to a float without rounding. Text needs a plain decimal number. Handle a failure with ?? or an if binding.",
        },
        Entry {
            name: "Map.delete",
            inputs: vec!["Map<K, V>".into(), "K".into()],
            result: "boolean".into(),
            example: r#"const counts = new Map<string, u32>(); counts.delete("Tea");"#,
            description: "Remove one entry. The result says whether it was there.",
        },
        Entry {
            name: "Map.get",
            inputs: vec!["Map<K, V>".into(), "K".into()],
            result: "V".into(),
            example: r#"new Map<string, u32>().get("Tea") ?? 0"#,
            description: "Read the value for a key. Handle a missing key with ?? or an if binding with else.",
        },
        Entry {
            name: "Map.has",
            inputs: vec!["Map<K, V>".into(), "K".into()],
            result: "boolean".into(),
            example: r#"new Map<string, u32>().has("Tea")"#,
            description: "Check for a key.",
        },
        Entry {
            name: "Map.keys",
            inputs: vec!["Map<K, V>".into()],
            result: "K[]".into(),
            example: r#"new Map<string, u32>().keys().join(", ")"#,
            description: "Copy the keys into an array in sorted order.",
        },
        Entry {
            name: "Map.set",
            inputs: vec!["Map<K, V>".into(), "K".into(), "V".into()],
            result: "void".into(),
            example: r#"const counts = new Map<string, u32>(); counts.set("Tea", 2);"#,
            description: "Add an entry or replace the value of a key.",
        },
        Entry {
            name: "Map.size",
            inputs: vec!["Map<K, V>".into()],
            result: "u32".into(),
            example: "new Map<string, u32>().size",
            description: "Count the entries. `.length` gives the same number.",
        },
        Entry {
            name: "Map.values",
            inputs: vec!["Map<K, V>".into()],
            result: "V[]".into(),
            example: "JSON.stringify(new Map<string, u32>().values())",
            description: "Copy the values into an array, sorted by key.",
        },
        Entry {
            name: "Set.add",
            inputs: vec!["Set<T>".into(), "T".into()],
            result: "void".into(),
            example: r#"const seen = new Set<string>(); seen.add("Tea");"#,
            description: "Add a value. A value already there changes nothing.",
        },
        Entry {
            name: "Set.delete",
            inputs: vec!["Set<T>".into(), "T".into()],
            result: "boolean".into(),
            example: r#"const seen = new Set(["Tea", "Milk"]); seen.delete("Tea");"#,
            description: "Remove a value. The result says whether it was there.",
        },
        Entry {
            name: "Set.has",
            inputs: vec!["Set<T>".into(), "T".into()],
            result: "boolean".into(),
            example: r#"new Set(["Tea", "Milk"]).has("Tea")"#,
            description: "Check for a value.",
        },
        Entry {
            name: "Set.size",
            inputs: vec!["Set<T>".into()],
            result: "u32".into(),
            example: r#"new Set(["Tea", "Milk"]).size"#,
            description: "Count the values. `.length` gives the same number.",
        },
        Entry {
            name: "Set.values",
            inputs: vec!["Set<T>".into()],
            result: "T[]".into(),
            example: r#"new Set(["Tea", "Milk"]).values().join(", ")"#,
            description: "Copy the values into an array in sorted order.",
        },
        Entry {
            name: "bytes.length",
            inputs: vec!["bytes".into()],
            result: "u32".into(),
            example: r#"Bytes.fromString("Tea").length"#,
            description: "Count the bytes.",
        },
        Entry {
            name: "bytes.slice",
            inputs: vec!["bytes".into(), "u32".into(), "u32".into()],
            result: "bytes".into(),
            example: r#"Bytes.toHex(Bytes.fromString("Tea").slice(0, 2))"#,
            description: "Copy bytes from start up to, but excluding, end.",
        },
    ]);
    functions.sort_by_key(|f| f.name);
    functions
}

pub(crate) fn catalog_json() -> String {
    serde_json::to_string(&catalog()).expect("static library catalog")
}

pub(crate) fn print_catalog(json: bool) {
    let functions = catalog();
    if json {
        let functions = catalog_json();
        println!(r#"{{"ok":true,"schema":"blasto.builtins.v1","functions":{functions}}}"#);
    } else {
        for f in functions {
            println!("{}({}): {}", f.name, f.inputs.join(", "), f.result);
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
        assert_eq!(entries.len(), TABLE.len() + 44);
        assert!(entries.windows(2).all(|pair| pair[0].name < pair[1].name));
        for entry in entries {
            if let Some(function) = static_function(entry.name) {
                assert_eq!(entry.inputs.len(), function.inputs.len());
                assert_eq!(entry.result, function.result.to_string());
            } else {
                assert!(
                    ["array.", "Map.", "Set.", "bytes."]
                        .iter()
                        .any(|kind| entry.name.starts_with(kind))
                        || matches!(
                            entry.name,
                            "float"
                                | "string.charAt"
                                | "string.indexOf"
                                | "string.length"
                                | "string.split"
                                | "JSON.parse"
                                | "scalar.toString"
                        )
                );
            }
            let example = entry.example;
            assert!(
                !entry.description.is_empty(),
                "missing description for {}",
                entry.name
            );
            assert!(!example.is_empty(), "missing example for {}", entry.name);
            let member = entry
                .name
                .split_once('.')
                .map_or(entry.name, |(_, name)| name);
            assert!(example.contains(member));
            let statement = if example.starts_with("const ") {
                example.to_string()
            } else {
                format!("console.log({example});")
            };
            crate::frontend::translate(&format!("function main(): void {{ {statement} }}"))
                .unwrap();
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
