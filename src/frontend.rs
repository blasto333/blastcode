//! Recursive-descent parser and safe Rust emitter for TypeScript-style Blasto.
//! Only identifiers and unsigned decimal digits are copied from the input.
//! A `rust { ... }` block is the one exception. rustc checks it as safe Rust.
//! Only void functions may print or call other void functions. Rust checks value types.

mod collections;
mod edits;
pub(crate) use edits::{suggest_edits, Edit};
mod enums;
mod exports;
mod expressions;
mod growable;
mod guards;
mod imports;
use imports::Layout;
pub(crate) use imports::{imports, translate_map, translate_project, Import};
mod loops;
mod records;
mod rust;
mod statements;
mod stdlib;
mod test_ranges;
mod types;

use crate::error_help::Hint;
use crate::web::Route;
pub use enums::Enum;
pub use records::Record;
use std::borrow::Cow;
use std::collections::HashMap;
use types::{public_type, rust_type, Features, Place};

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
    pub exported: bool,
    // Only needed for a standalone route selected with --public-get.
    pub(crate) generated: std::ops::Range<usize>,
    pub(crate) first_call: Option<(String, usize, usize)>,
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
            .all(|ty| ty != "float" && scalar_type(ty))
    }
}

#[derive(Debug, Default)]
pub struct Translation {
    exports: exports::Exports,
    files: Vec<(usize, std::path::PathBuf)>,
    pub rust: String,
    /// One-based source line for each generated Rust line.
    pub lines: Vec<usize>,
    pub(crate) source_lines: Vec<String>,
    // Generated line index and column -> original line and column.
    // A single generated statement can contain several multiline slices.
    slice_sites: HashMap<usize, HashMap<usize, (usize, usize)>>,
    // Standalone CLI programs map arithmetic and checked updates to source locations.
    main_start: usize,
    operator_sites: Vec<(usize, usize, usize, usize)>,
    pub tests: Vec<TestCase>,
    /// Helpers only. The entry point has no result expression.
    pub functions: Vec<Function>,
    /// All functions, including main, for documentation and browser bindings.
    pub declarations: Vec<Declaration>,
    pub records: Vec<Record>,
    pub enums: Vec<Enum>,
    /// Uses floats, bytes, collections, enums, match, type parameters or
    /// values inside other values.
    pub(crate) extended: bool,
    pub routes: Vec<Route>,
    // Diagnostics only. Moving a token must not change a route contract.
    pub(crate) route_locations: Vec<(usize, usize)>,
    pub has_loops: bool,
    // A list slice charges for copied items. The same spelling on a string
    // must not turn a loop-free program into a loop for repair eligibility.
    pub(crate) uses_loop_budget: bool,
    /// First native-only parallel operation, for target diagnostics.
    pub parallel_at: Option<(usize, usize)>,
    /// Standard library modules this program calls, except in test builds.
    pub(crate) stdlib: Option<crate::stdlib::Usage>,
    /// Rust crates, prebuilt libraries and Rust blocks in this program.
    pub(crate) interop: crate::interop::Usage,
    pub has_mutation: bool,
    pub has_list_params: bool,
    pub reads_stdin: bool,
    pub main_inputs: Vec<(String, String)>,
    pub handles_failure: bool,
    pub(crate) owned_text: bool,
    edits: Vec<Edit>,
}

impl Translation {
    pub(crate) fn slice_site(&self, generated: usize, column: usize) -> Option<(usize, usize)> {
        self.slice_sites.get(&generated)?.get(&column).copied()
    }

    pub(crate) fn emit(&mut self, mut line: usize, mut text: &str) {
        debug_assert!(!text.contains('\n'));
        // Source markers travel with expressions through nesting and reordering.
        // String literals are escaped, so source text cannot supply a raw NUL.
        // Strip the markers before writing Rust, including for --emit=rust.
        let mut column = 1;
        while let Some((prefix, marked)) = text.split_once('\0') {
            self.rust.push_str(prefix);
            let start = column;
            column += prefix.chars().count();
            let (site, rest) = marked.split_once('\0').expect("end of source marker");
            if let Some(origin) = site.strip_prefix(';') {
                // The next line of a Rust block comes from its own source line.
                self.rust.push('\n');
                self.lines.push(line);
                line = origin.parse().expect("source line");
                column = 1;
                text = rest;
                continue;
            }
            let (function, site) = match site.strip_prefix('!') {
                Some(site) => {
                    let (index, site) = site.split_once(':').expect("operator function");
                    (Some(index.parse().expect("function index")), site)
                }
                None => (None, site),
            };
            let (row, col) = site.split_once(':').expect("source location");
            let row = row.parse().expect("source line");
            let col = col.parse().expect("source column");
            if let Some(index) = function {
                // Start the panic site on a new line so the display width of
                // any earlier literals does not affect the reported column.
                // When a slice argument is a marked expression, rustc can
                // diagnose its result inside the block. Carry the position
                // through grouping only, never through a call or an operand.
                let position = self.slice_site(self.lines.len(), start);
                self.rust.push('\n');
                self.lines.push(line);
                column = 1;
                if let Some(site) = position.filter(|_| prefix.trim_start_matches('(') == "{") {
                    self.slice_sites
                        .entry(self.lines.len())
                        .or_default()
                        .insert(column, site);
                }
                self.operator_sites
                    .push((self.lines.len() + 1, index, row, col));
            } else {
                self.slice_sites
                    .entry(self.lines.len())
                    .or_default()
                    .insert(column, (row, col));
            }
            text = rest;
        }
        self.rust.push_str(text);
        self.rust.push('\n');
        self.lines.push(line);
    }

