//! Local recovery help. Only fixed text and documentation links reach the new fields.
use crate::json::quoted;

#[derive(Clone, Copy, Debug)]
pub enum Hint {
    None,
    Extension,
    Main,
    Semicolon,
    Assignment,
    Immutable,
    Trim,
    TextCase,
    Repeat,
    Contains,
    StartsWith,
    EndsWith,
    Replace,
    LoopIn,
    LoopControl,
    Field,
    TestEquality,
    Body,
    Name,
    Type,
}

impl Hint {
    pub fn compiler(message: &str, restored: &str) -> Self {
        // Only offer library help for unknown qualified calls. A program
        // can define its own menu.lower() helper after the call.
        if message.starts_with("error[E0425]: cannot find function `ns_") {
            match restored
                .split('`')
                .nth(1)
                .and_then(|name| name.split_once('.'))
            {
                Some((_, "trim" | "strip")) => Self::Trim,
                Some((_, "lower" | "upper" | "to_ascii_lowercase" | "to_ascii_uppercase")) => {
                    Self::TextCase
                }
                Some((_, "repeat")) => Self::Repeat,
                Some((_, "contains" | "includes")) => Self::Contains,
                Some((_, "starts_with" | "startswith" | "startsWith")) => Self::StartsWith,
                Some((_, "ends_with" | "endswith" | "endsWith")) => Self::EndsWith,
                Some((_, "replace")) => Self::Replace,
                _ => Self::Name,
            }
        } else if message.starts_with("error[E0425]: cannot find value `v_")
            || message.starts_with("error[E0425]: cannot find function `f_")
        {
            Self::Name
        } else if message.starts_with("error[E0384]: cannot assign twice to immutable variable `v_")
            || message.starts_with("error[E0384]: cannot assign to immutable argument `v_")
        {
            Self::Immutable
        } else if message.starts_with("error[E0609]: no field `field_") {
            Self::Field
        } else if message.starts_with("error[E0308]: mismatched types:") {
            Self::Type
        } else {
            Self::None
        }
    }

    pub fn suffix(self, json: bool) -> String {
        let (section, hint) = match self {
            Self::None => return String::new(),
            Self::Extension => ("file-extension", "Use a lowercase .blasto extension, as in `blasto check main.blasto`."),
            Self::Main => ("missing-main", "Add one `fn main` to start the program. Call your helper there and print the result. Tests do not start the program."),
            Self::Semicolon => ("missing-semicolon", "Add `;` at the end of the preceding statement."),
            Self::Assignment => ("changing-a-value", "Declare a counter with `let mut n = 0;`. Write `n = n + 1;` or `n = n - 1;` to change it."),
            Self::Immutable => ("changing-a-value", "Use `let mut n = 0;` for a value you plan to change. For a parameter or loop item, make a local copy with `let mut n = value;`."),
            Self::Trim => ("text-functions", "To remove spaces from both ends, pass the text to `text.trim(name)`."),
            Self::TextCase => ("text-functions", "Use `text.lower(name)` or `text.upper(name)` to change ASCII letters."),
            Self::Repeat => ("text-functions", "To repeat text, use `text.repeat(word, count)` with a nonnegative `i64` count."),
            Self::Contains => ("text-functions", "To find a word anywhere in text, use `text.contains(line, word)`."),
            Self::StartsWith => ("text-functions", "To check the beginning of text, use `text.starts_with(line, prefix)`."),
            Self::EndsWith => ("text-functions", "To check the end of text, use `text.ends_with(line, suffix)`."),
            Self::Replace => ("text-functions", "To replace every match in text, use `text.replace(line, old, new)`. An empty search leaves the text unchanged."),
            Self::LoopIn => ("missing-in", "Put `in` between the item name and the list or range, as in `for price in prices`."),
            Self::LoopControl => ("loop-control", "Use `break;` or `continue;` inside a `for` or `while` loop. Check where the loop closes."),
            Self::Field => ("unknown-field", "Check the spelling against the field names in the record declaration in this file."),
            Self::TestEquality => ("test-equality", "Use `==` between the two sides of a test, as in `test 2 + 2 == 4`."),
            Self::Body => ("missing-expression", "Replace `?body` with the expression that computes the result."),
            Self::Name => ("unknown-name", "Check the spelling. Define values before use and declare functions in this file."),
            Self::Type => ("type-mismatch", "Match the expected type. For integers, consider a checked conversion such as `u32(value)`."),
        };
        let docs =
            format!("https://github.com/blasto333/blasto/blob/main/docs/ERROR_HELP.md#{section}");
        if json {
            format!(r#","hint":{},"docs":{}"#, quoted(hint), quoted(&docs))
        } else {
            format!("\nHint: {hint}\nDocs: {docs}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Hint;
    use crate::frontend::translate;

    #[test]
    fn loop_hints_distinguish_placement_from_missing_punctuation() {
        for word in ["break", "continue"] {
            let outside = format!("fn main() {{ for i in 0..2 {{}} if true {{ {word}; }} }}");
            let inside = format!("fn main() {{ while true {{ if true {{ {word} }} }} }}");
            assert!(matches!(
                translate(&outside).unwrap_err().hint,
                Hint::LoopControl
            ));
            assert!(matches!(
                translate(&inside).unwrap_err().hint,
                Hint::Semicolon
            ));
        }
        let missing = translate("fn main() { for price [4, 5] {} }").unwrap_err();
        assert!(matches!(missing.hint, Hint::LoopIn));
    }
}
