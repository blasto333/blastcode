//! One bounded suggestion. The same checks protect saved, local and hosted replies.
use crate::backend::{quoted, Failure, Scratch};
use crate::hidden::Suite;
use crate::replay::{candidate, failure_json, proposal, verify_results};
use crate::{draft, frontend, testing, Options};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{ExitCode, Stdio};

mod arithmetic;

pub(crate) fn namespaced_target() -> Failure {
    Failure::new(
        "scope",
        "choose a !pure helper without a namespace for this command",
    )
}

pub(crate) fn ask(opt: &Options, source: &str, id: &str, request: &str) -> Result<String, Failure> {
    if request.len() > 65536 {
        return Err(Failure::new("model", "model request exceeds 64 KiB"));
    }
    let mut command = testing::node_command()?;
    let provider = if let Some(remote) = opt.remote {
        let (name, variable) = remote.settings();
        let key = std::env::var(variable)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                Failure::new("model", format!("set {variable} for the selected provider"))
            })?;
        command.env("BLASTO_REMOTE_KEY", key);
        name
    } else {
        opt.provider.as_deref().unwrap_or("ollama")
    };
    let model = opt
        .model
        .as_deref()
        .ok_or_else(|| Failure::new("usage", "missing --model"))?;
    command.args([
        "--input-type=commonjs",
        "-e",
        include_str!("model.cjs"),
        "--",
        provider,
        model,
    ]);
    if let Some(port) = opt.port {
        command.arg(port.to_string());
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let sent = child
        .stdin
        .take()
        .expect("piped input")
        .write_all(request.as_bytes());
    let response = child.wait_with_output()?;
    if !response.status.success() {
        if opt.remote.is_some() {
            return Err(Failure::new("model", "hosted request failed or returned an invalid suggestion. Check the API key, model ID and provider limits before retrying"));
        }
        let reason = String::from_utf8_lossy(&response.stderr);
        return Err(Failure::new(
            "model",
            format!("{}. Check the local server and model name.", reason.trim()),
        ));
    }
    sent?;
    let work = Scratch::new(&std::env::temp_dir())?;
    let path = work.0.join("reply.json");
    fs::write(&path, response.stdout)?;
    Ok(proposal(source, id, Some(&path))?.1)
}

fn current(path: &Path, source: &str) -> Result<(), Failure> {
    if fs::read(path)? != source.as_bytes() {
        return Err(Failure::new("stale", "source changed during verification"));
    }
    Ok(())
}

