//! One bounded suggestion. The same checks protect saved and local model replies.
use crate::backend::{quoted, Failure, Scratch};
use crate::replay::{candidate, cross_check, failure_json, proposal, verify_results};
use crate::{frontend, testing, Options};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{ExitCode, Stdio};

pub(crate) fn ask(opt: &Options, source: &str, id: &str, request: &str) -> Result<String, Failure> {
    if request.len() > 65536 {
        return Err(Failure::new("model", "model request exceeds 64 KiB"));
    }
    let provider = opt.provider.as_deref().unwrap_or("ollama");
    let model = opt
        .model
        .as_deref()
        .ok_or_else(|| Failure::new("usage", "missing --model"))?;
    let mut command = testing::node_command()?;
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
fn apply(path: &Path, before: &str, after: &str) -> Result<(), Failure> {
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
    // Publish only the completed snapshot, without replacing an existing backup.
    fs::hard_link(&snapshot, &backup).map_err(|e| {
        Failure::io(&format!(
            "could not create {}. Existing backups are never overwritten. {e}",
            backup.display()
        ))
    })?;
    current(&backup, before)?;
    current(path, before)?;
    fs::rename(staged, path)?;
    Ok(())
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let program = frontend::translate_tests(&source)?;
    let baseline = cross_check(&program)?;
    let tests = baseline.len();
    let Some((case, result)) = program
        .tests
        .iter()
        .zip(&baseline)
        .find(|(_, result)| !result.passed)
    else {
        current(&opt.source, &source)?;
        if opt.json {
            println!(
                r#"{{"ok":true,"tests":{tests},"applied":false,"model_called":false,"status":"clean"}}"#
            );
        } else {
            println!("All {tests} tests passed on both targets. No model call or edit needed.");
        }
        return Ok(ExitCode::SUCCESS);
    };
    let mut helpers = program
        .functions
        .iter()
        .filter(|f| f.pure && opt.function.as_ref().is_none_or(|name| *name == f.name));
    let (Some(function), None) = (helpers.next(), helpers.next()) else {
        return Err(Failure::new(
            "scope",
            "select one !pure helper with --function <name>",
        ));
    };
    let original = &source[function.body.clone()];
    let id = format!("{}.body", function.name);
    let (rev, edit) = proposal(&source, &id, opt.reply.as_deref())?;
    if !opt.json {
        println!(
            "{} returned {}. Expected {}.",
            case.expr, result.got, result.want
        );
    }
    let edit = if opt.model.is_some() {
        current(&opt.source, &source)?;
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
            println!("Asking the local model for one replacement expression.");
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
    current(&opt.source, &source)?;
    if opt.apply {
        let mut after = source.clone();
        after.replace_range(function.body.clone(), &edit);
        apply(&opt.source, &source, &after)?;
    }
    if opt.json {
        println!(
            r#"{{"ok":true,"status":"verified","id":{},"rev":{},"expression":{},"replace":{},"tests":{tests},"targets":["native","wasm32-wasip1"],"model_called":{},"applied":{}}}"#,
            quoted(&id),
            quoted(&rev),
            quoted(original),
            quoted(&edit),
            opt.model.is_some(),
            opt.apply
        );
    } else {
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
