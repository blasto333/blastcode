//! Collect possible edits from actual parser tokens in function bodies only.
//! Never compile this recovery pass. Reparse its proposed text as a normal program.
use super::{ident_char, ident_start, program, reserved, safe_line, Mode, Parsed, Parser};
use serde::Serialize;
use std::collections::HashSet;

const LIMIT: usize = 8;

#[derive(Debug, Serialize)]
pub(crate) struct Edit {
    start: usize,
    end: usize,
    replace: String,
    #[serde(skip)]
    call: Option<String>,
}

pub(crate) fn suggest_edits(source: &str, check: impl FnOnce(&str) -> bool) -> Option<Vec<Edit>> {
    let recovery = program(source, Mode::Edits).ok()?;
    if recovery.edits.len() > LIMIT {
        return None;
    }
    let helpers: HashSet<_> = recovery.functions.iter().map(|f| f.name.as_str()).collect();
    let mut edits = recovery.edits;
    // A later declaration can make a method-shaped call valid. Even plain
    // len can be a local helper with completely different behavior.
    edits.retain(|edit| match edit.call.as_deref() {
        Some(name) => {
            !(helpers.contains(name) || (name.ends_with(".len") && helpers.contains("len")))
        }
        None => true,
    });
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
    // The outer expression already consumed `else`. Read one nested if at
    // depth one with the usual expression limits and a required final else.
    pub(super) fn suggest_else_if(&mut self, outer: usize) -> Parsed<String> {
        let start = self.offset();
        let value = self.atom(1)?;
        let end = self.token_end;
        let branch = &self.source[start..end];
        // Require a complete value with no index, trailing operator, inner
        // edits or intervening comments. Only add braces around the second if.
        if !branch.ends_with('}')
            || !self.rest.starts_with([')', ',', ';', '}'])
            || !safe_line(&self.source[outer..end])
            || self.edits.len() >= LIMIT
            || self.edits.last().is_some_and(|edit| edit.end > outer)
        {
            return self.error("expected `{` after `else`");
        }
        self.edits.push(Edit {
            start,
            end,
            replace: format!("{{ {branch} }}"),
            call: None,
        });
        Ok(value)
    }

    // Called immediately after parsing a complete print. Keep comments and
    // indentation intact by replacing only its outer closing parenthesis.
    pub(super) fn suggest_print_separator(&mut self) -> bool {
        if self.edits.len() >= LIMIT
            || !self.at_word("print")
            || !self.source[self.token_end..self.offset()].contains('\n')
        {
            return false;
        }
        self.edits.push(Edit {
            start: self.token_end - 1,
            end: self.token_end,
            replace: ");".to_owned(),
            call: None,
        });
        true
    }

    // A completed let can end in a method edit. Replace the first character
    // of the gap so the two nonempty byte ranges stay disjoint. Preserve the
    // exact original gap, even if it starts with a comment, CRLF or Unicode.
    pub(super) fn suggest_binding_separator(&mut self, main: bool) -> bool {
        if self.edits.len() >= LIMIT || !(self.at_word("let") || main && self.at_word("print")) {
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
            call: None,
        });
        true
    }

    // Only called at the outer result position of an ordinary helper. A
    // single space and a bare name keep comments and expressions out of the edit.
    pub(super) fn suggest_final_result(&mut self, function_start: usize) -> bool {
        let Some(rest) = self.rest.strip_prefix("return ") else {
            return false;
        };
        let Some((name, tail)) = rest.split_once(';') else {
            return false;
        };
        let start = self.offset();
        if self.edits.len() >= LIMIT
            || !name.starts_with(ident_start)
            || !name.chars().all(ident_char)
            || reserved(name)
            || name == "return"
            || !tail.trim_start().starts_with('}')
            // Blasto permits return as a name. Be conservative even if the
            // earlier occurrence was only in a comment or a string.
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
            replace: name.to_owned(),
            // The declaration filter also protects a later fn return(...).
            call: Some("return".to_owned()),
        });
        true
    }

    // Only expand a simple operand. Dropping parentheses around a more
    // complicated right hand side could change operator precedence.
    pub(super) fn suggest_assignment(&mut self, name: &str) -> bool {
        if reserved(name) || self.edits.len() >= LIMIT {
            return false;
        }
        let start = self.offset();
        let op = &self.rest[..1]; // caller matched += or -=
        self.rest = &self.rest[2..];
        self.skip();
        if self.rest.starts_with(ident_start) {
            if self.name().is_err() {
                return false;
            }
        } else if self.consume_while(|c| c.is_ascii_digit()).is_empty() {
            return false;
        }
        if !self.take(";") {
            return false;
        }
        self.edits.push(Edit {
            start,
            end: start + 2,
            replace: format!("= {name} {op}"),
            call: None,
        });
        true
    }

    // Match only two unescaped ASCII characters. Consume no comments or
    // newlines and leave the original parser's string rules unchanged.
    pub(super) fn suggest_char_replace(&mut self, name: &str, start: usize) -> bool {
        let Some(receiver) = name.strip_suffix(".replace") else {
            return false;
        };
        if self.edits.len() > LIMIT || self.offset() != start + name.len() + 1 {
            return false;
        }
        let Some((from, rest)) = quoted_char(self.rest) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix(',') else {
            return false;
        };
        let Some((to, rest)) = quoted_char(rest.trim_start_matches(' ')) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix(')') else {
            return false;
        };
        self.rest = rest;
        self.skip();
        self.edits.push(Edit {
            start,
            end: self.token_end,
            replace: format!(r#"text.replace({receiver}, "{from}", "{to}")"#),
            call: Some(name.to_owned()),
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
        // Consume an exact iterator suffix on both passes. A gap could hide
        // a comment between the calls.
        if matches!(method, "chars" | "bytes")
            && (!arg.is_empty() || self.token_end != self.offset() || !self.take(".count()"))
        {
            return;
        }
        // Reuse the forward-reference pass so calls to later declarations
        // never use up the edit budget, even in files without records.
        let Some(helpers) = self.record_inputs else {
            self.needs_text = true;
            return;
        };
        if helpers.contains_key(name) || (method == "len" && helpers.contains_key("len")) {
            return;
        }
        // Accept familiar spellings only in a suggestion. Keep the actual
        // qualified name for the later check against user-defined helpers.
        let method = match method {
            "strip" => "trim",
            "to_ascii_lowercase" => "lower",
            "to_ascii_uppercase" => "upper",
            "startswith" | "startsWith" => "starts_with",
            "endswith" | "endsWith" => "ends_with",
            "includes" => "contains",
            other => other,
        };
        let replace = match method {
            "len" if arg.is_empty() => format!("len({receiver})"),
            "chars" | "bytes" => format!("text.{method}({receiver})"),
            "repeat" if !arg.is_empty() && arg.bytes().all(|b| b.is_ascii_digit()) => {
                format!("text.repeat({receiver}, {arg})")
            }
            "trim" | "lower" | "upper" if arg.is_empty() => {
                format!("text.{method}({receiver})")
            }
            "ends_with" | "starts_with" | "contains" | "replace" => {
                if !safe_line(arg) || !simple_args(arg, if method == "replace" { 2 } else { 1 }) {
                    return;
                }
                format!("text.{method}({receiver}, {arg})")
            }
            _ => return,
        };
        self.edits.push(Edit {
            start,
            end: self.token_end,
            replace,
            call: Some(name.to_owned()),
        });
    }

    pub(super) fn suggest_join(&mut self, parts: &[std::ops::Range<usize>]) {
        let start = parts[0].start;
        let end = self.token_end;
        if self.edits.len() > LIMIT
            || self.edits.last().is_some_and(|edit| edit.end > start)
            || !safe_line(&self.source[start..end])
        {
            return;
        }
        let mut literal = false;
        let mut values = Vec::new();
        for span in parts {
            // The main parser already consumed each complete atom. Exclude
            // indexing, arbitrary calls and comparisons from this shortcut.
            let value = &self.source[span.clone()];
            if value.starts_with('"') && !value.starts_with("\"\"\"") && value.ends_with('"') {
                literal = true;
            } else if !join_operand(value) {
                return;
            }
            values.push(value);
        }
        if literal {
            self.edits.push(Edit {
                start,
                end,
                replace: format!("text.join([{}])", values.join(", ")),
                call: None,
            });
        }
    }
}

fn quoted_char(text: &str) -> Option<(char, &str)> {
    let rest = text.strip_prefix('\'')?;
    let value = rest.chars().next()?;
    if !matches!(value, ' '..='~') || matches!(value, '\'' | '"' | '\\') {
        return None;
    }
    Some((value, rest[1..].strip_prefix('\'')?))
}

fn join_operand(value: &str) -> bool {
    if let Some((name, _)) = value.split_once('(') {
        return name.starts_with("text.")
            && value.ends_with(')')
            && crate::builtins::find(name)
                .is_some_and(|entry| entry.result == crate::builtins::Ty::Str);
    }
    // A normal type check will reject non-text variables.
    value.starts_with(ident_start) && value.chars().all(ident_char) && !reserved(value)
}

// Use the parser's string and identifier rules so quoted commas, quotes
// and closing parentheses are data. Replacement mode skips no comments.
fn simple_args(text: &str, count: usize) -> bool {
    let mut parser = Parser::new(text, Mode::Replacement);
    for index in 0..count {
        if index > 0 && !parser.take(",") {
            return false;
        }
        if parser.rest.starts_with('"') {
            if parser.string_value().is_err() {
                return false;
            }
        } else if parser.name().is_err() {
            return false;
        }
    }
    parser.rest.is_empty()
}
