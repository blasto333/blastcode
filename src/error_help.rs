//! Local recovery help. Only fixed text and documentation links reach the new fields.
use crate::json::quoted;

#[derive(Clone, Copy, Debug)]
pub enum Hint {
    None,
    Extension,
    Main,
    Semicolon,
    Brace,
    ImportConflict,
    ResultType,
    ArgumentCount,
    TemplateTags,
    UnsupportedModule,
    Assignment,
    Immutable,
    Trim,
    TextCase,
    Length,
    Slice,
    MissingMatch,
    MissingValue,
    FloatType,
    OptionalMatch,
    OptionalIndex,
    ListAt,
    MissingImport,
    Package,
    Network,
    Database,
    Process,
    Contains,
    StartsWith,
    EndsWith,
    TextType,
    BooleanType,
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
                Some((_, "len" | "length")) => Self::Length,
                Some((_, "contains")) => Self::Contains,
                Some((_, "startswith" | "starts_with")) => Self::StartsWith,
                Some((_, "endswith" | "ends_with")) => Self::EndsWith,
                Some((_, "lower" | "upper" | "to_ascii_lowercase" | "to_ascii_uppercase")) => {
                    Self::TextCase
                }
                _ => Self::Name,
            }
        } else if message.starts_with("error[E0425]: cannot find value `v_")
            || message.starts_with("error[E0425]: cannot find function `f_")
        {
            Self::Name
        } else if message.starts_with("error[E0384]: cannot assign twice to immutable variable `v_")
            || message.starts_with("error[E0384]: cannot assign to immutable argument `v_")
            || message.starts_with("error[E0384]: cannot assign twice to immutable argument `v_")
            || message.starts_with("error[E0596]: cannot borrow `v_")
                && message.contains("as mutable")
        {
            Self::Immutable
        } else if message.starts_with("error[E0609]: no field `field_") {
            Self::Field
        } else if message.starts_with("error[E0061]:") {
            Self::ArgumentCount
        } else if message.starts_with("error[E0308]: mismatched types:") {
            if restored.contains("expected `boolean`") {
                Self::BooleanType
            } else if restored.contains("expected `float`, found integer") {
                Self::FloatType
            } else if restored.contains("expected `string`") {
                Self::TextType
            } else {
                Self::Type
            }
        } else {
            Self::None
        }
    }

    pub fn suffix(self, json: bool) -> String {
        let (section, hint) = match self {
            Self::None => return String::new(),
            Self::Extension => ("file-extension", "Use a lowercase .blasto extension, as in `blasto check main.blasto`."),
            Self::Main => ("missing-main", "Add one `function main(): void {}` to start the program. Call your helper there and print the result. Tests do not start the program."),
            Self::Brace => ("missing-brace", "Pair each opening `{` with a closing `}`. Close inner blocks first."),
            Self::ImportConflict => ("import-conflict", "Import each name only once. Rename a local helper if it uses the same name."),
            Self::ResultType => ("missing-result-type", "Write the result type after `)`, as in `function price(): u32 { return 5; }`. Use `: void` for main."),
            Self::ArgumentCount => ("argument-count", "Check the function signature. Pass one value for each required parameter, in order."),
            Self::TemplateTags => ("template-tags", "Close each HTML tag and template block in reverse order. Write values as `{{ name }}`. End conditions with `{% endif %}` and loops with `{% endfor %}`."),
            Self::UnsupportedModule => ("host-operations", "Move the module call into a native program or server and pass its result to your calculation."),
            Self::Semicolon => ("missing-semicolon", "Add `;` at the end of the preceding statement."),
            Self::Assignment => ("changing-a-value", "Declare a counter with `let n = 0;`. Update it with `n += 1;` or `n -= 1;`."),
            Self::Immutable => ("changing-a-value", "Use `let n = 0;` for a value you plan to change. For a parameter or loop item, make a local copy with `let n = value;`."),
            Self::Trim => ("text-functions", "To remove spaces from both ends, call `name.trim()`."),
            Self::Length => ("text-functions", "Use `items.length` to count array items or `name.length` to count characters."),
            Self::Slice => ("slice-positions", "For lists, use two `u32` positions starting at zero. `items.slice(0, 2)` copies up to two items. Only text slices accept negative `i64` positions."),
            Self::MissingImport => ("missing-import", "Check the public names in the other file. Add a named import for the helper or interface you need. Keep private code private."),
            Self::Package => ("package-import", "Use a path such as `pkg:acme/prices@v1`. Keep `blasto:` for compiler modules. Check the owner, repo and version."),
            Self::MissingMatch => ("missing-match", "Use an if binding with an else branch, or choose a fallback with `??` when the array has no match."),
            Self::MissingValue => ("missing-value", "Choose a fallback, as in `counts.get(name) ?? 0`, or use an if binding with an else branch."),
            Self::FloatType => ("type-mismatch", "Write a decimal point for a float, as in `2.0`. Convert an integer value with `float(count)`."),
            Self::OptionalMatch => ("missing-match", "Bind the match with `if (const item = ...)`. Use `item` inside that block and handle a missing match in `else`."),
            Self::ListAt => ("missing-item", "Give `.at()` one `i64` position. Use `items.at(-1) ?? fallback` or `if (const item = items.at(-1))` with an `else` branch."),
            Self::OptionalIndex => ("missing-item", "Check the position with `if (const item = items[i])`. Use `item` inside that block and handle a missing item in `else`."),
            Self::Contains => ("text-functions", "Use `items.includes(value)` or `name.includes('a')` to check for a match."),
            Self::StartsWith => ("text-functions", "Use `name.startsWith('A')` to check the start of a string."),
            Self::EndsWith => ("text-functions", "Use `name.endsWith('x')` to check the end of a string."),
            Self::BooleanType => ("type-mismatch", "Use true, false or a comparison such as `count > 0` where a boolean is required."),
            Self::TextType => ("type-mismatch", "Match the declared type. To mix text and numbers, use a template string such as `Total ${count}`."),
            Self::TextCase => ("text-functions", "Use `name.toLowerCase()` or `name.toUpperCase()` to change ASCII letters."),
            Self::LoopIn => ("missing-of", "Put `of` between the item name and the array, as in `for (const price of prices)`."),
            Self::LoopControl => ("loop-control", "Use `break;` or `continue;` inside a `for` or `while` loop. Check where the loop closes."),
            Self::Field => ("unknown-field", "Check the spelling against the field names in the interface declaration."),
            Self::TestEquality => ("test-equality", "Use `===` between the two sides of a test, as in `test(2 + 2 === 4);`."),
            Self::Body => ("missing-expression", "Replace `?body` with the expression that computes the result."),
            Self::Network => ("host-operations", "To ask a trusted service for text, add `import { get } from \"blasto:http\";` and call `get(url)`. Use it in native programs and Cloudflare Workers."),
            Self::Database => ("host-operations", "To use a database, add `import { query } from \"blasto:sql\";` and call `query(sql, params)`. Check who may read a record and bind values separately from the query."),
            Self::Process => ("host-operations", "Blasto cannot start other programs. Pass data to a helper instead of building a shell command."),
            Self::Name => ("unknown-name", "Check the spelling. Define values before use and check the function declaration or import."),
            Self::Type => ("type-mismatch", "Match the expected type in the declaration. For a function call, check each argument against its parameter in order."),
        };
        let docs =
            format!("https://github.com/blastoinc/blasto/blob/main/docs/ERROR_HELP.md#{section}");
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
    fn mutable_method_on_const_points_to_let() {
        let error =
            "error[E0596]: cannot borrow `v_result` as mutable, as it is not declared as mutable";
        assert!(matches!(Hint::compiler(error, error), Hint::Immutable));
        assert!(matches!(
            Hint::compiler("error[E0596]: cannot borrow `impl` as mutable", ""),
            Hint::None
        ));
    }

    #[test]
    fn loop_hints_distinguish_placement_from_missing_punctuation() {
        for word in ["break", "continue"] {
            let outside = format!(
                "function main(): void {{ for (const i of [0, 1]) {{}} if (true) {{ {word}; }} }}"
            );
            let inside =
                format!("function main(): void {{ while (true) {{ if (true) {{ {word} }} }} }}");
            assert!(matches!(
                translate(&outside).unwrap_err().hint,
                Hint::LoopControl
            ));
            assert!(matches!(
                translate(&inside).unwrap_err().hint,
                Hint::Semicolon
            ));
        }
        let missing =
            translate("function main(): void { for (const price [4, 5]) {} }").unwrap_err();
        assert!(matches!(missing.hint, Hint::LoopIn));
    }
}
