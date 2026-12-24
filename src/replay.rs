//! Evaluate declared tests and verify a saved single-expression repair offline.
use crate::backend::{quoted, Failure};
use crate::frontend::{self, Function, TestCase, Translation};
use crate::testing::{self, TestResult};
use crate::Options;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{ExitCode, Stdio};

pub(crate) fn failure_json(case: &TestCase, result: &TestResult) -> String {
    failure_at(case, result, case.line, None)
}

fn failure_at(case: &TestCase, result: &TestResult, line: usize, file: Option<&Path>) -> String {
    let file = file
        .map(|path| format!(r#""file":{},"#, quoted(&path.to_string_lossy())))
        .unwrap_or_default();
    format!(
        r#"{{{file}"line":{line},"expr":{},"got":{},"want":{}}}"#,
        quoted(&case.expr),
        quoted(&result.got),
        quoted(&result.want)
    )
}

fn coverage_summary(functions: &[Function], calls: &[u64], json: bool) -> String {
    let helpers = functions.iter().zip(calls);
    let missed: Vec<_> = helpers
        .clone()
        .filter(|(_, count)| **count == 0)
        .map(|(helper, _)| helper.name.as_str())
        .collect();
    let total = functions.len();
    let covered = total - missed.len();
    if json {
        let counts = helpers
            .map(|(helper, count)| format!("{}:{count}", quoted(&helper.name)))
            .collect::<Vec<_>>()
            .join(",");
        let names = missed.into_iter().map(quoted).collect::<Vec<_>>().join(",");
        format!(
            r#","coverage":{{"covered":{covered},"total":{total},"calls":{{{counts}}},"uncovered":[{names}]}}"#
        )
    } else {
        let mut summary = format!("\nCoverage: {covered} of {total} helpers called");
        if !missed.is_empty() {
            summary.push_str(&format!("\nNot called: {}", missed.join(", ")));
        }
        summary
    }
}

fn run_tests(
    opt: &Options,
    code: &Translation,
    extra: Option<(&Path, usize)>,
) -> Result<ExitCode, Failure> {
    let location = |line| match extra {
        Some((file, offset)) if line > offset => (Some(file), line - offset),
        _ => code.source_location(line),
    };
    let testing::TestReport { results, calls } = testing::run(code, opt)?;
    let coverage = calls
        .map(|counts| coverage_summary(&code.functions, &counts, opt.json))
        .unwrap_or_default();
    let failures: Vec<_> = code
        .tests
        .iter()
        .zip(&results)
        .filter(|(_, r)| !r.passed)
        .collect();
    let ok = failures.is_empty();
    if opt.json {
        let details = failures
            .iter()
            .map(|(c, r)| {
                let (file, line) = location(c.line);
                failure_at(c, r, line, file)
            })
            .collect::<Vec<_>>()
            .join(",");
        println!(
            r#"{{"schema":1,"ok":{ok},"tests":{},"failures":[{details}]{coverage}}}"#,
            results.len()
        );
    } else {
        for (case, result) in &failures {
            let (file, line) = location(case.line);
            println!(
                "{}:{}: {} returned {}, expected {}",
                file.unwrap_or(&opt.source).display(),
                line,
                case.expr,
                result.got,
                result.want
            );
        }
        println!(
            "{} passed, {} failed{coverage}",
            results.len() - failures.len(),
            failures.len()
        );
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

// Compare individual outputs as well as pass counts. Agreement on a wrong
// answer reproduces a bug, disagreement between targets blocks a proposal.
pub(crate) fn cross_check(code: &Translation) -> Result<Vec<TestResult>, Failure> {
    let mut opts = Options {
        release: true,
        ..Options::default()
    };
    let native = testing::run(code, &opts)?.results;
    opts.target = Some("wasm32-wasip1".into());
    let wasm = testing::run(code, &opts)?.results;
    if native != wasm {
        return Err(Failure::new(
            "target_mismatch",
            "native and WASI test results differ",
        ));
    }
    Ok(native)
}

// Use a fixed, local Node script with piped data. No shell, user-supplied
// code, file names or remote providers are passed to the JavaScript engine.
pub(crate) fn proposal(
    source: &str,
    id: &str,
    path: Option<&Path>,
) -> Result<(String, String), Failure> {
    let mut reply = String::new();
    if let Some(file) = path {
        const LIMIT: u64 = 16384;
        fs::File::open(file)?
            .take(LIMIT + 1)
            .read_to_string(&mut reply)?;
        if reply.len() as u64 > LIMIT {
            return Err(Failure::new("reply", "reply exceeds 16 KiB"));
        }
    }
    let mut child = testing::node_command()?
        .args([
            "--input-type=commonjs",
            "-e",
            include_str!("proposal.cjs"),
            "--",
        ])
        .arg(source.len().to_string())
        .arg(id)
        .arg(if path.is_some() { "verify" } else { "request" })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().expect("piped stdin");
    let write = input
        .write_all(source.as_bytes())
        .and_then(|_| input.write_all(reply.as_bytes()));
    drop(input);
    let result = child.wait_with_output()?;
    write?;
    match result.status.code() {
        Some(0) => (),
        Some(2) => {
            return Err(Failure::new(
                "reply",
                if id.ends_with(".inputs") {
                    "expected id, rev and an inputs array of one to four single-line strings"
                } else {
                    "expected a JSON object with only id, rev and replace strings"
                },
            ))
        }
        Some(3) => {
            return Err(Failure::new(
                "scope",
                "reply targets a different expression",
            ))
        }
        Some(4) => {
            return Err(Failure::new(
                "stale",
                "source revision changed; request a new edit",
            ))
        }
        _ => {
            return Err(Failure::new(
                "toolchain",
                "cannot check the reply with Node.js",
            ))
        }
    }
    let response = String::from_utf8(result.stdout)
        .map_err(|_| Failure::new("reply", "invalid response encoding"))?;
    let (rev, edit) = response
        .split_once('\n')
        .ok_or_else(|| Failure::new("reply", "missing revision"))?;
    Ok((rev.to_owned(), edit.to_owned()))
}

// The model contract describes a final expression only. A loop or mutable
// local may affect that expression through another function in the file.
pub(crate) fn require_expression_scope(code: &Translation) -> Result<(), Failure> {
    if code.has_list_params {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with array parameters",
        ));
    }
    if !code.records.is_empty() {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with interfaces",
        ));
    }
    if code.extended {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with floats, bytes, maps, sets, enums, match, type parameters or nested values",
        ));
    }
    if code.handles_failure {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with guarded reads, guarded updates or fail statements",
        ));
    }
    if code.reads_stdin {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files that read standard input",
        ));
    }
    if code.interop.block_at.is_some() || !code.interop.crates.is_empty() {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with Rust blocks or crates",
        ));
    }
    if code.has_loops || code.has_mutation {
        return Err(Failure::new(
            "scope",
            "expression edits do not support files with loops or mutable locals",
        ));
    }
    Ok(())
}

