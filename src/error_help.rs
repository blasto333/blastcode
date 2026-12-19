//! Local recovery help. Only fixed text and documentation links reach the new fields.
use crate::json::quoted;

#[derive(Clone, Copy, Debug)]
pub enum Hint {
    None,
    Extension,
    Semicolon,
    LoopIn,
    LoopControl,
    Field,
    TestEquality,
    Body,
    Name,
    Type,
}

impl Hint {
    pub fn compiler(message: &str) -> Self {
        if message.starts_with("error[E0425]: cannot find value `v_")
            || message.starts_with("error[E0425]: cannot find function `f_")
            || message.starts_with("error[E0425]: cannot find function `ns_")
        {
            Self::Name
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
            Self::Semicolon => ("missing-semicolon", "Add `;` at the end of the preceding statement."),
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
