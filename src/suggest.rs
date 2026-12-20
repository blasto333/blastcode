//! Suggest arguments only. Expected answers belong to the programmer.
use crate::backend::{compile, quoted, Failure, Scratch};
use crate::frontend::{self, Translation};
use crate::{fix, replay, Options};
use std::collections::HashSet;
use std::fs;
use std::process::ExitCode;

fn current(opt: &Options, source: &str) -> Result<(), Failure> {
    if fs::read(&opt.source)? != source.as_bytes() {
        return Err(Failure::new(
            "stale",
            "source changed while suggesting tests",
        ));
    }
    Ok(())
}

fn inputs_error() -> Failure {
    Failure::new(
        "inputs",
        "use only literal arguments matching the parameter types and ranges",
    )
}

fn suggestions(
    program: &mut Translation,
    name: &str,
    inputs: &str,
    scratch: &Scratch,
) -> Result<Vec<String>, Failure> {
    let mut seen: HashSet<_> = program
        .tests
        .iter()
        .filter_map(|test| frontend::literal_call(&test.expr, name, false))
        .collect();
    let mut calls = Vec::new();
    for args in inputs.split('\n') {
        let call = frontend::literal_call(&format!("{name}({args})"), name, true)
            .ok_or_else(inputs_error)?;
        if seen.insert(call.clone()) {
            calls.push(call);
        }
    }
    if calls.is_empty() {
        return Err(Failure::new(
            "no_new_inputs",
            "all suggested inputs already have direct tests",
        ));
    }
    frontend::check_calls(program, &calls).map_err(|_| inputs_error())?;
    compile(scratch, program, &Options::default(), true).map_err(|_| inputs_error())?;
    Ok(calls
        .into_iter()
        .map(|call| format!("test({call} === ?);"))
        .collect())
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let mut program = frontend::translate_docs(&source)?;
    let name = opt.function.as_deref().expect("checked by the CLI");
    let mut matches = program.declarations.iter().filter(|d| d.name == name);
    let signature = match (matches.next(), matches.next()) {
        (Some(d), None) if d.pure && !d.parameter_types.is_empty() => {
            if !d.has_scalar_signature() {
                return Err(Failure::new(
                    "scope",
                    "choose a helper with only integer, boolean or string inputs and result",
                ));
            }
            &d.signature
        }
        _ => {
            return Err(Failure::new(
                "scope",
                "select one pure helper with parameters",
            ))
        }
    };
    // Reject invalid programs before asking a provider. Metadata only, even
    // when the source contains tests or a main function with side effects.
    let scratch = Scratch::new(&std::env::temp_dir())?;
    compile(&scratch, &program, &Options::default(), true)?;
    let id = format!("{name}.inputs");
    let (rev, saved) = replay::proposal(&source, &id, opt.reply.as_deref())?;
    let request = format!(
        r#"{{"schema":1,"id":{},"rev":{},"signature":{}}}"#,
        quoted(&id),
        quoted(&rev),
        quoted(signature)
    );
    current(opt, &source)?;
    let model = opt.model.is_some();
    let inputs = if model {
        if opt.remote.is_some() && !opt.json {
            println!("Sending the function signature to the hosted model. API charges may apply.");
        }
        fix::ask(opt, &source, &id, &request)?
    } else if opt.reply.is_some() {
        saved
    } else {
        if opt.json {
            println!("{request}");
        } else {
            println!("{signature}\nUse --json to export the request, --reply <file.json> to check inputs or --model <name> for suggestions.");
        }
        return Ok(ExitCode::SUCCESS);
    };
    current(opt, &source)?;
    let cases = suggestions(&mut program, name, &inputs, &scratch)?;
    current(opt, &source)?;
    if opt.json {
        let items = cases
            .iter()
            .map(|case| quoted(case))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            r#"{{"schema":1,"ok":true,"id":{},"rev":{},"suggestions":[{items}],"model_called":{model},"applied":false}}"#,
            quoted(&id),
            quoted(&rev)
        );
    } else {
        println!("Choose an expected answer for each ? before adding a test.");
        for case in cases {
            println!("{case}");
        }
        println!("No tests were run or saved.");
    }
    Ok(ExitCode::SUCCESS)
}
