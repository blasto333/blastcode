//! Parser and safe Rust emitter for the initial Blasto subset.
//! Only identifiers and unsigned decimal digits are copied from the input.
//! Helper functions cannot call main or print. Rust checks names and types.

mod edits;
pub(crate) use edits::{suggest_edits, Edit};
mod growable;
mod guards;
mod loops;
mod records;
mod test_ranges;

use crate::error_help::Hint;
use crate::web::Route;
pub use records::Record;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Diagnostic {
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub hint: Hint,
}

type Parsed<T> = Result<T, Diagnostic>;

#[derive(Debug, PartialEq, Eq)]
pub struct TestCase {
    pub line: usize,
    /// Original left-hand expression, without surrounding trivia.
    pub expr: String,
    /// Original expectation kept separate from the generated Rust expression.
    pub want: String,
    /// Helper calls on either side of this test, collected for documentation.
    pub calls: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub signature: String,
    /// Byte range of the final expression, excluding statements and surrounding comments.
    pub body: std::ops::Range<usize>,
    /// One-based generated Rust line for the final expression only.
    pub rust_line: usize,
    pub line: usize,
    pub pure: bool,
}

/// Public documentation is built from parsed names and types, never body text.
#[derive(Debug)]
pub struct Declaration {
    pub name: String,
    pub signature: String,
    pub parameter_types: Vec<String>,
    pub result_type: Option<String>,
    pub line: usize,
    /// Full source span including braces, let bindings and comments.
    pub body: std::ops::Range<usize>,
    pub description: String,
    /// Attached directives, kept as inert text until test --doc is requested.
    pub doc_examples: Vec<String>,
    pub route: Option<Route>,
    pub calls: Vec<String>,
    pub pure: bool,
}

impl Declaration {
    // External interfaces do not pass records or lists directly.
    pub fn has_scalar_signature(&self) -> bool {
        self.parameter_types
            .iter()
            .chain(&self.result_type)
            .all(|ty| scalar_type(ty))
    }
}

#[derive(Debug, Default)]
pub struct Translation {
    pub rust: String,
    /// One-based source line for each generated Rust line.
    pub lines: Vec<usize>,
    pub tests: Vec<TestCase>,
    /// Helpers only. The entry point has no result expression.
    pub functions: Vec<Function>,
    /// All functions, including main, for documentation and browser bindings.
    pub declarations: Vec<Declaration>,
    pub records: Vec<Record>,
    pub routes: Vec<Route>,
    pub has_loops: bool,
    pub has_mutation: bool,
    pub has_list_params: bool,
    pub reads_stdin: bool,
    pub main_inputs: Vec<(String, String)>,
    pub handles_failure: bool,
    pub(crate) owned_text: bool,
    edits: Vec<Edit>,
}

impl Translation {
    pub(crate) fn emit(&mut self, line: usize, text: &str) {
        debug_assert!(!text.contains('\n'));
        self.rust.push_str(text);
        self.rust.push('\n');
        self.lines.push(line);
    }
}

pub fn translate(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Program)
}

pub fn translate_tests(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Tests { coverage: false })
}

pub fn translate_coverage(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Tests { coverage: true })
}

// Only test --doc opts in. Repair, generation and ordinary tests never do.
pub fn translate_doc_tests(source: &str, coverage: bool) -> Result<Translation, Diagnostic> {
    generate(source, Mode::Tests { coverage }, None, true)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FixProbe {
    Detect,
    Skip(usize),
}

/// Only fix may probe a checked panic or skip one confirmed crashing call.
pub fn translate_fix(source: &str, probe: FixProbe) -> Result<Translation, Diagnostic> {
    generate(source, Mode::Tests { coverage: false }, Some(probe), false)
}

pub fn translate_docs(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Documentation)
}

pub fn translate_browser(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Browser)
}

pub fn translate_server(source: &str) -> Result<Translation, Diagnostic> {
    program(source, Mode::Server)
}

// Proposals appear in the terminal. Keep them on one line with no hidden
// direction changes.
fn safe_line(expr: &str) -> bool {
    !expr.chars().any(|c| {
        c.is_control()
            || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    })
}

pub fn validate_replacement(expr: &str) -> Result<(), Diagnostic> {
    let mut parser = Parser::new(expr, Mode::Replacement);
    if !safe_line(expr) {
        return parser.error("replacement must be one line without control characters");
    }
    parser.expression(0)?;
    if !parser.rest.is_empty() {
        return parser.error("expected a single replacement expression");
    }
    Ok(())
}

// Compare direct calls by their literal values. Existing tests can contain
// comments and whitespace. Suggestions must be plain, single-line data.
pub(crate) fn literal_call(call: &str, name: &str, proposed: bool) -> Option<String> {
    if proposed && !safe_line(call) {
        return None;
    }
    let mut parser = Parser::new(
        call,
        if proposed {
            Mode::Replacement
        } else {
            Mode::Program
        },
    );
    parser.expect(name).ok()?;
    parser.expect("(").ok()?;
    let mut args = Vec::new();
    loop {
        let literal = if parser.rest.starts_with('"') {
            parser.string().ok()?
        } else if parser.take("true") {
            "true".to_owned()
        } else if parser.take("false") {
            "false".to_owned()
        } else {
            let negative = parser.take("-");
            let value = parser
                .consume_while(|c| c.is_ascii_digit())
                .parse::<u64>()
                .ok()?;
            if negative && value != 0 {
                format!("-{value}")
            } else {
                value.to_string()
            }
        };
        args.push(literal);
        if parser.take(")") {
            break;
        }
        parser.expect(",").ok()?;
    }
    parser
        .rest
        .is_empty()
        .then(|| format!("{name}({})", args.join(", ")))
}

// Pass calls through the normal emitter and rustc's type checker, without
// inventing an expected answer or running a test.
pub(crate) fn check_calls(code: &mut Translation, calls: &[String]) -> Parsed<()> {
    code.emit(1, "fn blasto_check_inputs() {");
    for call in calls {
        let mut parser = Parser::new(call, Mode::Program);
        parser.owned = code.owned_text;
        let value = parser.expression(0)?;
        if !parser.rest.is_empty() {
            return parser.error("expected one call");
        }
        code.emit(1, &format!("    let _ = {value};"));
    }
    code.emit(1, "}");
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Program,
    Edits,
    Tests { coverage: bool },
    Documentation,
    Browser,
    Server,
    Replacement,
}

// Re-parsing an edit must keep the original numeric-only conversion rule
// in the edited expression. Rust still checks local and parameter types.
pub(crate) fn translate_candidate(source: &str, name: &str) -> Parsed<Translation> {
    generate_with_text(
        source,
        Mode::Tests { coverage: false },
        None,
        false,
        None,
        Some(name),
    )
}

pub(crate) fn translate_review(source: &str, name: &str) -> Parsed<Translation> {
    generate_with_text(source, Mode::Documentation, None, false, None, Some(name))
}

fn program(source: &str, mode: Mode) -> Parsed<Translation> {
    generate(source, mode, None, false)
}

fn generate(
    source: &str,
    mode: Mode,
    probe: Option<FixProbe>,
    doc_tests: bool,
) -> Parsed<Translation> {
    generate_with_text(source, mode, probe, doc_tests, None, None)
}

// On the first pass, remember which arguments take records. The second pass
// can then borrow a record even when the helper is declared after the call.
type RecordInputs = HashMap<String, Vec<bool>>;