// Keep the exact proposed text together with the source and translation
// verified by the tests. Never apply the model's raw reply independently.
pub(crate) struct Candidate {
    pub edit: String,
    pub source: String,
    pub code: Translation,
}

pub(crate) fn candidate(
    source: &str,
    function: &Function,
    edit: &str,
) -> Result<Candidate, Failure> {
    if !function.pure || function.body.is_empty() {
        return Err(Failure::new(
            "scope",
            "select a pure helper with a final return",
        ));
    }
    frontend::validate_replacement(edit).map_err(|e| Failure::new("expression", e.message))?;
    // "return(x + 1);" is valid Blasto. Inserting "x * 2" directly would
    // create the identifier "returnx" and lose the return statement.
    let start = function.body.start;
    let edit = edit.trim();
    let edit = if source[..start].ends_with("return")
        && edit.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    {
        format!("({edit})")
    } else {
        edit.to_owned()
    };
    let mut source = source.to_owned();
    source.replace_range(function.body.clone(), &edit);
    let code = frontend::translate_candidate(&source, &function.name)?;
    let expected = start..start + edit.len();
    if !code.functions.iter().any(|f| {
        f.pure && f.name == function.name && f.signature == function.signature && f.body == expected
    }) {
        return Err(Failure::new(
            "scope",
            "edit must replace exactly the final return expression",
        ));
    }
    Ok(Candidate { edit, source, code })
}

