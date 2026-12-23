//! Source positions for checked list reads and slices. Only the parser knows
//! which operation a position belongs to. Both can produce the same Rust error.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Slice(usize, usize),
    Index(usize, usize),
}

impl Position {
    /// Prefix the generated index expression with the location of its first
    /// token inside any grouping parentheses. Keep the bracket's runtime
    /// bounds check at its own location.
    pub fn index_marker((line, column): (usize, usize)) -> String {
        format!("\0[{line}:{column}\0")
    }

    /// Decode a non-operator marker between NULs. Existing slice markers are
    /// unprefixed. The emitter strips both kinds before writing Rust.
    pub fn from_marker(marker: &str) -> Option<Self> {
        let index = marker.strip_prefix('[');
        let (line, column) = index.unwrap_or(marker).split_once(':')?;
        let line = line.parse().ok()?;
        let column = column.parse().ok()?;
        Some(if index.is_some() {
            Self::Index(line, column)
        } else {
            Self::Slice(line, column)
        })
    }
}

/// Only for a compiler error at the exact generated column of Position::Index.
/// Pair with Hint::ListAt (`items.at(-1) ?? fallback`). A signed variable
/// might be positive, so only diagnose negation when Rust reports it.
pub fn index_problem(message: &str) -> Option<&'static str> {
    if message.starts_with("error[E0600]: cannot apply unary operator `-` to type `u32`") {
        return Some(
            "a `u32` list index cannot be negative. Use `.at()` to count from the end",
        );
    }
    let found = message.strip_prefix("error[E0308]: mismatched types: expected `u32`, found ")?;
    match found {
        "`i8`" | "`i16`" | "`i32`" | "`i64`" => {
            Some("list indices in `[]` use `u32` positions starting at zero")
        }
        _ => None,
    }
}