fn generate_with_text(
    source: &str,
    mode: Mode,
    probe: Option<FixProbe>,
    doc_tests: bool,
    known: Option<(&[Record], &RecordInputs)>,
    replacement: Option<&str>,
) -> Parsed<Translation> {
    let owned = known.is_some();
    let mut parser = Parser::new(source, mode);
    parser.owned = owned;
    if let Some((records, inputs)) = known {
        parser.record_types = records;
        parser.record_inputs = Some(inputs);
    }
    let mut output = Translation {
        owned_text: owned,
        ..Translation::default()
    };
    output.emit(1, "#![forbid(unsafe_code)]");
    output.emit(
        1,
        "#![allow(dead_code, unused_variables, unused_parens, non_snake_case)]",
    );
    let mut comparisons = Vec::new();
    let mut remaining = test_ranges::CASE_BUDGET;
    while !parser.rest.is_empty() {
        let line = parser.line();
        if parser.at_word("record") {
            parser.record(&mut output, doc_tests)?;
        } else if parser.take("test") {
            if parser.starts_test_range() {
                parser.test_range(
                    line,
                    &mut remaining,
                    &mut output,
                    &mut comparisons,
                    doc_tests,
                )?;
                continue;
            }
            let start = parser.offset();
            // At test scope the only bare == separates the actual and expected
            // expressions. Inside parentheses, calls and branches it compares.
            let got = parser.logical(0, false)?;
            let expr = source[start..parser.token_end].to_owned();
            parser.expect("==")?;
            let expected_start = parser.offset();
            let want = parser.logical(0, false)?;
            let expected = source[expected_start..parser.token_end].to_owned();
            parser.take(";");
            if doc_tests {
                continue;
            }
            output.tests.push(TestCase {
                line,
                expr,
                want: expected,
                calls: std::mem::take(&mut parser.calls),
            });
            comparisons.push((got, want));
        } else {
            let start = parser.offset();
            let index = output.functions.len();
            parser.collect_edits = mode == Mode::Edits;
            parser.function(&mut output, replacement)?;
            parser.collect_edits = false;
            if doc_tests {
                let comments = parser.doc_lines(start, line);
                let first = line - comments.len();
                for (i, comment) in comments.into_iter().enumerate() {
                    let Some(example) = doc_directive(comment) else {
                        continue;
                    };
                    let line = first + i;
                    let parsed = output
                        .functions
                        .get(index)
                        .and_then(|helper| doc_example(example.trim(), &helper.name, line, owned));
                    let (case, check) = parsed.ok_or_else(|| Diagnostic {
                        line,
                        hint: Hint::None,
                        column: comment.chars().take_while(|c| c.is_whitespace()).count() + 1,
                        message: "use /// test with a direct call to the helper below and literal inputs and answer".into(),
                    })?;
                    output.tests.push(case);
                    comparisons.push(check);
                }
            }
        }
    }
    if !parser.saw_main {
        return parser.error_with_hint("missing entry point: fn main() { ... }", Hint::Main);
    }
    // Records and library calls that build text need owned strings throughout
    // the file. Reuse that second pass to check forward record references.
    if !owned && (parser.needs_text || !output.records.is_empty()) {
        return generate_with_text(
            source,
            mode,
            probe,
            doc_tests,
            Some((&output.records, &parser.discovered_inputs)),
            replacement,
        );
    }
    if parser.conversions {
        for line in include_str!("conversions.rs.template").lines() {
            output.emit(1, line);
        }
    }
    if parser.builtins {
        for line in include_str!("builtins.rs.template").lines() {
            output.emit(1, line);
        }
        if parser.encodes_json {
            for record in parser.record_types {
                record.emit_json(&mut output);
            }
        }
    }
    if output.reads_stdin && matches!(mode, Mode::Program | Mode::Documentation) {
        for line in include_str!("stdin.rs.template").lines() {
            output.emit(1, line);
        }
    }
    if parser.decodes_json {
        for line in include_str!("decode.rs.template").lines() {
            output.emit(1, line);
        }
        for record in parser.record_types {
            record.emit_decoder(&mut output);
        }
    }
    output.handles_failure = parser.handles_failure;
    output.has_loops |= parser.template_loops;
    if owned
        || parser.list_items > 0
        || parser.list_ops
        || output.has_mutation
        || output.has_list_params
    {
        for line in include_str!("lists.rs.template").lines() {
            output.emit(1, line);
        }
        // Keep a user-defined len (including forward calls) working as before.
        if !output.functions.iter().any(|f| f.name == "len") {
            output.emit(1, "fn f_len<T>(items: &[T]) -> u32 { items.len() as u32 }");
        }
    }
    // Keep tests in their own scope. In ordinary builds rustc checks the
    // comparisons in an uncalled function, with no reporting code.
    let run_tests = matches!(mode, Mode::Tests { .. });
    let coverage = matches!(mode, Mode::Tests { coverage: true });
    if coverage {
        let n = output.functions.len();
        output.emit(
            1,
            &format!("static BLASTO_CALLS: [std::sync::atomic::AtomicU64; {n}] = [const {{ std::sync::atomic::AtomicU64::new(0) }}; {n}];"),
        );
    }
    if run_tests || !comparisons.is_empty() {
        if run_tests {
            output.emit(
                1,
                "fn blasto_report<T: PartialEq + std::fmt::Debug>(i: usize, got: T, want: T) {",
            );
            output.emit(
                1,
                r#"    println!("{}\t{}\t{:?}\t{:?}", i, got == want, got, want);"#,
            );
            output.emit(1, "}");
            output.emit(1, "fn main() {");
            if probe == Some(FixProbe::Detect) {
                for line in include_str!("arithmetic.rs.template").lines() {
                    output.emit(1, line);
                }
            }
        } else {
            output.emit(1, "fn blasto_check_tests() {");
        }
        for (index, (got, want)) in comparisons.into_iter().enumerate() {
            let line = output.tests[index].line;
            if run_tests && output.has_loops {
                output.emit(line, "    BLASTO_REMAINING.set(BLASTO_LIMIT);");
            }
            if probe == Some(FixProbe::Detect) {
                output.emit(
                    line,
                    &format!(
                        "    BLASTO_CASE.store({index}, std::sync::atomic::Ordering::Relaxed);"
                    ),
                );
            }
            let check = if probe == Some(FixProbe::Skip(index)) {
                // Preserve inference (for instance a u64 literal outside i32).
                format!(
                    "    blasto_report({index}, if false {{ {got} }} else {{ {want} }}, {want});"
                )
            } else if run_tests {
                format!("    blasto_report({index}, {got}, {want});")
            } else {
                format!("    let _ = ({got}) == ({want});")
            };
            output.emit(line, &check);
        }
        if coverage {
            // A single final record keeps the volume independent of call count.
            output.emit(1, r#"    print!("coverage");"#);
            output.emit(1, r#"    for counter in &BLASTO_CALLS { print!("\t{}", counter.load(std::sync::atomic::Ordering::Relaxed)); }"#);
            output.emit(1, "    println!();");
        }
        output.emit(1, "}");
    }
    if output.has_loops {
        for line in include_str!("ranges.rs.template").lines() {
            output.emit(1, line);
        }
    }
    if mode == Mode::Edits {
        output.edits = parser.edits;
    }
    Ok(output)
}

fn doc_directive(comment: &str) -> Option<&str> {
    comment.trim_start().strip_prefix("/// test ")
}

// Parse each directive in isolation. Only the ordinary emitter's translation
// of a direct literal call and answer can reach the generated test harness.
fn doc_example(
    text: &str,
    name: &str,
    line: usize,
    owned: bool,
) -> Option<(TestCase, (String, String))> {
    if !safe_line(text) {
        return None;
    }
    let mut parser = Parser::new(text, Mode::Program);
    parser.owned = owned;
    let got = parser.atom(0).ok()?;
    let expr = &text[..parser.token_end];
    if !crate::generation::direct_call(expr, name) {
        return None;
    }
    parser.expect("==").ok()?;
    let expected = parser.rest;
    let want = parser.atom(0).ok()?;
    if !parser.rest.is_empty() || crate::generation::after_literal(expected) != Some("") {
        return None;
    }
    Some((
        TestCase {
            line,
            expr: expr.into(),
            want: expected.into(),
            calls: Vec::new(),
        },
        (got, want),
    ))
}

pub(crate) fn integer_fits(value: &str, ty: &str) -> bool {
    if value.starts_with('+') {
        return false;
    }
    match ty {
        "u8" => value.parse::<u8>().is_ok(),
        "u16" => value.parse::<u16>().is_ok(),
        "u32" => value.parse::<u32>().is_ok(),
        "u64" => value.parse::<u64>().is_ok(),
        "i8" => value.parse::<i8>().is_ok(),
        "i16" => value.parse::<i16>().is_ok(),
        "i32" => value.parse::<i32>().is_ok(),
        "i64" => value.parse::<i64>().is_ok(),
        _ => false,
    }
}

pub(crate) const INTEGERS: &[&str] = &["u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"];

fn scalar_type(ty: &str) -> bool {
    matches!(ty, "str" | "bool") || INTEGERS.contains(&ty)
}

fn rust_type(ty: &str, owned: bool) -> std::borrow::Cow<'_, str> {
    match ty {
        "str" if owned => "String".into(),
        "str" => "&'s str".into(),
        _ if scalar_type(ty) => ty.into(),
        _ => format!("Record_{ty}").into(),
    }
}

struct Parameter<'a> {
    name: &'a str,
    line: usize,
    // For a list, this is its item type. The parser never accepts nested lists.
    ty: &'a str,
    list: bool,
}

impl Parameter<'_> {
    fn label(&self) -> String {
        if self.list {
            format!("[{}]", self.ty)
        } else {
            self.ty.to_owned()
        }
    }

    fn record(&self) -> bool {
        !self.list && !scalar_type(self.ty)
    }

    fn rust(&self, owned: bool) -> String {
        let ty = rust_type(self.ty, owned);
        let name = self.name;
        if self.list {
            // Each list expression is already a shared view. Array references
            // coerce to slices and growable lists keep their original owner.
            format!("v_{name}: &[{ty}]")
        } else if self.record() {
            format!("v_{name}: &{ty}")
        } else {
            format!("v_{name}: {ty}")
        }
    }
}

fn conversion(name: &str) -> Option<&str> {
    let ty = name.strip_prefix("checked_").unwrap_or(name);
    INTEGERS.contains(&ty).then_some(ty)
}

fn ident_char(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

pub(crate) fn reserved(name: &str) -> bool {
    keyword(name) || conversion(name).is_some()
}

/// Use only parsed helper names here. The separate prefix and byte length
/// distinguish a_b.c from a.b_c and from every plain helper, including a_b_c.
pub(crate) fn rust_helper(name: &str) -> String {
    match name.split_once('.') {
        Some((prefix, helper)) => format!("ns_{}_{prefix}_{helper}", prefix.len()),
        None => format!("f_{name}"),
    }
}

fn ident_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}

fn keyword(name: &str) -> bool {
    matches!(
        name,
        "fn" | "let" | "print" | "main" | "str" | "bool" | "true" | "false" | "if" | "else"
    )
}

const MAX_BLOCK_DEPTH: usize = 32;