    fn install_operator_hook(&mut self, has_stdlib: bool, has_rust: bool) {
        if self.operator_sites.is_empty() {
            return;
        }
        // Keep all generated line numbers stable. Include function names
        // and local coordinates only, never paths, source text or arguments.
        self.rust
            .insert_str(self.main_start, " blasto_operator_hook();");
        self.emit(
            1,
            "static BLASTO_OPERATOR_SITES: &[(u32, usize, u32, u32)] = &[",
        );
        for site in std::mem::take(&mut self.operator_sites) {
            self.emit(1, &format!("    {site:?},"));
        }
        self.emit(1, "];");
        self.emit(1, r#"static BLASTO_NAMES: &[&str] = &["main","#);
        for i in 0..self.functions.len() {
            self.emit(1, &format!("    {:?},", self.functions[i].name));
        }
        self.emit(1, "];");
        let mut hook = include_str!("operator.rs.template").to_owned();
        if self.extended {
            // Name the limits of the types in src/types as well.
            let next = "            Some(problem) if matches!(";
            let arm = include_str!("types/problems.rs.template");
            hook = hook.replacen(next, &format!("{arm}{next}"), 1);
        }
        for (used, prefix) in [(has_stdlib, "blasto:"), (has_rust, "rust:")] {
            if used {
                let next = "            Some(\"attempt to add with overflow\")";
                let arm = format!(
                    "            Some(problem) if problem.starts_with({prefix:?}) => problem,\n{next}"
                );
                hook = hook.replacen(next, &arm, 1);
            }
        }
        self.runtime(&hook);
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

#[cfg(test)]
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
    // Normalize harmless spelling differences in the user's source before
    // checking whether a proposed or hidden input adds any new coverage.
    // Keep the model reply grammar narrower than the source grammar.
    let mut outer = 0;
    while !proposed && parser.take("(") {
        outer += 1;
    }
    parser.expect(name).ok()?;
    parser.expect("(").ok()?;
    let mut args = Vec::new();
    loop {
        let mut parens = 0;
        while !proposed && parser.take("(") {
            parens += 1;
        }
        let literal =
            if parser.rest.starts_with(['"', '\'']) || !proposed && parser.rest.starts_with('`') {
                // string() accepts plain backticks, never interpolation.
                parser.string().ok()?
            } else if parser.take("true") {
                "true".to_owned()
            } else if parser.take("false") {
                "false".to_owned()
            } else {
                let negative = parser.take("-");
                while negative && !proposed && parser.take("(") {
                    parens += 1;
                }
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
        for _ in 0..parens {
            parser.expect(")").ok()?;
        }
        args.push(literal);
        if parser.take(")") {
            break;
        }
        parser.expect(",").ok()?;
        if !proposed && parser.take(")") {
            break;
        }
    }
    for _ in 0..outer {
        parser.expect(")").ok()?;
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
pub(crate) enum Mode {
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
        Layout::default(),
    )
}

pub(crate) fn translate_review(source: &str, name: &str) -> Parsed<Translation> {
    generate_with_text(
        source,
        Mode::Documentation,
        None,
        false,
        None,
        Some(name),
        Layout::default(),
    )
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
    generate_with_text(
        source,
        mode,
        probe,
        doc_tests,
        None,
        None,
        Layout::default(),
    )
}

// On the first pass, remember which arguments take records. The second pass
// can then borrow a record even when the helper is declared after the call.
struct HelperSignature {
    borrow: Vec<bool>,
    // Which parameters are arrays, and which stand for a value of any type.
    lists: Vec<bool>,
    open: Vec<bool>,
    returns_boolean: bool,
    type_params: usize,
    returns_collection: bool,
}

/// Facts from the first pass that hold for the whole program.
#[derive(Clone, Copy)]
struct Known<'a> {
    records: &'a [Record],
    enums: &'a [Enum],
    signatures: &'a Signatures,
    features: Features,
}

type Signatures = HashMap<String, HelperSignature>;

fn generate_with_text(
    source: &str,
    mode: Mode,
    probe: Option<FixProbe>,
    doc_tests: bool,
    known: Option<Known>,
    replacement: Option<&str>,
    layout: Layout,
) -> Parsed<Translation> {
    let owned = known.is_some();
    let mut parser = Parser::new(source, mode);
    parser.owned = owned;
    if let Some(known) = known {
        parser.record_types = known.records;
        parser.enum_types = known.enums;
        parser.signatures = Some(known.signatures);
        parser.uses = known.features;
        if layout.files.is_empty() {
            parser.visible_records.extend(known.records);
        }
    }
    let mut output = Translation {
        owned_text: owned,
        ..Translation::default()
    };
    output.runtime("#![forbid(unsafe_code)]");
    output.runtime("#![allow(dead_code, unused_variables, unused_parens, non_snake_case)]");
    Parser::rust_imports(layout.files, &mut output)?;
    let mut comparisons = Vec::new();
    let mut remaining = test_ranges::CASE_BUDGET;
    let mut units = layout.files.iter();
    if !layout.files.is_empty() {
        parser.rest = "";
    }
    loop {
        if parser.rest.is_empty() {
            let Some(unit) = units.next() else { break };
            parser.enter_file(source, unit);
            continue;
        }
        if parser.in_library() && (parser.at_word("test") || parser.rest.starts_with('@')) {
            return parser.error("keep tests and GET routes in the entry file");
        }
        if parser.at_word("import") {
            return parser.error("put local imports first and use a command that supports modules");
        }
        if parser.at_rust_block() {
            parser.rust_items(&mut output)?;
            continue;
        }
        let line = parser.line();
        if parser.at_word("interface") || parser.starts_exported_interface() {
            parser.record(&mut output, doc_tests)?;
        } else if parser.starts_enum() {
            parser.enumeration(&mut output, doc_tests)?;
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
            parser.expect("(")?;
            let start = parser.offset();
            // The first top-level === separates the two sides. The expected
            // value can be any expression, including a ternary or a comparison.
            let got = parser.logical(0, false)?;
            let got = parser.read_slice(got);
            let expr = source[start..parser.token_end].to_owned();
            parser.expect("===")?;
            let expected_start = parser.offset();
            let want = parser.expression(0)?;
            let expected = source[expected_start..parser.token_end].to_owned();
            parser.expect(")")?;
            parser.expect(";")?;
            if doc_tests {
                continue;
            }
            output.tests.push(TestCase {
                line,
                expr,
                want: expected,
                calls: std::mem::take(&mut parser.calls),
            });
            // Both sides can be a list, a view of one or a value inside another.
            comparisons.push((parser.stored(got), parser.stored(want)));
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
    parser.source = source;
    parser.rest = "";
    // A project map can index a library on its own. A file that only
    // imports another file's exports is not itself a library.
    let entry_end = layout.files.get(1).map_or(usize::MAX, |u| u.line);
    let library = layout.map
        && (output
            .declarations
            .iter()
            .any(|d| d.exported && d.line < entry_end)
            || output
                .records
                .iter()
                .any(|r| r.exported && r.line < entry_end)
            || output
                .enums
                .iter()
                .any(|e| e.exported && e.line < entry_end))
        && output.routes.is_empty()
        && output.tests.is_empty()
        && output.declarations.iter().all(|d| d.pure);
    if !parser.saw_main && !library {
        if let Some(entry) = layout.files.first() {
            parser.rest = &source[entry.end..];
        }
        return parser.error_with_hint(
            "missing entry point: function main(): void { ... }",
            Hint::Main,
        );
    }
    // Calls are checked after discovery to cover forward declarations. This
    // applies to every value-returning helper and to test expressions.
    for (callee, offset) in &parser.helper_refs {
        if parser.void_helpers.contains(callee.as_str()) {
            parser.rest = &source[*offset..];
            return parser.error(format!(
                "call `{callee}(...)` as a standalone statement in a void function"
            ));
        }
    }
    for (name, offset) in parser.helper_refs.iter().chain(&parser.void_calls) {
        if parser.declared.contains(name.as_str()) {
            continue;
        }
        // Guidance for unresolved calls only. The built-in table and checked
        // local declarations determine what can run, never these spellings.
        let host = match name.as_str() {
            "fetch" | "http.get" | "http.post" => Some(Hint::Network),
            "db.query" | "sql.query" | "db.execute" => Some(Hint::Database),
            "exec" | "system" | "shell.exec" | "process.exec" => Some(Hint::Process),
            _ => None,
        };
        if let Some(hint) = host {
            parser.rest = &source[*offset..];
            return parser.error_with_hint(format!("unknown function `{name}`"), hint);
        }
        let tip = match name.as_str() {
            "print" => "use console.log(value)",
            "len" => "use items.length",
            "json.encode" => "use JSON.stringify(value)",
            "json.decode" => "use const items: string[] = JSON.parse(text);",
            _ if name.starts_with("text.") => "call a method on the string, such as name.trim()",
            _ if name.starts_with("math.") => "use Math, as in Math.min(x, y)",
            _ if output.records.iter().any(|r| r.name == *name) => {
                "give each field a value in an object literal, as in { price: 4 }"
            }
            _ => continue,
        };
        parser.rest = &source[*offset..];
        return parser.error(format!("unknown function `{name}`. {tip}"));
    }
    // Records and library calls that build text need owned strings throughout
    // the file. Reuse that second pass to check forward record references.
    parser.uses.json |= parser.encodes_json;
    output.extended = parser.uses.extended();
    output.has_mutation |= parser.mutates;
    if !owned
        && (parser.needs_text
            || parser.has_addition && parser.has_strings
            || !output.records.is_empty())
    {
        return generate_with_text(
            source,
            mode,
            probe,
            doc_tests,
            Some(Known {
                records: &output.records,
                enums: &output.enums,
                signatures: &parser.discovered_signatures,
                features: parser.uses,
            }),
            replacement,
            layout,
        );
    }
    if layout.files.len() > 1 {
        parser.check_imports(layout.files, &output)?;
        output.files = layout
            .files
            .iter()
            .map(|u| (u.line, u.path.clone()))
            .collect();
    }
    parser.check_exports(&output.exports)?;
    if parser.conversions {
        output.runtime(include_str!("conversions.rs.template"));
    }
    if parser.last_slice.is_some() {
        output.runtime(include_str!("slice.rs.template"));
    }
    if parser.builtins {
        // Forward checked built-in failures only in CLI programs. Web hosts and
        // test reports keep the original helper location.
        let caller = if mode == Mode::Program {
            "#[track_caller]"
        } else {
            ""
        };
        let builtins = include_str!("builtins.rs.template");
        output.runtime(&builtins.replace("// __BLASTO_CLI_CALLER__", caller));
        if parser.encodes_json {
            for record in parser.record_types {
                let start = output.lines.len();
                record.emit_json(&mut output);
                if record.exported {
                    output.export_part(&record.name, start);
                }
            }
            for choice in parser.enum_types {
                let start = output.lines.len();
                choice.emit_json(&mut output);
                if choice.exported {
                    output.export_part(&choice.name, start);
                }
            }
        }
    }
    if output.reads_stdin && matches!(mode, Mode::Program | Mode::Documentation) {
        for line in include_str!("stdin.rs.template").lines() {
            output.emit(1, line);
        }
    }
    if parser.decodes_json {
        output.runtime(include_str!("decode.rs.template"));
        for record in parser.record_types {
            let start = output.lines.len();
            record.emit_decoder(&mut output);
            if record.exported {
                output.export_part(&record.name, start);
            }
        }
        for choice in parser.enum_types {
            let start = output.lines.len();
            choice.emit_decoder(&mut output);
            if choice.exported {
                output.export_part(&choice.name, start);
            }
        }
    }
    output.handles_failure = parser.handles_failure;
    output.has_loops |= parser.template_loops;
    output.uses_loop_budget = output.has_loops || parser.last_slice.is_some();
    if owned
        || parser.list_items > 0
        || parser.list_ops
        || output.has_mutation
        || output.has_list_params
    {
        output.runtime(include_str!("lists.rs.template"));
    }
    parser.emit_types(&mut output);
    output.interop.block_at = parser.rust_at;
    output.interop.blocks = parser.rust_blocks.clone();
    if parser.rust_at.is_some() {
        // Counting the size of a float also checks that it is finite.
        let check = if parser.uses.float {
            "value.blasto_bytes(); "
        } else {
            ""
        };
        output.runtime(&format!(
            "fn blasto_rust_value<T: BlastoItem>(value: T) -> T {{ {check}value }}"
        ));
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
            if run_tests && output.uses_loop_budget {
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
    if output.uses_loop_budget {
        output.parallel_at = parser.parallel_at;
        output.runtime(if output.parallel_at.is_some() {
            include_str!("parallel.rs.template")
        } else {
            include_str!("loop_budget.rs.template")
        });
        output.runtime(include_str!("ranges.rs.template"));
    }
    output.install_operator_hook(!parser.std_at.is_empty(), parser.rust_calls);
    // Keep this last. A host swaps the end of the file for its own transport.
    parser.emit_std(&mut output);
    if mode == Mode::Edits {
        output.edits = parser.edits;
    }
    output.source_lines = source.lines().map(String::from).collect();
    Ok(output)
}

fn doc_directive(comment: &str) -> Option<&str> {
    comment.trim().strip_prefix("/// test(")?.strip_suffix(");")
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
    let got = parser.primary(0).ok()?;
    let expr = &text[..parser.token_end];
    if !crate::generation::direct_call(expr, name) {
        return None;
    }
    parser.expect("===").ok()?;
    let expected = parser.rest;
    let want = parser.primary(0).ok()?;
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
    matches!(ty, "str" | "bool" | "string" | "boolean" | "float") || INTEGERS.contains(&ty)
}

struct Parameter<'a> {
    name: &'a str,
    line: usize,
    // For a list, this is its item type, which can be a list too.
    ty: Cow<'a, str>,
    list: bool,
}

impl Parameter<'_> {
    fn label(&self) -> String {
        if self.list {
            format!("{}[]", public_type(&self.ty))
        } else {
            public_type(&self.ty).into_owned()
        }
    }

    fn record(&self) -> bool {
        !self.list && types::is_borrowed(&self.ty)
    }

    fn rust(&self, owned: bool) -> String {
        let ty = rust_type(&self.ty, owned);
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
        "function"
            | "interface"
            | "const"
            | "let"
            | "main"
            | "void"
            | "true"
            | "false"
            | "if"
            | "else"
            | "return"
            | "while"
            | "for"
            | "break"
            | "continue"
            | "undefined"
            | "null"
            | "this"
            | "console"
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
    // End of the most recent slice call, including surrounding parentheses.
    last_slice: Option<usize>,
    // An inline list normally yields a view. A conditional containing a slice
    // needs the owner when this list covers the entire selected branch.
    temporary_list: Option<(std::ops::Range<usize>, String)>,
    conversions: bool,
    numeric_only: bool,
    encodes_json: bool,
    decodes_json: bool,
    handles_failure: bool,
    template_loops: bool,
    parallel_at: Option<(usize, usize)>,
    std_modules: Vec<&'static crate::stdlib::Module>,
    // The first call to each of those modules, in the same order.
    std_at: Vec<(usize, usize)>,
    // The latest call to an imported module, before its failure is required.
    std_result: Option<String>,
    // The last guarded read was such a call and carries a reason on failure.
    std_guard: bool,
    // The first Rust block, for target diagnostics.
    rust_at: Option<(usize, usize)>,
    // Every inline Rust block, so a Worker build can inspect the body.
    rust_blocks: Vec<crate::interop::InlineRust>,
    // Whether the program calls a function from an imported crate.
    rust_calls: bool,
    record_types: &'a [Record],
    enum_types: &'a [Enum],
    uses: Features,
    // Names that hold an array anywhere in the program. The first pass uses
    // them to notice an array that goes inside another value.
    list_names: std::collections::HashSet<&'a str>,
    // Where a literal starts and the type it should have.
    hint: Option<(usize, String)>,
    type_depth: usize,
    in_interface: bool,
    // An expression changed a collection, as in `if (seen.delete(name))`.
    mutates: bool,
    // Type parameters of the current helper or interface. Those in the second
    // list also serve as a Map key or a Set value.
    type_params: Vec<&'a str>,
    key_params: Vec<&'a str>,
    in_signature: bool,
    discovered_signatures: Signatures,
    signatures: Option<&'a Signatures>,
    visible_records: Vec<&'a Record>,
    owned: bool,
    needs_text: bool,
    has_addition: bool,
    has_strings: bool,
    saw_main: bool,
    cli_function: Option<usize>,
    collect_edits: bool,
    edits: Vec<Edit>,
    calls: Vec<String>,
    helper_refs: Vec<(String, usize)>,
    export_types: Option<Vec<(String, usize)>>,
    unit: Option<&'a crate::modules::Unit>,
    type_refs: Vec<(String, usize)>,
    void_calls: Vec<(String, usize)>,
    void_helpers: std::collections::HashSet<&'a str>,
    declared: std::collections::HashSet<&'a str>,
    // Dotted calls can mean either a namespace or an operation on a local.
    // Each block restores this stack after its body, including early returns.
    bindings: Vec<&'a str>,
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
            last_slice: None,
            temporary_list: None,
            conversions: false,
            numeric_only: mode == Mode::Replacement,
            encodes_json: false,
            decodes_json: false,
            handles_failure: false,
            template_loops: false,
            parallel_at: None,
            std_modules: Vec::new(),
            std_at: Vec::new(),
            std_result: None,
            std_guard: false,
            rust_at: None,
            rust_blocks: Vec::new(),
            rust_calls: false,
            record_types: &[],
            enum_types: &[],
            uses: Features::default(),
            list_names: Default::default(),
            hint: None,
            type_depth: 0,
            in_interface: false,
            mutates: false,
            type_params: Vec::new(),
            key_params: Vec::new(),
            in_signature: false,
            discovered_signatures: HashMap::new(),
            signatures: None,
            visible_records: Vec::new(),
            owned: false,
            needs_text: false,
            has_addition: false,
            has_strings: false,
            saw_main: false,
            cli_function: None,
            collect_edits: false,
            edits: Vec::new(),
            calls: Vec::new(),
            helper_refs: Vec::new(),
            export_types: None,
            unit: None,
            type_refs: Vec::new(),
            void_calls: Vec::new(),
            void_helpers: Default::default(),
            declared: Default::default(),
            bindings: Vec::new(),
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
        let (line, column) = self.location(self.offset());
        Err(Diagnostic {
            line,
            column,
            message: message.into(),
            hint,
        })
    }

    fn location(&self, offset: usize) -> (usize, usize) {
        let line = self.newlines.partition_point(|&newline| newline < offset) + 1;
        let start = if line == 1 {
            0
        } else {
            self.newlines[line - 2] + 1
        };
        (line, self.source[start..offset].chars().count() + 1)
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
            "const",
            "let",
            "return",
            "console.log",
            "fail",
            "if",
            "for",
            "while",
            "break",
            "continue",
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
                "{" | "}" => Hint::Brace,
                "===" if self.rest.starts_with('=') && !self.rest.starts_with("=>") => {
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

    fn doc_lines(&self, start: usize, line: usize) -> Vec<&'a str> {
        if line == 1 {
            return Vec::new();
        }
        let line_start = self.newlines[line - 2] + 1;
        // A second declaration on the same line must not inherit the first one's docs.
        if !self.source[line_start..start].trim().is_empty() {
            return Vec::new();
        }
        let mut comments: Vec<_> = self.source[self.unit.map_or(0, |u| u.start)..line_start]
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
        self.expect("(")?;
        let Some((path, rest)) = self.rest.strip_prefix('"').and_then(|s| s.split_once('"')) else {
            return self.error("expected a quoted route path");
        };
        if !crate::web::valid_path(path) {
            return self.error("expected a literal route such as / or /price");
        }
        self.rest = rest;
        self.skip();
        let mut route = Route::new(path);
        if self.take(",") {
            self.expect("\"")?;
            route.field = self.ident()?.to_owned();
            self.expect("\"")?;
        }
        if self.take(",") {
            let name = self.name()?;
            let (mut min, mut max) = (None, None);
            loop {
                let operator = self.rest;
                let slot = if self.take(">=") {
                    &mut min
                } else if self.take("<=") {
                    &mut max
                } else {
                    return self.error("use >= or <= for a GET bound");
                };
                if slot.is_some() {
                    self.rest = operator;
                    return self
                        .error("use at most one minimum and one maximum for a GET parameter");
                }
                let start = self.rest;
                let digits = self.consume_while(|c| c.is_ascii_digit());
                let Ok(limit) = digits.parse::<u32>() else {
                    self.rest = start;
                    return self.error("expected an unsigned GET bound");
                };
                *slot = Some(limit);
                if !self.take("&&") {
                    break;
                }
                let start = self.rest;
                if self.name()? != name {
                    self.rest = start;
                    return self.error("both GET bounds must name the same parameter");
                }
            }
            route.bound = Some(crate::web::Bound {
                name: name.into(),
                min: min.unwrap_or(0),
                max,
            });
        }
        self.expect(")")?;
        Ok(route)
    }

    fn function(&mut self, output: &mut Translation, replacement: Option<&str>) -> Parsed<()> {
        if self.mode == Mode::Server
            && matches!(
                self.rest.split(|c| !ident_char(c)).next(),
                Some("import" | "use" | "extern")
            )
        {
            return self.error("Use import { name } from \"./file.blasto\"; or import { name } from \"pkg:owner/repo@v1\"; to share a calculation. Keep native libraries in the host application.");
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
        let annotation = self.rest;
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
        let exported = self.take("export");
        let first_call = self.helper_refs.len();
        let first_line = output.lines.len();
        self.export_types = exported.then(Vec::new);
        let start = self.offset();
        self.expect("function")?;
        if exported && self.at_word("main") {
            return self.error("main cannot be exported. Export a helper that returns a value");
        }
        if self.in_library() && self.at_word("main") {
            return self.error("only the entry file can define main");
        }
        let name_start = self.rest;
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
        if let Some((module, _)) = self.std_function(name) {
            self.rest = name_start;
            return self.error_with_hint(
                format!("`{name}` is already imported from `{module:?}`"),
                Hint::ImportConflict,
            );
        }
        let first = name.split('.').next().unwrap_or(name);
        if let Some(import) = self.rust_import(first) {
            let path = &import.path;
            self.rest = name_start;
            return self.error_with_hint(
                format!("`{first}` is already imported from `{path}`"),
                Hint::ImportConflict,
            );
        }
        if !self.declared.insert(name) {
            return self.error(format!("duplicate function `{name}`"));
        }
        if self.record_types.iter().any(|record| record.name == name) {
            return self.error(format!("`{name}` already names an interface"));
        }
        let variant = |(prefix, member): (&str, &str)| {
            let choice = self.known_enum(prefix);
            choice.is_some_and(|e| e.variants.iter().any(|v| v.name == member))
        };
        if self.known_enum(name).is_some() || name.split_once('.').is_some_and(variant) {
            return self.error(format!("`{name}` already names an enum or its variant"));
        }
        let generic = self.rest;
        self.type_parameters()?;
        if !self.type_params.is_empty() && (main || route.is_some()) {
            self.rest = generic;
            return self.error("only a helper or an interface can have type parameters");
        }
        self.in_signature = true;
        self.expect("(")?;
        let internal = !main && route.is_none();
        let place = if internal { Place::Value } else { Place::Input };
        let mut params = Vec::new();
        let mut stdin = None;
        let mut names = std::collections::HashSet::new();
        if !self.take(")") {
            loop {
                let param_line = self.line();
                let from_stdin = self.at_word("@stdin") && self.take("@stdin");
                if from_stdin && (!main || route.is_some() || stdin.is_some()) {
                    return self.error("use @stdin once on a string parameter of main");
                }
                let param = self.name()?;
                if !names.insert(param) {
                    return self.error("duplicate parameter name");
                }
                self.expect(":")?;
                let ty = self.ty(place)?;
                let bracket = self.rest;
                let (ty, list) = self.array_of(ty)?;
                if list {
                    if !internal {
                        self.rest = bracket;
                        return self.error(
                            "only a helper can take an array. Use a single value for main or @GET",
                        );
                    }
                    self.list_names.insert(param);
                    self.needs_text |= ty == "str";
                    output.has_list_params = true;
                }
                if from_stdin {
                    if ty != "str" {
                        return self.error("@stdin reads text. Use @stdin saved: string");
                    }
                    stdin = Some((param, param_line));
                    output.reads_stdin = true;
                    self.needs_text = true;
                }
                if let Some(route) = &mut route {
                    if let Err(message) = route.add_param(param, &ty) {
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
                if self.take(")") {
                    break;
                }
            }
        }
        if !self.take(":") {
            return self
                .error_with_hint("expected `:` and a result type after `)`", Hint::ResultType);
        }
        if self.rest.starts_with('{') || self.rest.is_empty() {
            return self.error_with_hint("expected a result type after `:`", Hint::ResultType);
        }
        if exported && self.at_word("void") {
            return self.error("an exported function must return a value. Keep printing and other actions in a private void function");
        }
        if self.in_library() && self.at_word("void") {
            return self.error("library functions must return a value");
        }
        let void = self.take("void");
        let (result, pure) = if main {
            if !void {
                return self.error("main must return void. Use function main(): void { ... }");
            }
            if matches!(self.mode, Mode::Tests { .. } | Mode::Server | Mode::Browser) {
                output.emit(line, "fn blasto_original_main() {");
            } else {
                output.emit(line, "fn main() {");
                output.main_start = output.rust.len() - 1;
            }
            if !params.is_empty() {
                output.emit(
                    line,
                    "    let mut blasto_args = std::env::args_os().skip(1);",
                );
                for p in &params {
                    let (param, ty, origin) = (p.name, p.ty.as_ref(), p.line);
                    if stdin == Some((param, origin)) {
                        continue;
                    }
                    let parse = if ty == "str" {
                        String::new()
                    } else if ty == "float" {
                        ".and_then(|s| blasto_parse_float(&s))".to_owned()
                    } else {
                        format!(".and_then(|s| s.parse::<{ty}>().ok())")
                    };
                    let label = public_type(ty);
                    output.emit(origin, &format!(
                        r#"    let v_{param} = blasto_args.next().and_then(|s| s.into_string().ok()){parse}.unwrap_or_else(|| {{ eprintln!("expected argument {param}: {label}"); std::process::exit(2) }});"#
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
            let ty = if void {
                self.void_helpers.insert(name);
                "void".into()
            } else {
                self.ty(place)?
            };
            if self.rest.starts_with('[') {
                return self
                    .error("a helper can take an array as input but cannot return an array");
            }
            let pure = !void;
            let unused = self.type_params.iter().find(|name| {
                let used = |ty: &str| {
                    ty.split(|c| c != '$' && !ident_char(c))
                        .any(|word| word.strip_prefix('$') == Some(name))
                };
                !used(&ty) && !params.iter().any(|p| used(&p.ty))
            });
            if let Some(unused) = unused {
                let message =
                    format!("use type parameter `{unused}` in a parameter or in the result");
                self.rest = generic;
                return self.error(message);
            }
            // Named callbacks and edit recovery must see forward declarations too.
            if !self.owned {
                self.discovered_signatures.insert(
                    name.to_owned(),
                    HelperSignature {
                        borrow: params.iter().map(Parameter::record).collect(),
                        lists: params.iter().map(|p| p.list).collect(),
                        open: params
                            .iter()
                            .map(|p| !p.list && p.ty.starts_with('$'))
                            .collect(),
                        returns_boolean: ty == "bool",
                        type_params: self.type_params.len(),
                        returns_collection: types::is_collection(&ty),
                    },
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
            let parameters = self.rust_parameters(true);
            let allow = if parameters.is_empty() {
                ""
            } else {
                "#[allow(non_camel_case_types)] "
            };
            output.emit(
                line,
                &format!(
                    "{allow}fn {}{lifetime}{parameters}({args}) -> {} {{",
                    rust_helper(name),
                    rust_type(&ty, self.owned)
                ),
            );
            if matches!(self.mode, Mode::Tests { coverage: true }) {
                // Indices match helper declaration order, including forward calls.
                let index = output.functions.len();
                output.emit(line, &format!("    BLASTO_CALLS[{index}].fetch_add(1, std::sync::atomic::Ordering::Relaxed);"));
            }
            (Some(ty), pure)
        };
        self.in_signature = false;
        let result = result.as_deref();
        if let Some(route) = &mut route {
            if !pure {
                return self.error("@GET needs a function that returns a value");
            }
            if let Err(message) = route.finish(name, result.expect("pure helper"), line) {
                self.rest = annotation;
                return self.error(message);
            }
            output
                .route_locations
                .push(self.location(self.source.len() - annotation.len()));
            output.routes.push(route.clone());
        }
        let signature = &self.source[start..self.token_end];
        let body_start = self.offset();
        self.expect("{")?;
        if self.mode == Mode::Program {
            self.cli_function = Some(if main { 0 } else { output.functions.len() + 1 });
        }
        self.bindings.extend(params.iter().map(|param| param.name));
        let returned = self.function_statements(output, result.unwrap_or("void"), &names)?;
        if result.is_some() {
            let mut body = self.offset()..self.offset();
            let line = self.line();
            let rust_line = output.lines.len() + 1;
            if !void && !returned {
                if self.collect_edits
                    && internal
                    && !name.contains('.')
                    && !self.at_word("return")
                    && self.suggest_final_result(start)
                {
                    // Never emit recovered source. Only a checked copy may run.
                } else {
                    self.expect("return")?;
                    let result_start = self.offset();
                    self.numeric_only = replacement == Some(name);
                    let value = if !self.numeric_only && self.take("{") {
                        self.object_literal(0, result)?
                    } else {
                        self.expression(0)?
                    };
                    self.numeric_only = false;
                    body = result_start..self.token_end;
                    self.expect(";")?;
                    let value = self.returned_value(result.unwrap_or("void"), value);
                    output.emit(line, &format!("    {value}"));
                }
            }
            output.functions.push(Function {
                name: name.to_owned(),
                signature: signature.to_owned(),
                body,
                rust_line,
                line,
                pure,
            });
        }
        self.cli_function = None;
        self.bindings.clear();
        output.emit(self.line(), "}");
        self.expect("}")?;
        if let Some(mut dependencies) = self.export_types.take() {
            dependencies.extend_from_slice(&self.helper_refs[first_call..]);
            output.export(name, first_line, dependencies);
        }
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
            let ty = public_type(result.unwrap_or("void"));
            let parameters = if self.type_params.is_empty() {
                String::new()
            } else {
                format!("<{}>", self.type_params.join(", "))
            };
            let signature = format!("function {name}{parameters}({doc_args}): {ty}");
            output.declarations.push(Declaration {
                exported,
                generated: first_line..output.lines.len(),
                first_call: self
                    .helper_refs
                    .get(first_call)
                    .filter(|_| route.is_some() && !exported)
                    .map(|(callee, offset)| {
                        let (line, column) = self.location(*offset);
                        (callee.clone(), line, column)
                    }),
                name: name.to_owned(),
                signature,
                parameter_types: params.iter().map(Parameter::label).collect(),
                result_type: result.map(|ty| public_type(ty).into_owned()),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_cli_entry_point_can_read_standard_input() {
        let source = "function main(@stdin text: string): void { console.log(text); }";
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
        let ordinary =
            translate("function main(text: string): void { console.log(text); }").unwrap();
        assert!(!ordinary.reads_stdin);
        assert!(!ordinary.rust.contains("blasto_read_stdin"));
    }

    #[test]
    fn template_loops_follow_the_same_repair_rules_as_other_loops() {
        let code = translate(include_str!("../examples/shops.blasto")).unwrap();
        assert!(code.has_loops && code.owned_text);
        assert!(validate_replacement(r#"html.template("{{ value }}")"#).is_err());
        let plain =
            translate(r#"function main(): void { console.log("{% for x in y %}"); }"#).unwrap();
        assert!(!plain.has_loops && !plain.owned_text);
    }

    #[test]
    fn loops_are_statements_and_keep_the_final_expression_separate() {
        let source = concat!(
            "function sum(n:u32): u32 {\n",
            "    let s = 0;\n",
            "    for (let i = 0; i < n; i++) {\n",
            "        s = s + i;\n",
            "    }\n",
            "    return s; // answer\n}\nfunction main(): void {}",
        );
        let code = translate(source).unwrap();
        let helper = &code.functions[0];
        assert!(code.has_loops && code.has_mutation && helper.pure);
        assert_eq!(&source[helper.body.clone()], "s");
        assert_eq!(helper.line, 6);
        assert_eq!(code.lines[helper.rust_line - 1], 6);
        // The counter increment and the binary addition each start a fresh generated line.
        assert_eq!(&code.lines[2..11], [1, 2, 3, 3, 4, 4, 5, 6, 7]);
        assert_eq!(code.lines.len(), code.rust.lines().count());
        for edit in [
            "for (let i = 0; i < 1; i++) {}",
            "for (let i = 0; i <= 1; i++) {}",
            "let s = 0; s",
            "s = 1",
            "s; s = 1; s",
        ] {
            assert!(validate_replacement(edit).is_err(), "{edit}");
        }
    }

    #[test]
    fn branch_statements_keep_the_final_expression_and_calls_separate() {
        let source = r#"function count(ready:boolean): u32 {
    let total = 0;
    if (open(ready)) {
        if (ready) { total = first(); }
    } else if (later()) {
        const extra = second();
        total = extra;
    } else {}
    return (ready ? total : last()) + 1;
}
function main(): void { if (true) { console.log(count(true)); } }"#;
        let program = translate_docs(source).unwrap();
        let helper = &program.functions[0];
        assert!(program.has_mutation && !program.has_loops);
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert_eq!(program.lines[helper.rust_line - 1], 9);
        assert_eq!(&source[helper.body.clone()], "(ready ? total : last()) + 1");
        assert_eq!(
            program.declarations[0].calls,
            ["open", "first", "later", "second", "last"]
        );
        assert!(validate_replacement("if (true) { total = 1; }").is_err());
    }

    #[test]
    fn if_statements_require_conditions_and_limit_nested_or_chained_conditions() {
        for bad in [
            "if true console.log(1);",
            "if (true) {} else else console.log(2);",
            "(true ? 1 : 2)",
            "if (true) {} else {} else {}",
            "if (true) { console.log(1) console.log(2); }",
            "if (true) {};",
        ] {
            assert!(
                translate(&format!("function main(): void {{ {bad} }}")).is_err(),
                "{bad}"
            );
        }
        for levels in [32, 33] {
            for body in [
                format!("{}{}", "if (true) {".repeat(levels), "}".repeat(levels)),
                format!(
                    "{}if (true) {{}} else {{}}",
                    "if (false) {} else ".repeat(levels - 1)
                ),
            ] {
                let source = format!("function main(): void {{ {body} }}");
                assert_eq!(translate(&source).is_ok(), levels == 32, "{body}");
                let helper =
                    format!("function f(): u8 {{ {body} return 1; }} function main(): void {{}}");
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
            ("if (true) { return 1; }", 3, "expected `return`"),
            (
                "return (true ? 1 : ?body);",
                2,
                "unresolved expression hole",
            ),
            ("if (true) { const n = 1 } 0", 2, "expected `;`"),
            (
                "if (true) { break; } 0",
                2,
                "break is only allowed inside a loop",
            ),
        ] {
            let source = format!("function value(): u8 {{\n{body}\n}} function main(): void {{}}");
            let error = translate(&source).unwrap_err();
            assert_eq!(error.message, message, "{body}");
            assert_eq!(error.line, line, "{body}");
        }
    }

    #[test]
    fn reject_malformed_or_excessively_nested_loops() {
        for body in [
            "for (let i = 0; i < ; i++) {}",
            "for (let i = ; i < 5; i++) {}",
            "for (let i = 1; i <= ; i++) {}",
            "for (let i = ; i <= 3; i++) {}",
            "for (let i = 1; i <  =3; i++) {}",
            "for (let i = 1; i <= 2..3; i++) {}",
            "for (let i = 1; i < 2..3; i++) {}",
            "for (let i = 1; i < 2; i++) { i }",
            "for (let i = 1; i < 2; i++) { console.log(i); }",
            "for (let i = 1; i < 2; i++) { const n=2 }",
            "let n = 1; n = 2",
            "let n = 1; n += ;",
        ] {
            let source =
                format!("function f(): u32 {{ {body} return 1; }} function main(): void{{}}");
            assert!(translate(&source).is_err(), "{body}");
        }
        for levels in [16, 17] {
            let source = format!(
                "function main(): void{{{}{}}}",
                "for (let i = 0; i < 1; i++) {".repeat(levels),
                "}".repeat(levels)
            );
            assert_eq!(translate(&source).is_ok(), levels == 16);
        }
    }

    #[test]
    fn loop_word_prefixes_and_ordinary_programs_have_no_budget() {
        let source = "function format(input:u32): boolean { const mutable = 2; return input === mutable; } function main(): void{console.log(format(2));}";
        let code = translate(source).unwrap();
        assert!(!code.has_loops && !code.has_mutation);
        assert!(!code.rust.contains("BLASTO_REMAINING"));
    }

    #[test]
    fn coverage_instruments_only_requested_test_builds() {
        let source = "function f(): u8 {return 1;} test(f() === 1); function main(): void { console.log(f()); }";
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
            "// test\r\nfunction area(a:u64,b:u64): u64 {\n  return a * b;\n}\n\nfunction main(): void {\n  const n = area(2,\n    3); console.log(n);\n}"
        ).unwrap();
        // The product gets a separate panic site on the same source line.
        let (body, hook) = program.lines.split_at(10);
        assert_eq!(body, [1, 1, 2, 3, 3, 4, 6, 7, 8, 9]);
        assert!(hook.iter().all(|&line| line == 1));
        assert!(program.rust.contains("    (5, 1, 3, 12),"));
        assert_eq!(program.lines.len(), program.rust.lines().count());
        assert!(program.rust.contains("let v_n = f_area(2, 3);"));
    }

    #[test]
    fn strings_stay_literal_and_do_not_break_line_mapping() {
        let program = translate(
            r#"function main(): void{ console.log("{}\n\"); panic!(\"oops\");// Ω \\"); }"#,
        )
        .unwrap();
        assert!(program
            .rust
            .contains(r#"println!("{}", "{}\n\"); panic!(\"oops\");// Ω \\");"#));
        assert_eq!(program.rust.lines().count(), program.lines.len());
    }

    #[test]
    fn identifiers_are_scoped_and_keywords_are_whole_words() {
        let program = translate(
            "function mainly(unsafe:string): string { return unsafe; } function main(): void{ const letdown = mainly(\"yes\"); console.log(letdown); }"
        ).unwrap();
        assert!(program.rust.contains("fn f_mainly<'s>(v_unsafe: &'s str)"));
        assert!(program.rust.contains("v_letdown"));
    }

    #[test]
    fn qualified_helpers_keep_exact_names_and_body_ranges() {
        let source = concat!(
            "// Café\n",
            "/// test(cart.total(1) === 5);\n",
            "function cart.total(n:u32): u32 { return len.price() * n; }\n",
            "function len.price(): u32 { return 5; }\n",
            "test(cart.total(1) === len.price());\n",
            "function main(): void { console.log(cart.total(2)); }",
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
        let wrong = source.replace("/// test(cart.total", "/// test(invoice.total");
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
            assert!(translate(&format!(
                "function {name}(): u8 {{return 1;}} function main(): void{{}}"
            ))
            .is_err());
            assert!(
                translate(&format!("function main(): void{{console.log({name}());}}")).is_err()
            );
        }
        let error =
            translate("function main(): void { console.log(Math.missing()); }").unwrap_err();
        assert_eq!(error.message, "unknown library function `Math.missing`");
        let code = translate(
            "function text(): u32 { return 1; } function cart.len(): u32 { return 2; } function main(): void{console.log([text(), cart.len()].length);}",
        )
        .unwrap();
        assert!(code.rust.contains("blasto_length"));
        assert!(code.rust.contains("f_text(), ns_4_cart_len()"));
    }

    #[test]
    fn booleans_and_branches_preserve_types_and_source_spans() {
        let source = include_str!("../examples/eligibility.blasto");
        let output = translate_docs(source).unwrap();
        assert_eq!(
            output.declarations[0].signature,
            "function eligible(age: u8): boolean"
        );
        assert_eq!(
            output.declarations[1].signature,
            "function admission(allowed: boolean): string"
        );
        assert_eq!(&source[output.functions[0].body.clone()], "age >= 18");
        assert_eq!(
            &source[output.functions[1].body.clone()],
            r#"allowed ? "Admit" : "Age restriction""#
        );
        assert_eq!(output.tests[1].expr, "eligible(18)");
        assert_eq!(output.lines.len(), output.rust.lines().count());
        assert!(output.rust.contains("fn f_eligible(v_age: u8) -> bool"));
    }

    #[test]
    fn only_exact_attached_doc_examples_can_call_their_helper() {
        let source = r#"/// test(detached() === 1);
// A break
///test wrong() == 0
///  test wrong() == 0
/// See test other() == 1
/// test(echo("== //", -2, true) === "== //");
function echo(text:string,n:i8,flag:boolean): string {return text;}
function main(): void{}"#;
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
            "other(1) === 1",
            "f(other(1)) === 1",
            "f(1) === f(1)",
            "f(1) === 1 + 1",
            "f(1 + 0) === 1",
            "f(1) === 1; test(f(2) === 2);",
            "f(1) === 1 // tail",
            "f(1) === 1; function injected(): u8 { return 2; }",
            "f(\"\u{202e}\") === 1",
            "f(1)",
        ] {
            let src = format!("// title\n  /// test({bad});\nfunction f(n:u8): u8{{return n;}} function main(): void{{}}");
            let err = translate_doc_tests(&src, false).unwrap_err();
            assert_eq!((err.line, err.column), (2, 3), "{bad}");
            assert!(translate(&src).is_ok());
        }
        assert!(
            translate_doc_tests("/// test(main() === 1);\nfunction main(): void{}", false).is_err()
        );
    }

    #[test]
    fn test_separator_does_not_consume_nested_comparisons() {
        let source = concat!(
            "test(2 + 3 * 4 < 20 === true);\n",
            "test((2 === 3) === false);\n",
            "test((4 === 4 ? 2 : 3) === 2);\n",
            "test(true === (1 === 1));\n",
            "test(1 === true ? 1 : 2);\n",
            "test(false === 1 === 2);\n",
            "function main(): void {}",
        );
        let harness = translate_tests(source).unwrap();
        assert_eq!(harness.tests[4].want, "true ? 1 : 2");
        assert_eq!(harness.tests[5].want, "1 === 2");
        assert_eq!(harness.tests[0].expr, "2 + 3 * 4 < 20");
        assert_eq!(harness.tests[1].expr, "(2 === 3)");
        assert_eq!(harness.tests[2].expr, "(4 === 4 ? 2 : 3)");
        assert!(harness
            .rust
            .contains("blasto_report(0, (2 + 3 * 4 < 20), true);"));
        assert!(harness
            .rust
            .contains("blasto_report(2, ((if (4 == 4) { 2 } else { 3 })), 2);"));
    }

    #[test]
    fn comparisons_are_non_associative_and_conditionals_are_expressions() {
        for op in ["===", "!==", "<=", ">=", "<", ">"] {
            let source =
                format!("function main(): void{{const iffy = 1{op}2; console.log(iffy);}}");
            let program = translate(&source).unwrap();
            let rust_op = match op {
                "===" => "==",
                "!==" => "!=",
                _ => op,
            };
            assert!(program.rust.contains(&format!("(1 {rust_op} 2)")));
            let chained = format!("function main(): void{{console.log(1{op}2{op}3);}}");
            assert!(translate(&chained).is_err());
        }
        for expr in [
            "if (true) { 1 }",
            "if (true) {} else { 2 }",
            "if (false) { 1; } else { 2 }",
            "if (true) { 1 } else 2",
            "!",
            "false &&",
            "true ||",
            "true & false",
            "true | false",
            "true &&& false",
            "true || || false",
        ] {
            assert!(
                translate(&format!("function main(): void{{console.log({expr});}}")).is_err(),
                "{expr}"
            );
        }
        for word in ["return", "true", "false", "if", "else"] {
            assert!(translate(&format!("function main(): void{{const {word} = 1;}}")).is_err());
        }
    }

    #[test]
    fn tests_keep_source_order_and_run_separately_from_main() {
        let source = r#"test(blasto_report(2) + 1  // keep outside expr
            === 1 + 2);
            function main(): void { console.log("not a test"); }
            test("a\tb" === "c\nd");
            function blasto_report(test: u8): u8 { return test; }"#;
        let ordinary = translate(source).unwrap();
        let harness = translate_tests(source).unwrap();
        assert_eq!(ordinary.tests, harness.tests);
        assert_eq!(ordinary.functions, harness.functions);
        assert_eq!(ordinary.tests.len(), 2);
        assert_eq!(ordinary.tests[0].line, 1);
        assert_eq!(ordinary.tests[0].expr, "blasto_report(2) + 1");
        assert_eq!(ordinary.tests[1].line, 4);
        assert_eq!(ordinary.tests[1].expr, r#""a\tb""#);
        assert!(ordinary.functions[0].pure);
        assert!(ordinary
            .rust
            .contains("let _ = (blasto_add(f_blasto_report(2), 1)) == (blasto_add(1, 2));"));
        assert!(!ordinary.rust.contains("fn blasto_report"));
        assert!(harness.rust.contains("fn blasto_original_main() {"));
        let (_, body) = harness.rust.split_once("fn main() {").unwrap();
        assert_eq!(body, "\n    blasto_report(0, blasto_add(f_blasto_report(2), 1), blasto_add(1, 2));\n    blasto_report(1, String::from(\"a\\tb\"), String::from(\"c\\nd\"));\n}\n");
        for program in [ordinary, harness] {
            assert_eq!(program.rust.lines().count(), program.lines.len());
            assert_eq!(&program.lines[program.lines.len() - 3..], &[1, 4, 1]);
        }
    }

    #[test]
    fn helper_body_spans_only_the_final_expression() {
        let source = "// π\r\nfunction due(x:u32): u32 // notes\r\n{\n  const y = x;\n  // μ\n  return (y +\n   2); // final\n}\nfunction main(): void{}";
        let program = translate(source).unwrap();
        assert_eq!(program.functions.len(), 1);
        let function = &program.functions[0];
        assert_eq!(function.name, "due");
        assert_eq!(function.signature, "function due(x:u32): u32");
        assert!(function.pure);
        assert_eq!(function.line, 6);
        assert_eq!(&source[function.body.clone()], "(y +\n   2)");
        let mut fixed = source.to_owned();
        fixed.replace_range(function.body.clone(), "y");
        assert!(fixed.contains("const y = x;\n  // μ\n  return y; // final"));
    }

    #[test]
    fn list_parameters_are_shared_views_and_have_normalized_signatures() {
        let source = r#"
function count(items: u32 [ ]): u32 { return items.length; }
function names(items: string[]): string { return items[0]; }
function shop.first(items: Item[], fallback: Item): Item {
    if (const item = items[0]) { return item; } else { return fallback; }
}
interface Item { price: u32; }
function main(): void {
    const item: Item = { price: 3 };
    const chosen = shop.first([item], item);
    console.log(count([chosen.price]));
}"#;
        let code = translate_docs(source).unwrap();
        assert!(code.has_list_params);
        assert_eq!(
            code.declarations[0].signature,
            "function count(items: u32[]): u32"
        );
        assert_eq!(code.declarations[2].parameter_types, ["Item[]", "Item"]);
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
    fn array_parameters_are_only_for_helpers() {
        for bad in [
            "function count(items:[u8]): u32 { return items.length; }",
            "function count(items:Unknown[]): u32 { return items.length; }",
            "function copy(items:string[]): string[] { return items; }",
            "interface Cart { items: u8[; }",
            r#"@GET("/count") function count(items:u8[]): u32 { return items.length; }"#,
        ] {
            assert!(
                translate(&format!("{bad} function main(): void {{}}")).is_err(),
                "{bad}"
            );
        }
        assert!(translate("function main(items:boolean[]): void {}").is_err());

        let plain =
            translate("function main(): void { const items = [3]; console.log(items.length); }")
                .unwrap();
        assert!(!plain.has_list_params);
        let lists =
            translate("function first(items: boolean[]): boolean { return items[0]; } function main(): void {}").unwrap();
        assert!(lists.has_list_params && !lists.owned_text);
        assert!(crate::replay::require_expression_scope(&lists).is_err());
    }

    #[test]
    fn list_syntax_and_storage_are_bounded() {
        let program = |expr: &str| {
            translate(&format!(
                "function main(): void {{ const items = {expr}; }}"
            ))
        };
        for expr in [
            "[]",
            "[1,,2]",
            "[1; 10]",
            "[1, 2][]",
            "[1, 2][0..1]",
            "[0][0] = 5",
        ] {
            assert!(program(expr).is_err(), "{expr}");
        }
        assert!(program("[1,]").is_ok());
        let full = ["0"; 64].join(",");
        assert!(program(&format!("[{full},0]"))
            .unwrap_err()
            .message
            .contains("64"));
        let batch = (0..16)
            .map(|n| format!("const values{n} = [{full}];"))
            .collect::<String>();
        let code = translate(&format!("function main(): void {{ {batch} }}")).unwrap();
        assert_eq!(code.lines.len(), code.rust.lines().count());
        let extra = format!("function main(): void {{ {batch} const extra = [0]; }}");
        assert!(translate(&extra).unwrap_err().message.contains("1024"));
        assert!(!translate("function main(): void {}")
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
            "x === y",
            "!x",
            "x && y",
            "x || y",
            "u8(!x)",
            "true",
            "false",
            "u8(x <= y)",
            "(x ? 1 : 0)",
            "x // comment",
            "// comment\nx",
            "a // x\n+ b",
            "console.log(1);",
            "helper()",
            "[1, 2]",
            "items[0]",
            "items.length",
            "u8(f(3))",
            "const x = 2; x",
            "x } function main(): void {",
            "std::process::exit(1)",
        ] {
            assert!(validate_replacement(expr).is_err(), "{expr}");
        }
    }

    #[test]
    fn rejects_invalid_programs() {
        for source in [
            "fn main() { print(15) }",
            "function main(): void { print(15); }",
            "function main(): void { let mut n = 1; }",
            "function f(): u8 {1} function main(): void {}",
            "function f(): str {return `abc`;} function main(): void {}",
            "function f(): bool {return true;} function main(): void {}",
            "function main(): void {} test 1 == 1",
            "function f(): u8 {return 1;} function main(): void { console.log(f() == 1); }",
            "function helper(): u8 {return 1;}",
            "function main(): void{} function main(): void{}",
            "function main(): void{console.log(std::process::exit(1));}",
            "function main(): void{console.log(1); unsafe{} }",
            "function main(): void{console.log(1) console.log(2);}",
            "function main(): void{const n = 1}",
            "function main(): void{console.log(\"unterminated);}",
            "function main(): void{console.log(1);} // comment\n#[test]",
            "function main(): void{console.log(?body);}",
            "function f(): u32 {console.log(4);} function main(): void{}",
            "function f(): u32 {return main();} function main(): void{}",
            "function f(): u128 {return 0;} function main(): void{}",
            "test(1 = 1); function main(): void{}",
            "test(1 ===); function main(): void{}",
            "function main(): void{} test(true === 1 === 1 === 1);",
            "function main(): void{} test(console.log(1) === 1);",
            "function main(): void{test(1 === 1});",
        ] {
            assert!(translate(source).is_err(), "{source}");
        }
    }

    #[test]
    fn diagnostics_count_characters() {
        let err = translate("function main(): void{\n  console.log(\"ü\\q\");\n}").unwrap_err();
        assert_eq!((err.line, err.column), (2, 17));
        assert_eq!(err.message, "unsupported string escape");
    }

    #[test]
    fn rejects_deep_and_long_expressions() {
        for expr in [
            "(".repeat(10000),
            "[".repeat(10000),
            "items[".repeat(10000),
            "- ".repeat(10000),
            "!".repeat(10000),
            "true||".repeat(10000),
            "0+".repeat(10000),
            "true ? 1 : ".repeat(10000),
        ] {
            let err =
                translate(&format!("function main(): void{{console.log({expr}0);}}")).unwrap_err();
            assert!(err.message.contains("too complex"));
        }
    }
}