// Stage both versions privately. An open editor or another name for the
// original file must not be able to modify the backup after replacement.
fn apply(path: &Path, before: &str, after: &str, hidden: &Suite<'_>) -> Result<(), Failure> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.permissions().readonly() {
        return Err(Failure::new(
            "scope",
            "apply requires a writable regular file",
        ));
    }
    let work = Scratch::new(path.parent().unwrap_or(Path::new(".")))?;
    let staged = work.0.join("verified.blasto");
    fs::write(&staged, after)?;
    fs::set_permissions(&staged, metadata.permissions())?;
    let snapshot = work.0.join("original.blasto");
    fs::write(&snapshot, before)?;
    fs::set_permissions(&snapshot, metadata.permissions())?;
    let backup = path.with_extension("blasto.bak");
    current(path, before)?;
    hidden.current()?;
    // Publish only the completed snapshot, without replacing an existing backup.
    fs::hard_link(&snapshot, &backup).map_err(|e| {
        Failure::io(&format!(
            "could not create {}. Existing backups are never overwritten. {e}",
            backup.display()
        ))
    })?;
    current(&backup, before)?;
    current(path, before)?;
    hidden.current()?;
    fs::rename(staged, path)?;
    Ok(())
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    if opt.pr {
        draft::check_local(opt)?;
    }
    let source = fs::read_to_string(&opt.source)?;
    let program = frontend::translate_fix(&source, frontend::FixProbe::Detect)?;
    crate::replay::require_expression_scope(&program)?;
    // Without --function a single pure helper is selected implicitly. Keep
    // namespaced helpers in the search so a mixed file stays ambiguous.
    let mut helpers = program
        .functions
        .iter()
        .filter(|f| f.pure && opt.function.as_ref().is_none_or(|name| *name == f.name));
    let selected = match (helpers.next(), helpers.next()) {
        (Some(f), None) if f.name.contains('.') => return Err(namespaced_target()),
        (Some(f), None) => Some(f),
        _ => None,
    };
    let hidden = Suite::load(opt, &source, &program)?;
    let extra = hidden.json();
    let (baseline, crash) = arithmetic::baseline(&source, &program, opt.function.as_deref())?;
    let tests = baseline.len();
    let Some((case, result)) = program
        .tests
        .iter()
        .zip(&baseline)
        .find(|(_, result)| !result.passed)
    else {
        hidden.verify(&source)?;
        current(&opt.source, &source)?;
        if opt.json {
            println!(
                r#"{{"ok":true,"tests":{tests}{extra},"applied":false,"model_called":false,"status":"clean"}}"#
            );
        } else {
            hidden.report();
            println!("All {tests} tests passed on both targets. No model call or edit needed.");
        }
        return Ok(ExitCode::SUCCESS);
    };
    if opt.auto_pr.is_some() && crash.is_none() {
        return Err(Failure::new(
            "draft",
            "--auto-pr requires one reproduced arithmetic crash",
        ));
    }
    let Some(function) = selected else {
        return Err(Failure::new(
            "scope",
            "select one !pure helper with --function <name>",
        ));
    };
    let original = &source[function.body.clone()];
    // Only share a direct example of the chosen helper. An unrelated
    // failure elsewhere in the program may contain sensitive inputs.
    let (case, result) = if let Some(index) = crash {
        (&program.tests[index], &baseline[index])
    } else if opt.remote.is_some() || opt.pr {
        if frontend::validate_replacement(original).is_err() {
            return Err(Failure::new(
                "scope",
                "hosted and PR fixes require one simple expression without inline comments",
            ));
        }
        program.tests.iter().zip(&baseline).find(|(test, result)| {
            !result.passed && crate::generation::direct_call(&test.expr, &function.name)
                && crate::generation::after_literal(&test.want) == Some("")
        }).ok_or_else(|| Failure::new("scope", "hosted and PR fixes need a failing direct test with literal inputs and expected result"))?
    } else {
        (case, result)
    };
    let id = format!("{}.body", function.name);
    let (rev, edit) = proposal(&source, &id, opt.reply.as_deref())?;
    let checkout = if opt.pr {
        Some(draft::Checkout::inspect(opt, &rev, original)?)
    } else {
        None
    };
    if !opt.json && !opt.pr {
        println!(
            "{} returned {}. Expected {}.",
            case.expr, result.got, result.want
        );
    }
    let edit = if opt.model.is_some() {
        current(&opt.source, &source)?;
        hidden.current()?;
        let docs = frontend::translate_docs(&source)?;
        let declaration = docs
            .declarations
            .iter()
            .find(|d| d.name == function.name)
            .expect("parsed helper");
        let request = format!(
            r#"{{"schema":1,"id":{},"rev":{},"signature":{},"line":{},"expression":{},"failure":{}}}"#,
            quoted(&id),
            quoted(&rev),
            quoted(&declaration.signature),
            function.line,
            quoted(original),
            failure_json(case, result)
        );
        if !opt.json {
            if opt.remote.is_some() {
                println!("Requesting one hosted suggestion. API charges may apply.");
            } else {
                println!("Asking the local model for one replacement expression.");
            }
        }
        ask(opt, &source, &id, &request)?
    } else {
        if !opt.json {
            println!("Checking the saved suggestion offline.");
        }
        edit
    };
    let changed = candidate(&source, function, &edit)?;
    verify_results(&changed, &baseline)?;
    let mut after = source.clone();
    after.replace_range(function.body.clone(), &edit);
    hidden.verify(&after)?;
    current(&opt.source, &source)?;
    if let Some(checkout) = checkout {
        hidden.report();
        println!("All {tests} tests passed on native and WebAssembly.");
        checkout.review(function, original, &edit, &after, &hidden)?;
        return Ok(ExitCode::SUCCESS);
    }
    if opt.apply {
        apply(&opt.source, &source, &after, &hidden)?;
    }
    if opt.json {
        let crash = crash
            .map(|index| {
                format!(
                    r#","crash":{}"#,
                    failure_json(&program.tests[index], &baseline[index])
                )
            })
            .unwrap_or_default();
        println!(
            r#"{{"ok":true,"status":"verified","id":{},"rev":{},"expression":{},"replace":{},"tests":{tests}{extra}{crash},"targets":["native","wasm32-wasip1"],"model_called":{},"applied":{}}}"#,
            quoted(&id),
            quoted(&rev),
            quoted(original),
            quoted(&edit),
            opt.model.is_some(),
            opt.apply
        );
    } else {
        hidden.report();
        println!("- {original}\n+ {edit}\nAll {tests} tests passed on native and WebAssembly.");
        if opt.apply {
            println!(
                "Saved {}. Original kept in {}.",
                opt.source.display(),
                opt.source.with_extension("blasto.bak").display()
            );
        } else {
            println!("Source unchanged. Use --apply to save a verified fix.");
        }
    }
    Ok(ExitCode::SUCCESS)
}
