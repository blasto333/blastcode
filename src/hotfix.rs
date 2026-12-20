//! Interactive local trial of one saved, independently tested GET calculation.
use crate::backend::{Failure, Scratch};
use crate::frontend::{self, Translation};
use crate::generation::{after_literal, direct_call};
use crate::hidden::Suite;
use crate::{replay, web, Options};
use std::io::IsTerminal;
use std::process::{Command, ExitCode};

pub struct Trial {
    pub candidate: Translation,
    pub path: String,
    pub description: String,
}

pub fn serve(source: &str, opt: &Options) -> Result<ExitCode, Failure> {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(Failure::new(
            "scope",
            "a live hotfix needs an interactive terminal for review and approval",
        ));
    }
    let name = opt.function.as_deref().expect("trial requires a function");
    let tests = frontend::translate_tests(source)?;
    replay::require_expression_scope(&tests)?;
    let route = tests
        .routes
        .iter()
        .find(|r| r.helper == name)
        .ok_or_else(|| Failure::new("scope", "choose a pure @GET handler for a live trial"))?;
    let function = tests
        .functions
        .iter()
        .find(|f| f.name == name && f.pure && !f.body.is_empty())
        .ok_or_else(|| Failure::new("scope", "expected a pure helper with a final return"))?;
    let original = &source[function.body.clone()];
    let hidden = Suite::load(opt, source, &tests)?;
    let id = format!("{name}.body");
    let (rev, edit) = replay::proposal(source, &id, opt.reply.as_deref())?;
    let replay::Candidate {
        edit,
        source: after,
        code,
    } = replay::candidate(source, function, &edit)?;
    let baseline = replay::cross_check(&tests)?;
    // Every failure has to be reproducible on the trial route alone. An edit
    // to a helper reached indirectly from another route won't repair that route.
    let mut failed = false;
    for (case, result) in tests.tests.iter().zip(&baseline) {
        if !result.passed {
            if !direct_call(&case.expr, name) || after_literal(&case.want) != Some("") {
                return Err(Failure::new("scope", "trial failures must directly test the chosen handler with literal arguments and answers"));
            }
            failed = true;
        }
    }
    if !failed {
        return Err(Failure::new(
            "no_failure",
            "no failing route test to repair",
        ));
    }
    replay::verify_results(&code, &baseline)?;
    hidden.verify(&after)?;
    let changed = frontend::translate_server(&after)?;
    if changed.routes != tests.routes {
        return Err(Failure::new(
            "scope",
            "the trial must preserve the route contract",
        ));
    }
    let trial = Trial {
        candidate: changed,
        path: route.path.clone(),
        description: format!(
            "Verified {id} on native and WASI, including extra tests. Source {rev}\n- {}\n+ {}",
            original.escape_default(),
            edit.escape_default()
        ),
    };

    // Do not overwrite or reuse a regular server executable. Keep this build
    // private to the process and serve the exact bytes that passed verification.
    let scratch = Scratch::new(&std::env::temp_dir().canonicalize()?)?;
    let artifact = web::compile(
        &scratch,
        frontend::translate_server(source)?,
        opt,
        Some(trial),
    )?;
    hidden.current()?;
    if std::fs::read(&opt.source)? != source.as_bytes() {
        return Err(Failure::new(
            "stale",
            "source changed while preparing the trial",
        ));
    }
    let mut server = Command::new(artifact);
    crate::testing::clear_env(&mut server);
    opt.server_args(&mut server);
    let mut child = server.spawn()?;
    // Unix can unlink a running binary. Remove the generated source and build
    // tree now so Ctrl+C cannot leave them behind. Windows locks the EXE.
    #[cfg(unix)]
    drop(scratch);
    Ok(if child.wait()?.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
