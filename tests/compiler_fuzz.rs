//! Keep each parser invocation in its own process so even a stack abort
//! reports the input. Never execute a mutated program.
#[path = "support/program.rs"]
mod program;

use program::Work;
use serde_json::Value;

fn check(source: &str) -> bool {
    let out = Work::new(source).command(&["check", "main.blasto", "--json"]);
    let result = serde_json::from_slice::<Value>(&out.stdout).unwrap_or_default();
    let ok = out.status.success();
    let diagnostic = out.status.code() == Some(1)
        && result["code"]
            .as_str()
            .is_some_and(|code| !matches!(code, "" | "toolchain" | "io" | "internal"))
        && result["message"].as_str().is_some_and(|message| {
            !message.is_empty()
                && !["internal compiler error", "panicked at", "stack overflow"]
                    .iter()
                    .any(|bad| message.contains(bad))
        });
    assert!(
        out.stderr.is_empty() && result["ok"] == ok && (ok || diagnostic),
        "{source:?}\n{out:?}"
    );
    ok
}

const BAD: &[&str] = &[
    "import { x, } from \"./",
    "import { x as } from \"blasto:redis\";",
    "@GET(\"/a\",",
    "@GET(\"/\") function page(",
    "rust { /* /* nested */ }",
    "rust { let s = r##\"🦀\"#; }",
    "test(f(1) === );",
    "test(((",
    "interface Item { name: string[ }",
    "interface Box<T { value: T; }",
    "/*",
    "\0\u{1f}é",
    "function main(): void {",
];

const EXPRESSIONS: &[&str] = &[
    "html.template(`{{ name`)",
    "html.template(`{% if ok %}{% endfor %}`)",
    "{ name: , }",
    "[1, , 3]",
    "[1,2].slice(,1)",
    "a[0:2]",
    "(1]",
    "\"unclosed",
    "\"\\🦀",
    "18446744073709551616",
    "340282366920938463463374607431768211456",
];

fn wrap(expr: &str) -> String {
    format!("function main(): void {{ const value = {expr}; }}")
}

#[test]
fn malformed_and_deep_inputs() {
    for source in BAD {
        assert!(!check(source), "{source}");
    }
    for expr in EXPRESSIONS {
        assert!(!check(&wrap(expr)), "{expr}");
    }
    for (open, close) in [
        ("(", ")"),
        ("[", "]"),
        ("!", ""),
        ("f(", ")"),
        ("{x:", "}"),
        ("true ? ", " : false"),
    ] {
        assert!(!check(&wrap(&format!(
            "{}true{}",
            open.repeat(4096),
            close.repeat(4096)
        ))));
    }
    assert!(!check(&format!(
        "function main(): void {{ {} {} }}",
        "if (true) {".repeat(4096),
        "}".repeat(4096)
    )));
}

// xorshift32. Pick character boundaries even when earlier edits inserted UTF-8.
struct Seed(u32);
impl Seed {
    fn pick(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % count
    }

    fn mutate(&mut self, source: &mut String) {
        let tokens = [
            "\0",
            "\x01",
            "\r\n",
            "é",
            "🦀",
            "界",
            "\u{202e}",
            "\"",
            "'",
            "`",
            "\\",
            "/*",
            "//",
            "*/",
            "(",
            ")",
            "[",
            "]",
            "{",
            "}",
            "<",
            ">",
            ";",
            ":",
            ",",
            "...",
            "===",
            "-1",
            "999999999999999999999999",
            "{{",
            "{%",
            "@GET",
            "rust",
            "test(",
            ".slice(",
        ];
        let mut offsets: Vec<_> = source.char_indices().map(|(i, _)| i).collect();
        offsets.push(source.len());
        let i = self.pick(offsets.len());
        let start = offsets[i];
        let end = offsets[i + self.pick((offsets.len() - i).min(12))];
        let token = tokens[self.pick(tokens.len())];
        match self.pick(5) {
            0 => source.truncate(start),
            1 => source.replace_range(start..end, ""),
            2 => source.insert_str(start, token),
            3 => {
                let chunk = source[start..end].to_owned();
                source.insert_str(start, &chunk);
            }
            _ => source.replace_range(start..end, token),
        }
    }
}

#[test]
fn integer_literal_boundaries() {
    for bits in [8, 16, 32, 64] {
        for (prefix, limit) in [('u', 1u128 << bits), ('i', 1u128 << (bits - 1))] {
            for n in [limit - 1, limit, limit + 1] {
                let source = format!(
                    "function main(): void {{ const n: {prefix}{bits} = {n}; console.log(n); }}"
                );
                assert_eq!(check(&source), n < limit, "{source}");
            }
        }
    }
}

#[test]
fn seeded_mutations() {
    let mut seed = Seed(0xb1a570);
    let mut seen = std::collections::HashSet::new();
    for original in [
        include_str!("../examples/hello.blasto"),
        include_str!("../examples/cart.blasto"),
        include_str!("../examples/first-item.blasto"),
        include_str!("../examples/expenses.blasto"),
        include_str!("../examples/shops.blasto"),
    ] {
        assert!(check(original));
        let target = seen.len() + 200;
        while seen.len() < target {
            let mut source = original.to_owned();
            for _ in 0..2 + seed.pick(5) {
                seed.mutate(&mut source);
            }
            if source != original && seen.insert(source.clone()) {
                check(&source);
            }
        }
    }
}