struct Parser<'a> {
    source: &'a str,
    rest: &'a str,
    mode: Mode,
    token_end: usize,
    newlines: Vec<usize>,
    terms: usize,
    list_items: usize,
    list_ops: bool,
    builtins: bool,
    conversions: bool,
    numeric_only: bool,
    encodes_json: bool,
    decodes_json: bool,
    handles_failure: bool,
    template_loops: bool,
    record_types: &'a [Record],
    discovered_inputs: RecordInputs,
    record_inputs: Option<&'a RecordInputs>,
    owned: bool,
    needs_text: bool,
    saw_main: bool,
    collect_edits: bool,
    edits: Vec<Edit>,
    calls: Vec<String>,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str, mode: Mode) -> Self {
        let newlines = source.match_indices('\n').map(|(pos, _)| pos).collect();
        Self::with_lines(source, mode, newlines)
    }

    // Only at the end of a helper can a statement and an expression start
    // alike. Probe one bounded expression without changing the call graph,
    // list limits or source positions, or indexing the rest of the file again.
    // Only the real parse knows line numbers.
    fn look_ahead(&self) -> Self {
        Self::with_lines(self.rest, self.mode, Vec::new())
    }

    fn with_lines(source: &'a str, mode: Mode, newlines: Vec<usize>) -> Self {
        let mut parser = Self {
            source,
            rest: source,
            mode,
            token_end: 0,
            newlines,
            terms: 0,
            list_items: 0,
            list_ops: false,
            builtins: false,
            conversions: false,
            numeric_only: mode == Mode::Replacement,
            encodes_json: false,
            decodes_json: false,
            handles_failure: false,
            template_loops: false,
            record_types: &[],
            discovered_inputs: HashMap::new(),
            record_inputs: None,
            owned: false,
            needs_text: false,
            saw_main: false,
            collect_edits: false,
            edits: Vec::new(),
            calls: Vec::new(),
        };
        parser.skip();
        parser
    }

    fn offset(&self) -> usize {
        self.source.len() - self.rest.len()
    }

    fn line(&self) -> usize {
        let offset = self.offset();
        self.newlines.partition_point(|&newline| newline < offset) + 1
    }

    fn error<T>(&self, message: impl Into<String>) -> Parsed<T> {
        self.error_with_hint(message, Hint::None)
    }

    fn error_with_hint<T>(&self, message: impl Into<String>, hint: Hint) -> Parsed<T> {
        let line = self.line();
        let offset = self.offset();
        let start = if line == 1 {
            0
        } else {
            self.newlines[line - 2] + 1
        };
        Err(Diagnostic {
            line,
            column: self.source[start..offset].chars().count() + 1,
            message: message.into(),
            hint,
        })
    }

    fn skip(&mut self) {
        self.token_end = self.offset();
        self.rest = self.rest.trim_start();
        while self.mode != Mode::Replacement && self.rest.starts_with("//") {
            self.rest = self.rest.trim_start_matches(|c| c != '\n').trim_start();
        }
    }

    // All keywords start with an ASCII letter. Match whole words only.
    fn take(&mut self, token: &str) -> bool {
        let Some(rest) = self.rest.strip_prefix(token) else {
            return false;
        };
        if token.starts_with(char::is_alphabetic) && rest.starts_with(ident_char) {
            return false;
        }
        self.rest = rest;
        self.skip();
        true
    }

    fn at_word(&self, word: &str) -> bool {
        self.rest
            .strip_prefix(word)
            .is_some_and(|rest| !rest.starts_with(ident_char))
    }

    fn next_statement(&self) -> bool {
        [
            "let", "print", "fail", "if", "for", "while", "break", "continue",
        ]
        .iter()
        .any(|word| self.at_word(word))
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        if self.take(token) {
            Ok(())
        } else {
            let hint = match token {
                ";" if self.rest.is_empty()
                    || self.rest.starts_with('}')
                    || self.next_statement()
                    || (self.rest.starts_with(ident_char)
                        && self.source[self.token_end..self.offset()].contains('\n')) =>
                {
                    Hint::Semicolon
                }
                "==" if self.rest.starts_with('=') && !self.rest.starts_with("=>") => {
                    Hint::TestEquality
                }
                _ => Hint::None,
            };
            self.error_with_hint(format!("expected `{token}`"), hint)
        }
    }

    fn consume_while(&mut self, predicate: impl Fn(char) -> bool) -> &'a str {
        let start = self.rest;
        self.rest = start.trim_start_matches(predicate);
        let value = &start[..start.len() - self.rest.len()];
        self.skip();
        value
    }

    fn ident(&mut self) -> Parsed<&'a str> {
        if !self.rest.starts_with(ident_start) {
            return self.error("expected an identifier");
        }
        Ok(self.consume_while(ident_char))
    }

    fn name(&mut self) -> Parsed<&'a str> {
        let start = self.rest;
        let name = self.ident()?;
        if reserved(name) {
            self.rest = start;
            return self.error(format!("reserved name `{name}`"));
        }
        Ok(name)
    }

    // Keep the original spelling for tests, docs and exact function selection.
    // The two identifiers and their dot must form a single contiguous name.
    fn qualified_helper(&mut self, prefix: &str) -> Parsed<&'a str> {
        let start = self.token_end - prefix.len();
        self.expect(".")?;
        if self.offset() != start + prefix.len() + 1 {
            return self.error("write the full name without spaces, as in `cart.total`");
        }
        self.name()?;
        if self.rest.starts_with('.') && !self.rest.starts_with("..") {
            return self.error("use just one namespace, as in `cart.total`");
        }
        Ok(&self.source[start..self.token_end])
    }

    fn ty(&mut self, allow_record: bool) -> Parsed<&'a str> {
        let start = self.rest;
        let name = self.ident()?;
        if scalar_type(name) {
            return Ok(name);
        }
        if allow_record && name.as_bytes()[0].is_ascii_uppercase() {
            // Force a second pass even if a type is mentioned but never declared.
            self.needs_text = true;
            if !self.owned || self.record_types.iter().any(|r| r.name == name) {
                return Ok(name);
            }
            self.rest = start;
            return self.error(format!("unknown record `{name}`"));
        }
        self.rest = start;
        self.error(format!("unsupported type `{name}`"))
    }

    fn doc_lines(&self, start: usize, line: usize) -> Vec<&'a str> {
        if line == 1 {
            return Vec::new();
        }
        let line_start = self.newlines[line - 2] + 1;
        // A second declaration on the same line must not inherit the first one's docs.
        if !self.source[line_start..start].trim().is_empty() {
            return Vec::new();
        }
        let mut comments: Vec<_> = self.source[..line_start]
            .lines()
            .rev()
            .map_while(|text| {
                let comment = text.trim_start().strip_prefix("///")?;
                (!comment.starts_with('/')).then_some(text)
            })
            .collect();
        comments.reverse();
        comments
    }

    fn get_route(&mut self) -> Parsed<Route> {
        self.expect("@GET")?;
        let Some((path, rest)) = self.rest.strip_prefix('"').and_then(|s| s.split_once('"')) else {
            return self.error("expected a quoted route path");
        };
        if !crate::web::valid_path(path) {
            return self.error("expected a literal route such as / or /price");
        }
        self.rest = rest;
        self.skip();
        let mut route = Route::new(path);
        if self.take("(") {
            let name = self.name()?;
            self.expect("<=")?;
            let digits = self.consume_while(|c| c.is_ascii_digit());
            let Ok(limit) = digits.parse::<u32>() else {
                return self.error("expected an unsigned upper bound");
            };
            route.bound = Some((name.to_owned(), limit));
            self.expect(")")?;
        }
        if self.take("->") {
            route.field = self.ident()?.to_owned();
        }
        Ok(route)
    }

    fn function(&mut self, output: &mut Translation, replacement: Option<&str>) -> Parsed<()> {
        if self.mode == Mode::Server
            && matches!(
                self.rest.split(|c| !ident_char(c)).next(),
                Some("import" | "use" | "extern")
            )
        {
            return self.error("Blasto has no package imports yet. Keep native libraries in the host application and use a local helper.");
        }
        let documentation = matches!(self.mode, Mode::Documentation | Mode::Browser).then(|| {
            let comments = self.doc_lines(self.offset(), self.line());
            let examples = comments
                .iter()
                .filter_map(|text| doc_directive(text))
                .map(|text| text.trim().to_owned())
                .collect();
            let description = comments
                .into_iter()
                .map(|text| text.trim_start()[3..].trim())
                .collect::<Vec<_>>()
                .join("\n");
            (description, examples)
        });
        let mut route = if self.rest.starts_with('@') {
            let route = self.get_route()?;
            if output.routes.iter().any(|other| other.path == route.path) {
                return self.error("duplicate GET path");
            }
            Some(route)
        } else {
            None
        };
        let line = self.line();
        let start = self.offset();
        self.expect("fn")?;
        let main = self.take("main");
        let name = if main {
            if self.saw_main {
                return self.error("duplicate main function");
            }
            self.saw_main = true;
            "main"
        } else {
            let first = self.name()?;
            if self.rest.starts_with('.') {
                if route.is_some() {
                    return self.error("use a plain name for an @GET handler and call the namespaced helper inside it");
                }
                if crate::builtins::is_namespace(first) {
                    return self.error(format!(
                        "namespace `{first}` is reserved for library functions"
                    ));
                }
                self.qualified_helper(first)?
            } else {
                first
            }
        };
        if self.record_types.iter().any(|record| record.name == name) {
            return self.error(format!("`{name}` already names a record"));
        }
        self.expect("(")?;
        let internal = !main && route.is_none();
        let mut params = Vec::new();
        let mut stdin = None;
        let mut names = std::collections::HashSet::new();
        if !self.take(")") {
            loop {
                let param_line = self.line();
                let from_stdin = self.at_word("@stdin") && self.take("@stdin");
                if from_stdin && (!main || route.is_some() || stdin.is_some()) {
                    return self.error("use @stdin once on a str parameter of main");
                }
                let param = self.name()?;
                if !names.insert(param) {
                    return self.error("duplicate parameter name");
                }
                self.expect(":")?;
                let list = self.take("[");
                if list && !internal {
                    return self.error(
                        "only a !pure helper can take a list. Use a single value for main or @GET",
                    );
                }
                if list && self.rest.starts_with('[') {
                    return self.error("choose one list of integers, bool, str or records");
                }
                let ty = self.ty(internal)?;
                if list {
                    self.expect("]")?;
                    self.needs_text |= ty == "str";
                    output.has_list_params = true;
                }
                if from_stdin {
                    if ty != "str" {
                        return self.error("@stdin reads text. Use @stdin saved: str");
                    }
                    stdin = Some((param, param_line));
                    output.reads_stdin = true;
                    self.needs_text = true;
                }
                if let Some(route) = &mut route {
                    if let Err(message) = route.add_param(param, ty) {
                        return self.error(message);
                    }
                }
                params.push(Parameter {
                    name: param,
                    ty,
                    line: param_line,
                    list,
                });
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        let (result, pure) = if main {
            if matches!(self.mode, Mode::Tests { .. } | Mode::Server | Mode::Browser) {
                output.emit(line, "fn blasto_original_main() {");
            } else {
                output.emit(line, "fn main() {");
            }
            if !params.is_empty() {
                output.emit(
                    line,
                    "    let mut blasto_args = std::env::args_os().skip(1);",
                );
                for p in &params {
                    let (param, ty, origin) = (p.name, p.ty, p.line);
                    if stdin == Some((param, origin)) {
                        continue;
                    }
                    let parse = if ty == "str" {
                        String::new()
                    } else {
                        format!(".and_then(|s| s.parse::<{ty}>().ok())")
                    };
                    output.emit(origin, &format!(
                        r#"    let v_{param} = blasto_args.next().and_then(|s| s.into_string().ok()){parse}.unwrap_or_else(|| {{ eprintln!("expected argument {param}: {ty}"); std::process::exit(2) }});"#
                    ));
                    if ty == "str" && !self.owned {
                        output.emit(origin, &format!("    let v_{param} = v_{param}.as_str();"));
                    }
                }
                output.emit(line, r#"    if blasto_args.next().is_some() { eprintln!("unexpected extra argument"); std::process::exit(2) }"#);
            }
            // Validate ordinary arguments before waiting for a pipe. Test and web
            // hosts replace main and have no reason to access standard input.
            if let Some((param, origin)) = stdin {
                let read = if matches!(self.mode, Mode::Program | Mode::Documentation) {
                    "blasto_read_stdin()"
                } else {
                    "String::new()"
                };
                output.emit(origin, &format!("    let v_{param} = {read};"));
            }
            (None, false)
        } else {
            self.expect("->")?;
            if self.rest.starts_with('[') {
                return self.error("a helper can take a list as input but cannot return a list");
            }
            let ty = self.ty(internal)?;
            let pure = self.take("!");
            if pure {
                self.expect("pure")?;
            } else if params.iter().any(|p| p.list) {
                return self.error("mark a helper that takes a list with `!pure`");
            } else if !scalar_type(ty) || params.iter().any(Parameter::record) {
                return self.error("mark a helper that takes or returns a record with `!pure`");
            }
            // Edit recovery also needs forward helper names before counting calls.
            if !self.owned && (self.collect_edits || params.iter().any(Parameter::record)) {
                self.discovered_inputs.insert(
                    name.to_owned(),
                    params.iter().map(Parameter::record).collect(),
                );
            }
            let args = params
                .iter()
                .map(|p| p.rust(self.owned))
                .collect::<Vec<_>>()
                .join(", ");
            // Returned strings borrow at most as long as the shortest-lived input.
            let lifetime = if !self.owned && (ty == "str" || params.iter().any(|p| p.ty == "str")) {
                "<'s>"
            } else {
                ""
            };
            output.emit(
                line,
                &format!(
                    "fn {}{lifetime}({args}) -> {} {{",
                    rust_helper(name),
                    rust_type(ty, self.owned)
                ),
            );
            if matches!(self.mode, Mode::Tests { coverage: true }) {
                // Indices match helper declaration order, including forward calls.
                let index = output.functions.len();
                output.emit(line, &format!("    BLASTO_CALLS[{index}].fetch_add(1, std::sync::atomic::Ordering::Relaxed);"));
            }
            (Some(ty), pure)
        };
        if let Some(route) = &mut route {
            if !pure {
                return self.error("@GET requires a helper marked !pure");
            }
            if let Err(message) = route.finish(name, result.expect("pure helper"), line) {
                return self.error(message);
            }
            output.routes.push(route.clone());
        }
        let signature = &self.source[start..self.token_end];
        let body_start = self.offset();
        self.expect("{")?;
        self.statements(output, main, 0, 0)?;
        if result.is_some() {
            let result_start = self.offset();
            let line = self.line();
            self.numeric_only = replacement == Some(name);
            let value = if self.collect_edits
                && internal
                && !name.contains('.')
                && self.suggest_final_result(start)
            {
                // Recovery output is discarded. Only the rechecked copy can compile.
                String::new()
            } else {
                self.expression(0)?
            };
            self.numeric_only = false;
            output.functions.push(Function {
                name: name.to_owned(),
                signature: signature.to_owned(),
                body: result_start..self.token_end,
                rust_line: output.lines.len() + 1,
                line,
                pure,
            });
            output.emit(line, &format!("    {value}"));
        }
        output.emit(self.line(), "}");
        self.expect("}")?;
        if let Some((description, doc_examples)) = documentation {
            if main {
                output.main_inputs = params
                    .iter()
                    .map(|p| (p.name.to_owned(), p.label()))
                    .collect();
            }
            let doc_args = params
                .iter()
                .map(|p| {
                    let tag = if stdin == Some((p.name, p.line)) {
                        "@stdin "
                    } else {
                        ""
                    };
                    format!("{tag}{}: {}", p.name, p.label())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let mut signature = format!("fn {name}({doc_args})");
            if let Some(ty) = result {
                signature.push_str(" -> ");
                signature.push_str(ty);
            }
            if pure {
                signature.push_str(" !pure");
            }
            output.declarations.push(Declaration {
                name: name.to_owned(),
                signature,
                parameter_types: params.iter().map(Parameter::label).collect(),
                result_type: result.map(str::to_owned),
                line,
                body: body_start..self.token_end,
                description,
                doc_examples,
                route,
                calls: std::mem::take(&mut self.calls),
                pure,
            });
        }
        Ok(())
    }

    // Keep existing helpers and variables named fail. Only this statement in
    // main can end a command. A literal avoids printing a damaged input.
    fn failure_statement(&mut self, output: &mut Translation, indent: &str) -> Parsed<bool> {
        let mut probe = self.look_ahead();
        if !probe.take("fail") || !probe.rest.starts_with('(') {
            return Ok(false);
        }
        let line = self.line();
        self.expect("fail")?;
        self.expect("(")?;
        if !self.rest.starts_with('"') {
            return self.error("use a fixed message such as `fail(\"Check the list.\");`");
        }
        let message = self.string_value()?;
        if message.trim().is_empty() || !safe_line(&message) {
            return self.error("give fail one line of readable text");
        }
        self.expect(")")?;
        self.take(";");
        self.handles_failure = true;
        output.emit(
            line,
            &format!(r#"{indent}eprintln!("{{}}", {message:?}); std::process::exit(1);"#),
        );
        Ok(true)
    }

    fn statements(
        &mut self,
        output: &mut Translation,
        main: bool,
        depth: usize,
        loop_depth: usize,
    ) -> Parsed<()> {
        let indent = "    ".repeat(depth + 1);
        loop {
            let line = self.line();
            if self.take("let") {
                // Contextual keywords keep existing names like "let mut = 1" valid.
                let mut var = self.name()?;
                let mutable = var == "mut" && self.rest.starts_with(ident_start);
                if mutable {
                    var = self.name()?;
                    output.has_mutation = true;
                }
                let annotation = if self.take(":") {
                    if mutable && self.rest.starts_with('[') {
                        let list = self.growable_list()?;
                        output.emit(line, &format!("{indent}let mut v_{var} = {list};"));
                        continue;
                    }
                    let ty = self.ty(false)?;
                    // A local string can borrow a main argument. Only signatures
                    // need an explicit lifetime shared by inputs and results.
                    if ty == "str" && !self.owned {
                        ": &str".to_owned()
                    } else {
                        format!(": {}", rust_type(ty, self.owned))
                    }
                } else {
                    String::new()
                };
                self.expect("=")?;
                let value = self.expression(0)?;
                if !(self.collect_edits && self.suggest_binding_separator(main)) {
                    self.expect(";")?;
                }
                let (modifier, value) = if mutable {
                    ("mut ", format!("blasto_mutable({value})"))
                } else {
                    ("", value)
                };
                output.emit(
                    line,
                    &format!("{indent}let {modifier}v_{var}{annotation} = {value};"),
                );
            } else if main && self.at_word("fail") && self.failure_statement(output, &indent)? {
                break;
            } else if main && self.take("print") {
                self.expect("(")?;
                // Only compiler-generated placeholders enter the format string.
                // Rust evaluates the arguments in order before writing the line.
                let mut parts = vec![self.expression(0)?];
                while self.take(",") {
                    if parts.len() == 64 {
                        return self.error("print accepts at most 64 values");
                    }
                    parts.push(self.expression(0)?);
                }
                self.expect(")")?;
                let format = "{}".repeat(parts.len());
                let values = parts.join(", ");
                output.emit(line, &format!("{indent}println!(\"{format}\", {values});"));
                if !self.take(";") {
                    if self.collect_edits && self.suggest_print_separator() {
                        continue;
                    }
                    if self.next_statement() {
                        return self.error_with_hint("expected `}`", Hint::Semicolon);
                    }
                    break;
                }
            } else if self.at_word("if") {
                if !self.if_statement(output, main, depth, loop_depth)? {
                    break;
                }
            } else if self.rest.starts_with(ident_start) {
                if self.list_update(output, &indent, !main && depth == 0)?
                    || self.loop_statement(output, main, depth, loop_depth)?
                {
                    continue;
                }
                // A helper's result can begin with a name too. Consume only
                // assignment heads. In particular, preserve ==.
                let saved = (self.rest, self.token_end);
                let head = self.ident()?;
                if self.rest.starts_with("+=") || self.rest.starts_with("-=") {
                    if self.collect_edits && self.suggest_assignment(head) {
                        continue;
                    }
                    return self.error_with_hint(
                        "write the full assignment instead of `+=` or `-=`",
                        Hint::Assignment,
                    );
                }
                if self.is_field_assignment() {
                    return self.error("record fields are read-only");
                }
                if !keyword(head)
                    && conversion(head).is_none()
                    && !self.rest.starts_with("==")
                    && self.take("=")
                {
                    output.has_mutation = true;
                    let value = self.expression(0)?;
                    self.expect(";")?;
                    output.emit(line, &format!("{indent}v_{head} = {value};"));
                } else {
                    (self.rest, self.token_end) = saved;
                    break;
                }
            } else {
                break;
            }
        }
        Ok(())
    }

    // A helper can finish with an if expression, even as the first operand
    // of a longer calculation. A statement block can never parse as a single
    // value in each arm. Leave the cursor untouched for a final expression.
    fn if_statement(
        &mut self,
        output: &mut Translation,
        main: bool,
        mut depth: usize,
        loop_depth: usize,
    ) -> Parsed<bool> {
        let mut value_error = if !main && depth == 0 {
            let mut value = self.look_ahead();
            // A recoverable final value must reach the real expression parser.
            // The probe has its own edit list, discarded with the probe.
            value.collect_edits = self.collect_edits;
            let Err(error) = value.primary(0) else {
                return Ok(false);
            };
            Some((value.rest, error))
        } else {
            None
        };
        let mut prefix = "";
        let mut needs_else = None;
        loop {
            let line = self.line();
            let conditional = self.take("if");
            let header = if conditional {
                if depth >= MAX_BLOCK_DEPTH {
                    return self.error("control flow may nest at most 32 levels");
                }
                let condition = if self.starts_guarded_update() {
                    output.has_mutation = true;
                    needs_else = Some("if try");
                    self.guarded_update()?
                } else {
                    if self.at_word("let") {
                        needs_else = Some("if let");
                    }
                    self.condition(0)?
                };
                format!("{prefix}if {condition}")
            } else {
                "else".to_owned()
            };
            self.expect("{")?;
            let indent = "    ".repeat(depth + 1);
            output.emit(line, &format!("{indent}{header} {{"));
            self.statements(output, main, depth + 1, loop_depth)?;
            // If a value stopped the first block, keep the more specific
            // expression diagnostic, e.g. a missing else after a valid value.
            if let Some((rest, error)) = value_error.take() {
                if !self.rest.starts_with('}') && rest.len() <= self.rest.len() {
                    self.rest = rest;
                    return self.error_with_hint(error.message, error.hint);
                }
            }
            output.emit(self.line(), &format!("{indent}}}"));
            self.expect("}")?;
            if !conditional || !self.take("else") {
                if let (true, Some(guard)) = (conditional, needs_else) {
                    return self.error(format!(
                        "add a final `else` block to handle an unsuccessful `{guard}`"
                    ));
                }
                return Ok(true);
            }
            // Each else if adds a nested branch in the generated program.
            if self.at_word("if") {
                depth += 1;
            }
            prefix = "else ";
        }
    }

    fn expression(&mut self, depth: usize) -> Parsed<String> {
        self.logical(depth, true)
    }

    fn logical(&mut self, depth: usize, allow_equality: bool) -> Parsed<String> {
        if depth == 0 {
            self.terms = 0;
        }
        if self.mode == Mode::Replacement {
            return self.arithmetic(depth);
        }
        // Emit Rust's short-circuit operators directly. Both languages group
        // && before ||. Every operand respects the same outer test separator.
        let mut result = self.comparison(depth, allow_equality)?;
        loop {
            let op = if self.take("&&") {
                " && "
            } else if self.take("||") {
                " || "
            } else if self.rest.starts_with(['&', '|']) {
                return self.error("use `&&` for boolean AND or `||` for boolean OR");
            } else {
                return Ok(result);
            };
            result.push_str(op);
            result.push_str(&self.comparison(depth, allow_equality)?);
        }
    }

    fn comparison(&mut self, depth: usize, allow_equality: bool) -> Parsed<String> {
        let left = self.arithmetic(depth)?;
        // Match <= and >= before their one-character prefixes. Comparisons
        // bind less tightly than arithmetic and cannot be chained.
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            if (allow_equality || op != "==") && self.take(op) {
                let right = self.arithmetic(depth)?;
                return Ok(format!("({left} {op} {right})"));
            }
        }
        Ok(left)
    }

    // Rust gives these arithmetic operators the same precedence rules as Blasto.
    fn arithmetic(&mut self, depth: usize) -> Parsed<String> {
        let start = self.offset();
        let mut result = self.atom(depth)?;
        let mut parts = Vec::new();
        let mut join = self.collect_edits && self.rest.starts_with('+');
        if join {
            parts.push(start..self.token_end);
        }
        while let Some(op @ ('+' | '-' | '*' | '/' | '%')) = self.rest.chars().next() {
            let previous = self.token_end;
            self.rest = &self.rest[1..];
            self.skip();
            result.push(' ');
            result.push(op);
            result.push(' ');
            let next = self.offset();
            result.push_str(&self.atom(depth)?);
            if join {
                // Keep precise token spans. A comment between operands must
                // never disappear into a proposed rewrite.
                join = op == '+' && parts.len() < 64 && self.source[previous..next].trim() == "+";
                parts.push(next..self.token_end);
            }
        }
        if join {
            self.suggest_join(&parts);
        }
        Ok(result)
    }

    fn list(&mut self, depth: usize) -> Parsed<String> {
        if self.rest.starts_with(']') {
            return self.error("a list needs at least one item");
        }
        // Bound the storage for literals even across many let bindings. List
        // values borrow fixed arrays, so copying a name only copies a reference.
        let mut values = Vec::new();
        loop {
            if values.len() == 64 {
                return self.error("a list supports at most 64 items");
            }
            if self.list_items == 1024 {
                return self.error("a program supports at most 1024 list items");
            }
            self.list_items += 1;
            values.push(self.expression(depth + 1)?);
            if self.take("]") {
                break;
            }
            self.expect(",")?;
        }
        Ok(format!("&blasto_list([{}])", values.join(", ")))
    }

    fn atom(&mut self, depth: usize) -> Parsed<String> {
        // Bound both parser recursion and the depth of a left-associative Rust expression.
        self.terms += 1;
        if depth > 64 || self.terms > 256 {
            return self.error("expression too complex; split it into let bindings");
        }
        let value = self.primary(depth)?;
        if self.mode != Mode::Replacement && self.rest.starts_with(".trim()") {
            return self.error_with_hint("unexpected `.trim()` after a value", Hint::Trim);
        }
        if self.mode != Mode::Replacement && self.take("[") {
            self.list_ops = true;
            let index = self.expression(depth + 1)?;
            self.expect("]")?;
            return Ok(format!("blasto_at({value}, {index})"));
        }
        Ok(value)
    }

    // Determine the value type before a list reader coerces a fixed-size
    // array reference to a slice. Both strict and guarded reads use this path.
    fn variable(&self, name: &str) -> String {
        if self.owned {
            format!("v_{name}.blasto_read()")
        } else {
            format!("v_{name}")
        }
    }

    fn integer_conversion(&mut self, ty: &str, argument_depth: usize) -> Parsed<String> {
        self.expect("(")?;
        let mut value = self.expression(argument_depth)?;
        self.expect(")")?;
        // A lone decimal literal would otherwise default to i32, even inside
        // parentheses or a negation. Leave arithmetic and typed inputs alone.
        let prefix = value.trim_end_matches(')');
        let digits = prefix.trim_start_matches(['(', '-', ' ']);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            value.insert_str(prefix.len(), "i128");
        }
        if self.numeric_only {
            return Ok(format!("std::convert::TryInto::<{ty}>::try_into({value})"));
        }
        self.conversions = true;
        Ok(format!("BlastoInteger::<{ty}>::blasto_integer({value})"))
    }

    fn primary(&mut self, depth: usize) -> Parsed<String> {
        if self.mode != Mode::Replacement && self.take("[") {
            return self.list(depth);
        }
        if self.take("(") {
            let inner = self.expression(depth + 1)?;
            self.expect(")")?;
            return Ok(format!("({inner})"));
        }
        if self.take("-") {
            return Ok(format!("- {}", self.atom(depth + 1)?));
        }
        if self.mode != Mode::Replacement && self.take("!") {
            // A bare Rust ! would also accept integers as a bitwise complement.
            return Ok(format!(
                "<bool as std::ops::Not>::not({})",
                self.atom(depth + 1)?
            ));
        }
        if self.mode != Mode::Replacement && self.take("if") {
            // Only wrap a whole value, never the right operand of an operator.
            // A helper's result probe calls primary directly, before counting an atom.
            let standalone = self.collect_edits && depth == 0 && self.terms <= 1;
            let start = self.token_end - "if".len();
            if self.starts_guarded_update() {
                return self.error("write `if try` as a separate statement before using the list");
            }
            let condition = self.condition(depth + 1)?;
            self.expect("{")?;
            let yes = self.expression(depth + 1)?;
            self.expect("}")?;
            self.expect("else")?;
            if standalone && self.at_word("if") {
                return self.suggest_else_if(start);
            }
            self.expect("{")?;
            let no = self.expression(depth + 1)?;
            self.expect("}")?;
            return Ok(format!("(if {condition} {{ {yes} }} else {{ {no} }})"));
        }
        if self.rest.starts_with('"') {
            let literal = self.string()?;
            return Ok(if self.owned {
                format!("String::from({literal})")
            } else {
                literal
            });
        }
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok(self.consume_while(|c| c.is_ascii_digit()).to_owned());
        }
        if self.rest.starts_with('?') {
            if self
                .rest
                .strip_prefix("?body")
                .is_some_and(|s| !s.starts_with(ident_char))
            {
                return self.error_with_hint("unresolved expression hole", Hint::Body);
            }
            return self.error("unresolved expression hole");
        }
        if self.rest.is_empty()
            || self
                .rest
                .starts_with([')', '}', '{', ';', ',', '&', '|', '='])
        {
            return self.error("expected an expression");
        }
        let start = self.rest;
        let name = self.ident()?;
        if let Some(ty) = conversion(name) {
            let converted = self.integer_conversion(ty, depth + 1)?;
            return Ok(format!(
                "{converted}.expect(\"invalid decimal or integer out of range for {ty}\")"
            ));
        }
        if self.mode != Mode::Replacement && matches!(name, "true" | "false") {
            return Ok(name.to_owned());
        }
        if keyword(name) {
            self.rest = start;
            return self.error(format!("`{name}` cannot be used in an expression"));
        }
        // A single dot selects a field or, with parentheses, a function.
        // The double dot still belongs to a range such as a..b.
        let (name, builtin) = if self.rest.starts_with('.') && !self.rest.starts_with("..") {
            let (full, entry) = if crate::builtins::is_namespace(name) && self.is_dotted_call() {
                self.expect(".")?;
                let method = self.ident()?;
                let qualified = format!("{name}.{method}");
                if qualified == "text.split" {
                    self.rest = start;
                    return self.error("give the parts a list type, as in `let mut parts: [str] = text.split(value, separator);`");
                }
                if qualified == "json.decode" {
                    self.rest = start;
                    return self.error(
                        "give the list a type, as in `let mut cart: [Item] = json.decode(saved);`",
                    );
                }
                let Some(entry) = crate::builtins::find(&qualified) else {
                    self.rest = start;
                    return self.error(format!("unknown library function `{qualified}`"));
                };
                self.builtins = true;
                self.encodes_json |= entry.name == "json.encode";
                self.needs_text |= name != "math";
                (entry.name, Some(entry))
            } else {
                let full = self.qualified_helper(name)?;
                if !self.rest.starts_with('(') {
                    if self.mode == Mode::Replacement {
                        return self.error("record fields are not allowed in a replacement");
                    }
                    let field = &full[name.len() + 1..];
                    return Ok(format!("Clone::clone(&v_{name}.field_{field})"));
                }
                (full, None)
            };
            self.expect("(")?;
            (full, entry)
        } else if self.take("(") {
            (name, None)
        } else {
            return Ok(self.variable(name));
        };
        if self.mode == Mode::Replacement {
            self.rest = start;
            return self.error("only integer conversions can be called in a replacement");
        }
        if builtin.is_none() && !name.contains('.') && name.as_bytes()[0].is_ascii_uppercase() {
            if self.has_named_fields() {
                return self.record_value(name, depth);
            }
            if self.record_types.iter().any(|record| record.name == name) {
                return self.error(format!("give each field of `{name}` a name and a value"));
            }
        }
        if builtin.is_some_and(|entry| entry.name == "html.template") {
            let literal = self.rest;
            if !literal.starts_with('"') {
                return self.error("html.template requires one string literal");
            }
            let value = self.string_value()?;
            self.expect(")")?;
            let template = match crate::template::compile(&value) {
                Ok(template) => template,
                Err(message) => {
                    self.rest = literal;
                    return self.error(format!("html.template: {message}"));
                }
            };
            self.template_loops |= template.loops;
            return Ok(template.rust);
        }
        if self.collect_edits
            && builtin.is_none()
            && self.rest.starts_with('\'')
            && self.suggest_char_replace(name, self.source.len() - start.len())
        {
            // Recovery output is discarded. Only the rechecked source copy may compile.
            return Ok(String::new());
        }
        self.list_ops |= builtin.is_none() && name == "len";
        if self.mode == Mode::Documentation && builtin.is_none() {
            self.calls.push(name.to_owned());
        }
        let record_inputs = self.record_inputs.and_then(|all| all.get(name));
        let mut args = Vec::new();
        if !self.take(")") {
            loop {
                let borrow = record_inputs.and_then(|inputs| inputs.get(args.len())) == Some(&true);
                args.push(if borrow {
                    self.record_argument(depth + 1)?
                } else {
                    self.expression(depth + 1)?
                });
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        if self.collect_edits && builtin.is_none() && name.contains('.') {
            self.suggest_call(name, self.source.len() - start.len());
        }
        if let Some(entry) = builtin {
            if entry.inputs.len() != args.len() {
                self.rest = start;
                return self.error(format!(
                    "{} expects {} arguments",
                    entry.name,
                    entry.inputs.len()
                ));
            }
            return Ok(format!(
                "blasto_{}({})",
                entry.name.replace('.', "_"),
                args.join(", ")
            ));
        }
        Ok(format!("{}({})", rust_helper(name), args.join(", ")))
    }

    fn string(&mut self) -> Parsed<String> {
        // One escaped Rust literal keeps source line mappings intact.
        Ok(format!("{:?}", self.string_value()?))
    }

    fn string_value(&mut self) -> Parsed<String> {
        if self.mode != Mode::Replacement {
            if let Some(after) = self.rest.strip_prefix("\"\"\"") {
                let Some((body, rest)) = after.split_once("\"\"\"") else {
                    return self.error("unterminated block string");
                };
                self.rest = rest;
                self.skip();
                return Ok(body.replace("\r\n", "\n"));
            }
        }
        self.rest = &self.rest[1..];
        let mut value = String::new();
        while let Some(ch) = self.rest.chars().next() {
            match ch {
                '"' => {
                    self.rest = &self.rest[1..];
                    self.skip();
                    return Ok(value);
                }
                '\\' => {
                    let escape = match self.rest.as_bytes().get(1) {
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        _ => return self.error("unsupported string escape"),
                    };
                    value.push(escape);
                    self.rest = &self.rest[2..];
                }
                '\n' | '\r' => return self.error("unterminated string"),
                c => {
                    value.push(c);
                    self.rest = &self.rest[c.len_utf8()..];
                }
            }
        }
        self.error("unterminated string")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_cli_entry_point_can_read_standard_input() {
        let source = "fn main(@stdin text: str) { print(text) }";
        let cli = translate(source).unwrap();
        assert!(cli.rust.contains("std::io::stdin()"));
        assert!(crate::replay::require_expression_scope(&cli).is_err());
        for host in [
            translate_tests,
            translate_coverage,
            translate_browser,
            translate_server,
        ] {
            let code = host(source).unwrap();
            assert!(code.reads_stdin);
            assert!(!code.rust.contains("blasto_read_stdin"));
            assert!(crate::replay::require_expression_scope(&code).is_err());
        }
        let ordinary = translate("fn main(text: str) { print(text) }").unwrap();
        assert!(!ordinary.reads_stdin);
        assert!(!ordinary.rust.contains("blasto_read_stdin"));
    }

    #[test]
    fn template_loops_follow_the_same_repair_rules_as_other_loops() {
        let code = translate(include_str!("../examples/shops.blasto")).unwrap();
        assert!(code.has_loops && code.owned_text);
        assert!(validate_replacement(r#"html.template("{{ value }}")"#).is_err());
        let plain = translate(r#"fn main() { print("{% for x in y %}") }"#).unwrap();
        assert!(!plain.has_loops && !plain.owned_text);
    }

    #[test]
    fn loops_are_statements_and_keep_the_final_expression_separate() {
        let source = concat!(
            "fn sum(n:u32) -> u32 !pure {\n",
            "    let mut s = 0;\n",
            "    for i in 0..n {\n",
            "        s = s + i;\n",
            "    }\n",
            "    s // answer\n}\nfn main() {}",
        );
        let code = translate(source).unwrap();
        let helper = &code.functions[0];
        assert!(code.has_loops && code.has_mutation && helper.pure);
        assert_eq!(&source[helper.body.clone()], "s");
        assert_eq!(helper.line, 6);
        assert_eq!(code.lines[helper.rust_line - 1], 6);
        assert_eq!(&code.lines[2..9], [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        for edit in [
            "for i in 0..1 {}",
            "for i in 0..=1 {}",
            "let mut s = 0; s",
            "s = 1",
            "s; s = 1; s",
        ] {
            assert!(validate_replacement(edit).is_err(), "{edit}");
        }
    }

    #[test]
    fn branch_statements_keep_the_final_expression_and_calls_separate() {
        let source = r#"fn count(ready:bool) -> u32 {
    let mut total = 0;
    if open(ready) {
        if ready { total = first(); }
    } else if later() {
        let extra = second();
        total = extra;
    } else {}
    if ready { total } else { last() } + 1
}
fn main() { if true { print(count(true)) } }"#;
        let program = translate_docs(source).unwrap();
        let helper = &program.functions[0];
        assert!(program.has_mutation && !program.has_loops);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.lines[helper.rust_line - 1], 9);
        assert_eq!(
            &source[helper.body.clone()],
            "if ready { total } else { last() } + 1"
        );
        assert_eq!(
            program.declarations[0].calls,
            ["open", "first", "later", "second", "last"]
        );
        assert!(validate_replacement("if true { total = 1; }").is_err());
    }

    #[test]
    fn if_statements_require_blocks_and_limit_nested_or_chained_conditions() {
        for bad in [
            "if true print(1)",
            "if true {} else print(2)",
            "if true { 1 } else { 2 }",
            "if true {} else {} else {}",
            "if true { print(1) print(2) }",
            "if true {};",
        ] {
            assert!(
                translate(&format!("fn main() {{ {bad} }}")).is_err(),
                "{bad}"
            );
        }
        for levels in [32, 33] {
            for body in [
                format!("{}{}", "if true {".repeat(levels), "}".repeat(levels)),
                format!(
                    "{}if true {{}} else {{}}",
                    "if false {} else ".repeat(levels - 1)
                ),
            ] {
                let source = format!("fn main() {{ {body} }}");
                assert_eq!(translate(&source).is_ok(), levels == 32, "{body}");
                let helper = format!("fn f()->u8 {{ {body} 1 }} fn main() {{}}");
                if levels == 32 {
                    translate(&helper).unwrap();
                } else {
                    assert!(translate(&helper)
                        .unwrap_err()
                        .message
                        .contains("32 levels"));
                }
            }
        }
    }

    #[test]
    fn malformed_helper_branches_report_the_failed_value_or_statement() {
        for (body, line, message) in [
            ("if true { 1 }", 3, "expected `else`"),
            (
                "if true { 1 } else { ?body }",
                2,
                "unresolved expression hole",
            ),
            ("if true { let n = 1 } 0", 2, "expected `;`"),
            (
                "if true { break; } 0",
                2,
                "break is only allowed inside a loop",
            ),
        ] {
            let source = format!("fn value() -> u8 {{\n{body}\n}} fn main() {{}}");
            let error = translate(&source).unwrap_err();
            assert_eq!(error.message, message, "{body}");
            assert_eq!(error.line, line, "{body}");
        }
    }

    #[test]
    fn reject_malformed_or_excessively_nested_loops() {
        for body in [
            "for i in 0.. {}",
            "for i in ..5 {}",
            "for i in 1..= {}",
            "for i in ..=3 {}",
            "for i in 1.. =3 {}",
            "for i in 1..=2..3 {}",
            "for i in 1..2..3 {}",
            "for i in 1..2 { i }",
            "for i in 1..2 { print(i) }",
            "for i in 1..2 { let n=2 }",
            "let mut n = 1; n = 2",
            "let mut n = 1; n += 2;",
        ] {
            let source = format!("fn f()->u32 {{ {body} 1 }} fn main(){{}}");
            assert!(translate(&source).is_err(), "{body}");
        }
        for levels in [16, 17] {
            let source = format!(
                "fn main(){{{}{}}}",
                "for i in 0..1 {".repeat(levels),
                "}".repeat(levels)
            );
            assert_eq!(translate(&source).is_ok(), levels == 16);
        }
    }

    #[test]
    fn loop_words_are_contextual_and_ordinary_programs_have_no_budget() {
        let source = "fn for(in:u32)->bool { let mut = 2; in == mut } fn main(){print(for(2))}";
        let code = translate(source).unwrap();
        assert!(!code.has_loops && !code.has_mutation);
        assert!(!code.rust.contains("BLASTO_REMAINING"));
    }

    #[test]
    fn coverage_instruments_only_requested_test_builds() {
        let source = "fn f()->u8 {1} test f() == 1 fn main() { print(f()) }";
        for ordinary in [
            translate(source),
            translate_tests(source),
            translate_server(source),
        ] {
            assert!(!ordinary.unwrap().rust.contains("BLASTO_CALLS"));
        }
        let code = translate_coverage(source).unwrap();
        assert_eq!(code.rust.matches(".fetch_add(").count(), 1);
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn lines_cover_multiline_and_multiple_statements() {
        let program = translate(
            "// test\r\nfn area(a:u64,b:u64)->u64 !pure {\n  a * b\n}\n\nfn main() {\n  let n = area(2,\n    3); print(n)\n}"
        ).unwrap();
        assert_eq!(program.lines, [1, 1, 2, 3, 4, 6, 7, 8, 9]);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert!(program.rust.contains("let v_n = f_area(2, 3);"));
    }

    #[test]
    fn strings_stay_literal_and_do_not_break_line_mapping() {
        let program =
            translate(r#"fn main(){ print("{}\n\"); panic!(\"oops\");// Ω \\") }"#).unwrap();
        assert!(program
            .rust
            .contains(r#"println!("{}", "{}\n\"); panic!(\"oops\");// Ω \\");"#));
        assert_eq!(program.rust.lines().count(), program.lines.len());
    }

    #[test]
    fn identifiers_are_scoped_and_keywords_are_whole_words() {
        let program = translate(
            "fn mainly(unsafe:str)->str { unsafe } fn main(){ let letdown = mainly(\"yes\"); print(letdown) }"
        ).unwrap();
        assert!(program.rust.contains("fn f_mainly<'s>(v_unsafe: &'s str)"));
        assert!(program.rust.contains("v_letdown"));
    }

    #[test]
    fn qualified_helpers_keep_exact_names_and_body_ranges() {
        let source = concat!(
            "// Café\n",
            "/// test cart.total(1) == 5\n",
            "fn cart.total(n:u32)->u32 !pure { len.price() * n }\n",
            "fn len.price()->u32 { 5 }\n",
            "test cart.total(1) == len.price()\n",
            "fn main() { print(cart.total(2)) }",
        );
        let docs = translate_docs(source).unwrap();
        assert_eq!(docs.declarations[0].calls, ["len.price"]);
        assert_eq!(docs.tests[0].calls, ["cart.total", "len.price"]);
        for code in [
            docs,
            translate_server(source).unwrap(),
            translate_browser(source).unwrap(),
            translate_doc_tests(source, true).unwrap(),
            translate_fix(source, FixProbe::Detect).unwrap(),
        ] {
            let cart = &code.functions[0];
            assert_eq!(cart.name, "cart.total");
            assert_eq!(&source[cart.body.clone()], "len.price() * n");
            assert!(code.rust.contains("ns_4_cart_total(1)"));
            assert!(!code.owned_text && !code.rust.contains("fn f_len"));
            assert_eq!(code.lines.len(), code.rust.lines().count());
        }
        let wrong = source.replace("/// test cart.total", "/// test invoice.total");
        assert!(translate_doc_tests(&wrong, false).is_err());
        assert!(validate_replacement("cart.total(1)").is_err());
        assert!(validate_replacement("u32(cart.total(1))").is_err());
    }

    #[test]
    fn namespace_segments_are_identifiers_and_library_roots_stay_reserved() {
        for name in [
            "cart.main",
            "cart.u8",
            "if.total",
            "cart.2",
            "cart.// x\ntotal",
        ] {
            assert!(translate(&format!("fn {name}()->u8 {{1}} fn main(){{}}")).is_err());
            assert!(translate(&format!("fn main(){{print({name}())}}")).is_err());
        }
        let error = translate("fn main() { print(text.missing()) }").unwrap_err();
        assert_eq!(error.message, "unknown library function `text.missing`");
        let code = translate(
            "fn text()->u32 { 1 } fn cart.len()->u32 { 2 } fn main(){print(len([text(), cart.len()]))}",
        )
        .unwrap();
        assert!(code.rust.contains("fn f_len<"));
        assert!(code.rust.contains("f_text(), ns_4_cart_len()"));
    }

    #[test]
    fn booleans_and_branches_preserve_types_and_source_spans() {
        let source = include_str!("../examples/eligibility.blasto");
        let output = translate_docs(source).unwrap();
        assert_eq!(
            output.declarations[0].signature,
            "fn eligible(age: u8) -> bool !pure"
        );
        assert_eq!(
            output.declarations[1].signature,
            "fn admission(allowed: bool) -> str !pure"
        );
        assert_eq!(&source[output.functions[0].body.clone()], "age >= 18");
        assert_eq!(
            &source[output.functions[1].body.clone()],
            r#"if allowed { "Admit" } else { "Age restriction" }"#
        );
        assert_eq!(output.tests[1].expr, "eligible(18)");
        assert_eq!(output.lines.len(), output.rust.lines().count());
        assert!(output.rust.contains("fn f_eligible(v_age: u8) -> bool"));
    }

    #[test]
    fn only_exact_attached_doc_examples_can_call_their_helper() {
        let source = r#"/// test detached() == 1
// A break
///test wrong() == 0
///  test wrong() == 0
/// See test other() == 1
/// test echo("== //", -2, true) == "== //"
fn echo(text:str,n:i8,flag:bool)->str {text}
fn main(){}"#;
        let code = translate_doc_tests(source, false).unwrap();
        assert_eq!(code.tests.len(), 1);
        assert_eq!(code.tests[0].line, 6);
        assert_eq!(code.tests[0].expr, r#"echo("== //", -2, true)"#);
        assert!(translate_tests(source).unwrap().tests.is_empty());
        assert!(translate_fix(source, FixProbe::Detect)
            .unwrap()
            .tests
            .is_empty());
        for bad in [
            "other(1) == 1",
            "f(other(1)) == 1",
            "f(1) == f(1)",
            "f(1) == 1 + 1",
            "f(1 + 0) == 1",
            "f(1) == 1; test f(2) == 2",
            "f(1) == 1 // tail",
            "f(1) == 1; fn injected() -> u8 { 2 }",
            "f(\"\u{202e}\") == 1",
            "f(1)",
        ] {
            let src = format!("// title\n  /// test {bad}\nfn f(n:u8)->u8{{n}} fn main(){{}}");
            let err = translate_doc_tests(&src, false).unwrap_err();
            assert_eq!((err.line, err.column), (2, 3), "{bad}");
            assert!(translate(&src).is_ok());
        }
        assert!(translate_doc_tests("/// test main() == 1\nfn main(){}", false).is_err());
    }

    #[test]
    fn test_separator_does_not_consume_nested_comparisons() {
        let source = concat!(
            "test 2 + 3 * 4 < 20 == true\n",
            "test (2 == 3) == false\n",
            "test if 4 == 4 { 2 } else { 3 } == 2\n",
            "test true == (1 == 1)\n",
            "fn main() {}",
        );
        let harness = translate_tests(source).unwrap();
        assert_eq!(harness.tests[0].expr, "2 + 3 * 4 < 20");
        assert_eq!(harness.tests[1].expr, "(2 == 3)");
        assert_eq!(harness.tests[2].expr, "if 4 == 4 { 2 } else { 3 }");
        assert!(harness
            .rust
            .contains("blasto_report(0, (2 + 3 * 4 < 20), true);"));
        assert!(harness
            .rust
            .contains("blasto_report(2, (if (4 == 4) { 2 } else { 3 }), 2);"));
    }

    #[test]
    fn comparisons_are_non_associative_and_conditionals_are_expressions() {
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            let source = format!("fn main(){{let iffy = 1{op}2; print(iffy)}}");
            let program = translate(&source).unwrap();
            assert!(program.rust.contains(&format!("(1 {op} 2)")));
            let chained = format!("fn main(){{print(1{op}2{op}3)}}");
            assert!(translate(&chained).is_err());
        }
        for expr in [
            "if true { 1 }",
            "if true {} else { 2 }",
            "if false { 1; } else { 2 }",
            "if true { 1 } else 2",
            "!",
            "false &&",
            "true ||",
            "true & false",
            "true | false",
            "true &&& false",
            "true || || false",
        ] {
            assert!(
                translate(&format!("fn main(){{print({expr})}}")).is_err(),
                "{expr}"
            );
        }
        for word in ["bool", "true", "false", "if", "else"] {
            assert!(translate(&format!("fn main(){{let {word} = 1;}}")).is_err());
        }
    }

    #[test]
    fn tests_keep_source_order_and_run_separately_from_main() {
        let source = r#"test blasto_report(2) + 1  // keep outside expr
            == 1 + 2;
            fn main() { print("not a test") }
            test "a\tb" == "c\nd"
            fn blasto_report(test: u8) -> u8 { test }"#;
        let ordinary = translate(source).unwrap();
        let harness = translate_tests(source).unwrap();
        assert_eq!(ordinary.tests, harness.tests);
        assert_eq!(ordinary.functions, harness.functions);
        assert_eq!(ordinary.tests.len(), 2);
        assert_eq!(ordinary.tests[0].line, 1);
        assert_eq!(ordinary.tests[0].expr, "blasto_report(2) + 1");
        assert_eq!(ordinary.tests[1].line, 4);
        assert_eq!(ordinary.tests[1].expr, r#""a\tb""#);
        assert!(!ordinary.functions[0].pure);
        assert!(ordinary
            .rust
            .contains("let _ = (f_blasto_report(2) + 1) == (1 + 2);"));
        assert!(!ordinary.rust.contains("fn blasto_report"));
        assert!(harness.rust.contains("fn blasto_original_main() {"));
        let (_, body) = harness.rust.split_once("fn main() {").unwrap();
        assert_eq!(body, "\n    blasto_report(0, f_blasto_report(2) + 1, 1 + 2);\n    blasto_report(1, \"a\\tb\", \"c\\nd\");\n}\n");
        for program in [ordinary, harness] {
            assert_eq!(program.rust.lines().count(), program.lines.len());
            assert_eq!(&program.lines[program.lines.len() - 3..], &[1, 4, 1]);
        }
    }

    #[test]
    fn helper_body_spans_only_the_final_expression() {
        let source = "// π\r\nfn due(x:u32) -> u32 !pure // notes\r\n{\n  let y = x;\n  // μ\n  (y +\n   2) // final\n}\nfn main(){}";
        let program = translate(source).unwrap();
        assert_eq!(program.functions.len(), 1);
        let function = &program.functions[0];
        assert_eq!(function.name, "due");
        assert_eq!(function.signature, "fn due(x:u32) -> u32 !pure");
        assert!(function.pure);
        assert_eq!(function.line, 6);
        assert_eq!(&source[function.body.clone()], "(y +\n   2)");
        let mut fixed = source.to_owned();
        fixed.replace_range(function.body.clone(), "y");
        assert!(fixed.contains("let y = x;\n  // μ\n  y // final"));
    }

    #[test]
    fn list_parameters_are_shared_views_and_have_normalized_signatures() {
        let source = r#"
fn count(items: [ u32 ]) -> u32 !pure { len(items) }
fn names(items: [str]) -> str !pure { items[0] }
fn shop.first(items: [Item], fallback: Item) -> Item !pure {
    if let item = items[0] { item } else { fallback }
}
record Item { price: u32 }
fn main() {
    let item = Item(price: 3);
    let chosen = shop.first([item], item);
    print(count([chosen.price]))
}"#;
        let code = translate_docs(source).unwrap();
        assert!(code.has_list_params);
        assert_eq!(
            code.declarations[0].signature,
            "fn count(items: [u32]) -> u32 !pure"
        );
        assert_eq!(code.declarations[2].parameter_types, ["[Item]", "Item"]);
        assert!(!code.declarations[0].has_scalar_signature());
        assert!(code.rust.contains("fn f_count(v_items: &[u32]) -> u32"));
        assert!(code
            .rust
            .contains("fn f_names(v_items: &[String]) -> String"));
        assert!(code
            .rust
            .contains("v_items: &[Record_Item], v_fallback: &Record_Item"));
        assert!(code
            .rust
            .contains("ns_4_shop_first(&blasto_list([v_item.blasto_read()]), &v_item)"));
        assert_eq!(code.lines.len(), code.rust.lines().count());
    }

    #[test]
    fn list_parameters_are_only_for_pure_helpers() {
        for bad in [
            "fn count(items:[u8])->u32 { len(items) }",
            "fn count(items:[[u8]])->u32 !pure { len(items) }",
            "fn count(items:[Unknown])->u32 !pure { len(items) }",
            "fn copy(items:[str])->[str] !pure { items }",
            "record Cart { items: [u8] }",
            r#"@GET "/count" fn count(items:[u8])->u32 !pure { len(items) }"#,
        ] {
            assert!(
                translate(&format!("{bad} fn main() {{}}")).is_err(),
                "{bad}"
            );
        }
        assert!(translate("fn main(items:[bool]) {}").is_err());

        let plain = translate("fn main() { let items = [3]; print(len(items)) }").unwrap();
        assert!(!plain.has_list_params);
        let lists =
            translate("fn first(items: [bool])->bool !pure { items[0] } fn main() {}").unwrap();
        assert!(lists.has_list_params && !lists.owned_text);
        assert!(crate::replay::require_expression_scope(&lists).is_err());
    }

    #[test]
    fn list_syntax_and_storage_are_bounded() {
        let program = |expr: &str| translate(&format!("fn main() {{ let items = {expr}; }}"));
        for expr in [
            "[]",
            "[1,]",
            "[1; 10]",
            "[1, 2][]",
            "[1, 2][0..1]",
            "[0][0] = 5",
        ] {
            assert!(program(expr).is_err(), "{expr}");
        }
        let full = ["0"; 64].join(",");
        assert!(program(&format!("[{full},0]"))
            .unwrap_err()
            .message
            .contains("64"));
        let batch = format!("let values = [{full}];").repeat(16);
        let code = translate(&format!("fn main() {{ {batch} }}")).unwrap();
        assert_eq!(code.lines.len(), code.rust.lines().count());
        let extra = format!("fn main() {{ {batch} let extra = [0]; }}");
        assert!(translate(&extra).unwrap_err().message.contains("1024"));
        assert!(!translate("fn main() {}")
            .unwrap()
            .rust
            .contains("blasto_list"));
    }

    #[test]
    fn replacements_are_single_expressions_without_calls_or_comments() {
        for expr in [
            " checked_u32(u64(cents) * (100 - u64(pct)) / 100) ",
            "(-x + y) % 3",
            r#""quoted // text""#,
        ] {
            validate_replacement(expr).unwrap();
        }
        for expr in [
            "",
            "x;",
            "x\n+ y",
            "\"\u{1b}[2J\"",
            "\"\u{202e}abc\"",
            "x y",
            "x == y",
            "!x",
            "x && y",
            "x || y",
            "u8(!x)",
            "true",
            "false",
            "u8(x <= y)",
            "if x { 1 } else { 0 }",
            "x // comment",
            "// comment\nx",
            "a // x\n+ b",
            "print(1)",
            "helper()",
            "[1, 2]",
            "items[0]",
            "len(items)",
            "u8(f(3))",
            "let x = 2; x",
            "x } fn main() {",
            "std::process::exit(1)",
        ] {
            assert!(validate_replacement(expr).is_err(), "{expr}");
        }
    }

    #[test]
    fn rejects_invalid_programs() {
        for source in [
            "fn helper()->u8 {1}",
            "fn main(){} fn main(){}",
            "fn main(){print(std::process::exit(1))}",
            "fn main(){print(1); unsafe{} }",
            "fn main(){print(1) print(2)}",
            "fn main(){let n = 1}",
            "fn main(){print(\"unterminated)}",
            "fn main(){print(1)} // comment\n#[test]",
            "fn main(){print(?body)}",
            "fn f()->u32 !pure {print(4)} fn main(){}",
            "fn f()->u32 {main()} fn main(){}",
            "fn f()->u128 {0} fn main(){}",
            "test 1 = 1 fn main(){}",
            "test 1 == fn main(){}",
            "fn main(){} test 1 == 1 == 1",
            "fn main(){} test print(1) == 1",
            "fn main(){test 1 == 1}",
        ] {
            assert!(translate(source).is_err(), "{source}");
        }
    }

    #[test]
    fn diagnostics_count_characters() {
        let err = translate("fn main(){\n  print(\"ü\\q\")\n}").unwrap_err();
        assert_eq!((err.line, err.column), (2, 11));
        assert_eq!(err.message, "unsupported string escape");
    }

    #[test]
    fn rejects_deep_and_long_expressions() {
        for expr in [
            "(".repeat(10000),
            "[".repeat(10000),
            "items[".repeat(10000),
            "-".repeat(10000),
            "!".repeat(10000),
            "true||".repeat(10000),
            "0+".repeat(10000),
            "if true {".repeat(10000),
        ] {
            let err = translate(&format!("fn main(){{print({expr}0)}}")).unwrap_err();
            assert!(err.message.contains("too complex"));
        }
    }
}
