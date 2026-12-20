//! Collect possible edits from actual parser tokens in function bodies only.
//! Never compile this recovery pass. Reparse its proposed text as a normal program.
use super::{ident_char, ident_start, program, reserved, safe_line, Mode, Parser};
use serde::Serialize;

const LIMIT: usize = 8;

#[derive(Debug, Serialize)]
pub(crate) struct Edit {
    start: usize,
    end: usize,
    replace: String,
}

pub(crate) fn suggest_edits(source: &str, check: impl FnOnce(&str) -> bool) -> Option<Vec<Edit>> {
    let recovery = program(source, Mode::Edits).ok()?;
    if recovery.edits.len() > LIMIT {
        return None;
    }
    let mut edits = recovery.edits;
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|edit| edit.start);
    let mut copy = String::with_capacity(source.len());
    let mut offset = 0;
    for edit in &edits {
        copy.push_str(source.get(offset..edit.start)?);
        copy.push_str(&edit.replace);
        offset = edit.end;
    }
    copy.push_str(source.get(offset..)?);
    check(&copy).then_some(edits)
}

impl Parser<'_> {
    // Called immediately after parsing a complete console.log call. Keep comments and
    // indentation intact by replacing only its outer closing parenthesis.
    pub(super) fn suggest_print_separator(&mut self) -> bool {
        if self.edits.len() >= LIMIT
            || !self.at_word("console.log")
            || !self.source[self.token_end..self.offset()].contains('\n')
        {
            return false;
        }
        self.edits.push(Edit {
            start: self.token_end - 1,
            end: self.token_end,
            replace: ");".to_owned(),
        });
        true
    }

    // A completed let can end in a method edit. Replace the first character
    // of the gap so the two nonempty byte ranges stay disjoint. Preserve the
    // exact original gap, even if it starts with a comment, CRLF or Unicode.
    pub(super) fn suggest_binding_separator(&mut self, main: bool) -> bool {
        if self.edits.len() >= LIMIT
            || !(self.at_word("let")
                || self.at_word("const")
                || main && self.at_word("console.log"))
        {
            return false;
        }
        let gap = &self.source[self.token_end..self.offset()];
        if !gap.contains('\n') {
            return false;
        }
        let first = gap.chars().next().unwrap();
        self.edits.push(Edit {
            start: self.token_end,
            end: self.token_end + first.len_utf8(),
            replace: format!(";{first}"),
        });
        true
    }

    // Only a bare identifier with a semicolon, in the final result position.
    // Never turn an arbitrary statement or call into a return.
    pub(super) fn suggest_final_result(&mut self, function_start: usize) -> bool {
        let Some((name, tail)) = self.rest.split_once(';') else {
            return false;
        };
        let start = self.offset();
        if self.edits.len() >= LIMIT
            || !name.starts_with(ident_start)
            || !name.chars().all(ident_char)
            || reserved(name)
            || !tail.trim_start().starts_with('}')
            || self.source[function_start..start]
                .split(|c| !ident_char(c))
                .any(|word| word == "return")
        {
            return false;
        }
        self.rest = tail;
        self.skip();
        self.edits.push(Edit {
            start,
            end: self.token_end,
            replace: format!("return {name};"),
        });
        true
    }

    pub(super) fn suggest_call(&mut self, name: &str, start: usize) {
        // One extra candidate marks an over-budget file. The whole
        // proposal still has to pass type checking after filtering.
        if self.edits.len() > LIMIT {
            return;
        }
        let Some((receiver, method)) = name.split_once('.') else {
            return;
        };
        // Check only the actual call, excluding trailing whitespace and comments.
        let Some(arg) = self.source[start..self.token_end]
            .strip_prefix(name)
            .and_then(|s| s.strip_prefix('('))
            .and_then(|s| s.strip_suffix(')'))
        else {
            return;
        };
        // Use the declaration pass so a helper defined later in the file
        // does not consume the bounded edit budget.
        let Some(helpers) = self.record_inputs else {
            self.needs_text = true;
            return;
        };
        if helpers.contains_key(name) {
            return;
        }
        let replace = match method {
            "len" | "length" if arg.is_empty() => format!("{receiver}.length"),
            "strip" if arg.is_empty() => format!("{receiver}.trim()"),
            "lower" | "to_ascii_lowercase" if arg.is_empty() => format!("{receiver}.toLowerCase()"),
            "upper" | "to_ascii_uppercase" if arg.is_empty() => format!("{receiver}.toUpperCase()"),
            "endswith" | "ends_with" | "startswith" | "starts_with" | "contains" => {
                if !safe_line(arg) || !simple_arg(arg) {
                    return;
                }
                let target = match method {
                    "endswith" | "ends_with" => "endsWith",
                    "startswith" | "starts_with" => "startsWith",
                    _ => "includes",
                };
                format!("{receiver}.{target}({arg})")
            }
            _ => return,
        };
        // A proposed method must still refer to the library after the
        // rewrite. Never redirect a helper typo to unrelated user code.
        let target = replace.split('(').next().expect("nonempty method");
        if helpers.contains_key(target) {
            return;
        }
        self.edits.push(Edit {
            start,
            end: self.token_end,
            replace,
        });
    }
}

// Reuse the parser's string and identifier rules. Do not strip comments
// or interpolate an argument in a new syntactic context.
fn simple_arg(text: &str) -> bool {
    let mut parser = Parser::new(text, Mode::Replacement);
    let parsed = if parser.rest.starts_with(['"', '\'']) {
        parser.string_value().is_ok()
    } else {
        parser.name().is_ok()
    };
    parsed && parser.rest.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replacement_cannot_call_a_shadowing_namespace() {
        for (bad, correct) in [
            ("strip()", "trim()"),
            ("upper()", "toUpperCase()"),
            ("contains('x')", "includes(s: string)"),
        ] {
            let program = format!(
                "function main(city: string): void {{ console.log(city.{bad}); }}\nfunction city.{correct}: string {{ return 'unrelated'; }}"
            );
            assert!(suggest_edits(&program, |_| panic!("must not offer an edit")).is_none());
        }
    }

    #[test]
    fn offer_only_a_verified_edit_to_the_body_and_preserve_utf8_spans() {
        let prefix = "function main(city: string): void { console.log('☕', ";
        let suffix = "); } // city.strip()";
        let program = format!("{prefix}city.strip(){suffix}");
        assert!(suggest_edits(&program, |_| false).is_none());
        let edits = suggest_edits(&program, |updated| {
            assert_eq!(updated, format!("{prefix}city.trim(){suffix}"));
            true
        })
        .unwrap();
        assert_eq!(
            serde_json::to_value(edits).unwrap(),
            serde_json::json!([{
                "start": prefix.len(), "end": prefix.len() + "city.strip()".len(),
                "replace": "city.trim()"
            }])
        );
    }
}