pub(crate) fn verify_results(
    candidate: &Translation,
    baseline: &[TestResult],
) -> Result<(), Failure> {
    let verified = cross_check(candidate)?;
    if verified.len() != baseline.len()
        || verified
            .iter()
            .zip(baseline)
            .any(|(r, b)| !r.passed || r.want != b.want)
    {
        return Err(Failure::new(
            "regression",
            "edit failed a test or changed an expected result",
        ));
    }
    Ok(())
}

pub fn extra_tests<'a>(opt: &'a Options, path: &'a Path) -> Result<ExitCode, (&'a Path, Failure)> {
    let file = opt.source.as_path();
    let mut source = fs::read_to_string(file).map_err(|e| (file, e.into()))?;
    let program = frontend::translate_tests(&source).map_err(|e| (file, e.into()))?;
    let tests = crate::hidden::visible(path, &program).map_err(|e| (path, e))?;
    let offset = source.matches('\n').count() + 1;
    source.push('\n');
    source.push_str(&tests);
    let translated = if opt.coverage {
        frontend::translate_coverage(&source)
    } else {
        frontend::translate_tests(&source)
    };
    translated
        .map_err(Failure::from)
        .and_then(|code| run_tests(opt, &code, Some((path, offset))))
        .map_err(|mut e| {
            let origin = if e.in_appended_file(offset) {
                path
            } else {
                file
            };
            (origin, e)
        })
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    let source = fs::read_to_string(&opt.source)?;
    if opt.function.is_none() && !frontend::imports(&source)?.is_empty() {
        let project = crate::modules::Project::load(&opt.source, source)?;
        let code = frontend::translate_project(
            &project,
            frontend::Mode::Tests {
                coverage: opt.coverage,
            },
            opt.doc_tests,
        )?;
        return run_tests(opt, &code, None);
    }
    let code = if opt.doc_tests {
        frontend::translate_doc_tests(&source, opt.coverage)?
    } else if opt.coverage {
        frontend::translate_coverage(&source)?
    } else {
        frontend::translate_tests(&source)?
    };
    let Some(name) = opt.function.as_deref() else {
        return run_tests(opt, &code, None);
    };
    require_expression_scope(&code)?;
    let function = code
        .functions
        .iter()
        .find(|f| f.name == name && f.pure && !f.body.is_empty())
        .ok_or_else(|| Failure::new("scope", "select a pure helper with a final return"))?;
    let id = format!("{name}.body");
    let original = &source[function.body.clone()];
    let (rev, edit) = proposal(&source, &id, opt.reply.as_deref())?;
    let candidate = opt
        .reply
        .as_ref()
        .map(|_| candidate(&source, function, &edit))
        .transpose()?;
    let baseline = cross_check(&code)?;
    let (case, result) = code
        .tests
        .iter()
        .zip(&baseline)
        .find(|(_, r)| !r.passed)
        .ok_or_else(|| Failure::new("no_failure", "no failing test to reproduce"))?;
    if !opt.json {
        println!(
            "Reproduced {} returned {}, expected {}",
            case.expr, result.got, result.want
        );
    }
    let edit = if let Some(candidate) = candidate {
        verify_results(&candidate.code, &baseline)?;
        candidate.edit
    } else {
        edit
    };
    if fs::read(&opt.source)? != source.as_bytes() {
        return Err(Failure::new(
            "stale",
            "source changed while checking the repair",
        ));
    }
    let tests = baseline.len();
    if opt.json {
        let extra = if opt.reply.is_some() {
            format!(
                r#","ok":true,"replace":{},"tests":{tests},"targets":["native","wasm32-wasip1"],"applied":false"#,
                quoted(&edit)
            )
        } else {
            String::new()
        };
        println!(
            r#"{{"schema":1,"id":{},"rev":{},"signature":{},"line":{},"expression":{},"failure":{}{extra}}}"#,
            quoted(&id),
            quoted(&rev),
            quoted(&function.signature),
            function.line,
            quoted(original),
            failure_json(case, result)
        );
    } else if opt.reply.is_some() {
        println!(
            "Review {id} at {}:{}\n- {original}\n+ {edit}",
            opt.source.display(),
            function.line
        );
        println!("Verified {tests}/{tests} native and {tests}/{tests} WASI. Source unchanged.");
    } else {
        println!("Scope {id} at {}:{}\nRevision {rev}\nUse --json for the request or --reply <file.json> to verify an edit.",opt.source.display(),function.line);
    }
    Ok(ExitCode::SUCCESS)
}
