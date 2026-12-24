//! Request or verify one missing expression. The input file remains unchanged.
use crate::backend::{compile, quoted, Failure, Scratch};
use crate::frontend::{self, Translation};
use crate::replay::{cross_check, proposal};
use crate::Options;
use std::collections::HashSet;
use std::fs;
use std::ops::Range;
use std::process::ExitCode;

const MARKER: &str = "?body";

struct Hole {
    span: Range<usize>,
    line: usize,
    signature: String,
    original: Translation,
    placeholder: String,
    examples: Vec<String>,
}

// The frontend has checked the expression syntax. Accept only literal examples
// so the model cannot influence the expected values through another helper.
pub(crate) fn after_literal(text: &str) -> Option<&str> {
    // Template strings can contain code. Accept only plain quoted literals.
    if let Some(quote @ ('"' | '\'')) = text.chars().next() {
        let mut rest = &text[1..];
        while let Some(i) = rest.find([quote, '\\']) {
            if rest.as_bytes()[i] == quote as u8 {
                return Some(&rest[i + 1..]);
            }
            rest = rest.get(i + 2..)?;
        }
        return None;
    }
    if let Some(rest) = text
        .strip_prefix("true")
        .or_else(|| text.strip_prefix("false"))
    {
        return Some(rest);
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    let tail = digits.trim_start_matches(|c: char| c.is_ascii_digit());
    if digits.len() == tail.len() {
        return None;
    }
    // A float adds a fraction, an exponent or both. The parser checked them.
    let number =
        |text: &'_ str| text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let mut end = 0;
    if tail.starts_with('.') && number(&tail[1..]) > 0 {
        end = 1 + number(&tail[1..]);
    }
    if let Some(exponent) = tail[end..].strip_prefix(['e', 'E']) {
        let sign = usize::from(exponent.starts_with(['-', '+']));
        let count = number(&exponent[sign..]);
        if count > 0 {
            end += 1 + sign + count;
        }
    }
    Some(&tail[end..])
}

pub(crate) fn direct_call(expr: &str, name: &str) -> bool {
    let Some(mut args) = expr
        .strip_prefix(name)
        .and_then(|s| s.trim_start().strip_prefix('('))
    else {
        return false;
    };
    while args.trim_start() != ")" {
        let Some(rest) = after_literal(args.trim_start()) else {
            return false;
        };
        let Some(next) = rest.trim_start().strip_prefix(',') else {
            return rest.trim_start() == ")";
        };
        args = next;
    }
    true
}

fn inspect(source: &str, name: &str) -> Result<Hole, Failure> {
    let mut markers = source.match_indices(MARKER);
    let (Some((start, _)), None) = (markers.next(), markers.next()) else {
        return Err(Failure::new("hole", "expected exactly one ?body marker"));
    };
    let span = start..start + MARKER.len();
    // An equal-length identifier keeps byte ranges valid, even after Unicode.
    let mut masked = source.to_owned();
    masked.replace_range(span.clone(), "_hole");
    let docs = frontend::translate_docs(&masked)?;
    crate::replay::require_expression_scope(&docs)?;
    let mut names = HashSet::new();
    if docs.functions.iter().any(|f| !names.insert(&f.name)) {
        return Err(Failure::new("scope", "duplicate helper name"));
    }
    let function = docs
        .functions
        .iter()
        .find(|f| f.name == name && f.pure && !f.body.is_empty())
        .ok_or_else(|| Failure::new("scope", "select a pure helper with a final return"))?;
    if function.body != span {
        return Err(Failure::new(
            "hole",
            "?body must be the entire final expression of the selected helper",
        ));
    }

    // Documentation signatures omit inline comments and source formatting.
    let declaration = docs
        .declarations
        .iter()
        .find(|d| d.name == name)
        .expect("every helper has a declaration");
    let signature = declaration.signature.clone();
    let placeholder = match declaration.result_type.as_deref() {
        Some("string") => "\"\"",
        Some("boolean") => "false",
        _ => "0",
    };
    masked.replace_range(span.clone(), placeholder);
    let original = frontend::translate_tests(&masked)?;
    let mut examples = Vec::new();
    for test in &original.tests {
        if after_literal(&test.want) != Some("") {
            return Err(Failure::new(
                "oracle",
                format!(
                    "expected a literal on the right of test at line {}",
                    test.line
                ),
            ));
        }
        if direct_call(&test.expr, name) {
            examples.push(format!(
                r#"{{"line":{},"expr":{},"want":{}}}"#,
                test.line,
                quoted(&test.expr),
                quoted(&test.want)
            ));
        }
    }
    if examples.is_empty() {
        return Err(Failure::new(
            "no_tests",
            format!("add a direct test of {name} with literal inputs and expected result"),
        ));
    }
    Ok(Hole {
        span,
        line: function.line,
        signature,
        original,
        placeholder: masked,
        examples,
    })
}

fn verify(
    source: &str,
    hole: &Hole,
    name: &str,
    edit: &str,
    hidden: &crate::hidden::Suite<'_>,
) -> Result<(), Failure> {
    frontend::validate_replacement(edit).map_err(|e| Failure::new("expression", e.message))?;
    let mut filled = source.to_owned();
    filled.replace_range(hole.span.clone(), edit);
    let candidate = frontend::translate_candidate(&filled, name)?;
    // A multi-line replacement can move test lines. Both expressions must match.
    if candidate.tests.len() != hole.original.tests.len()
        || candidate
            .tests
            .iter()
            .zip(&hole.original.tests)
            .any(|(a, b)| a.expr != b.expr || a.want != b.want)
    {
        return Err(Failure::new("scope", "a replacement cannot change tests"));
    }
    if cross_check(&candidate)?.iter().any(|result| !result.passed) {
        return Err(Failure::new(
            "regression",
            "the proposed expression failed a test",
        ));
    }
    hidden.verify(&filled)
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let name = opt
        .function
        .as_deref()
        .ok_or_else(|| Failure::new("usage", "specify --function <name>"))?;
    let hole = inspect(&source, name)?;
    let hidden = crate::hidden::Suite::load(opt, &hole.placeholder, &hole.original)?;
    let id = format!("{name}.body");
    let (rev, edit) = proposal(&source, &id, opt.reply.as_deref())?;
    // Ask rustc for metadata only. The stand-in and main are never run.
    let scratch = Scratch::new(&std::env::temp_dir())?;
    compile(&scratch, &hole.original, &Options::default(), true)?;
    if opt.remote.is_some() {
        // Ensure both targets are installed before sending a billable request.
        let wasi = Options {
            target: Some("wasm32-wasip1".into()),
            ..Options::default()
        };
        compile(&scratch, &hole.original, &wasi, true)?;
    }
    let request = format!(
        r#"{{"schema":1,"id":{},"rev":{},"line":{},"signature":{},"expression":"?body","examples":[{}]}}"#,
        quoted(&id),
        quoted(&rev),
        hole.line,
        quoted(&hole.signature),
        hole.examples.join(",")
    );
    let proposed = opt.reply.is_some() || opt.model.is_some();
    let edit = if opt.model.is_some() {
        hidden.current()?;
        if fs::read(&opt.source)? != source.as_bytes() {
            return Err(Failure::new("stale", "source changed during generation"));
        }
        if opt.remote.is_some() && !opt.json {
            println!("Requesting one hosted suggestion. API charges may apply.");
        }
        crate::fix::ask(opt, &source, &id, &request)?
    } else {
        edit
    };
    if proposed {
        verify(&source, &hole, name, &edit, &hidden)?;
    }
    if fs::read(&opt.source)? != source.as_bytes() {
        return Err(Failure::new("stale", "source changed during generation"));
    }
    let count = hole.original.tests.len();
    if opt.json {
        if proposed {
            let extra = hidden.json();
            println!(
                r#"{},"ok":true,"replace":{},"tests":{count}{extra},"targets":["native","wasm32-wasip1"],"applied":false}}"#,
                &request[..request.len() - 1],
                quoted(&edit)
            );
        } else {
            println!("{request}");
        }
    } else if proposed {
        println!(
            "Review {id} at {}:{}\n- ?body\n+ {edit}",
            opt.source.display(),
            hole.line
        );
        hidden.report();
        println!("Verified {count}/{count} native and {count}/{count} WASI. Source unchanged.");
    } else {
        println!("Scope {id} at {}:{}\nRevision {rev}\nUse --json for the request or --reply <file.json> to verify an edit.", opt.source.display(), hole.line);
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_answers_are_literals_but_calls_are_not() {
        for text in ["1.5", "-0.25", "1e3", "2.5E-3", "7", "\"a\"", "true"] {
            assert_eq!(after_literal(text), Some(""), "{text}");
        }
        for (text, rest) in [
            ("1.", "."),
            ("1.x", ".x"),
            ("1.5e", "e"),
            ("1.5.toString()", ".toString()"),
        ] {
            assert_eq!(after_literal(text), Some(rest), "{text}");
        }
        for text in ["price()", "-x", ".5"] {
            assert_eq!(after_literal(text), None, "{text}");
        }
    }

    #[test]
    fn only_a_single_final_hole_is_editable() {
        for body in [
            "0",
            "0 // ?body\n",
            "\"?body\"",
            "(?body)",
            "?body + 1",
            "?body; return 0",
            "?body2",
            "?body // ?body\n",
        ] {
            let source = format!(
                "function f():u8 {{ return {body}; }} test(f() === 1); function main(): void {{}}"
            );
            assert!(inspect(&source, "f").is_err(), "{body}");
        }
    }

    #[test]
    fn examples_exclude_comments_and_other_functions() {
        let source = concat!(
            "// π\nfunction f(// private\ns:string):string { return ?body; }\n",
            "test(f(\"a,b\") === \"a,b\");\n",
            "test(f(// private\n\"c\") === \"c\");\n",
            "test(other() === 2); function other():u8 { return 2; } function main(): void {}",
        );
        let hole = inspect(source, "f").unwrap();
        assert_eq!(&source[hole.span], MARKER);
        assert_eq!(hole.signature, "function f(s: string): string");
        assert_eq!(hole.examples.len(), 1);
        assert!(hole.examples[0].contains("a,b"));
    }
}
