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
    // Generic arguments (fixed lists or JSON values) are checked by the emitted Rust.
    pub inputs: &'static [Option<Ty>],
    pub result: Ty,
}

use Ty::{Bool, Int, Str};
const TABLE: &[Builtin] = &[
    Builtin {
        name: "text.join",
        inputs: &[None],
        result: Str,
    },
    // The frontend compiles this literal directly so variables are type checked.
    Builtin {
        name: "html.template",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "html.escape",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "json.encode",
        inputs: &[None],
        result: Str,
    },
    Builtin {
        name: "text.bytes",
        inputs: &[Some(Str)],
        result: Int,
    },
    Builtin {
        name: "text.lower",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.upper",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.trim",
        inputs: &[Some(Str)],
        result: Str,
    },
    Builtin {
        name: "text.contains",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.starts_with",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "text.ends_with",
        inputs: &[Some(Str), Some(Str)],
        result: Bool,
    },
    Builtin {
        name: "math.abs",
        inputs: &[Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.min",
        inputs: &[Some(Int), Some(Int)],
        result: Int,
    },
    Builtin {
        name: "math.max",
        inputs: &[Some(Int), Some(Int)],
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
