//! Offline checks of decisions and observations. A spec can never run a program.
//! Only `describe --ai` calls a model, to put the rules in plain words.
//! `ask` answers a question from the spec files and stays offline.
mod ask;
mod changes;
mod data;
mod describe;
mod group;
mod single;
mod workflows;

use data::{id, read_json, read_spec, require, Result};
use serde_json::{json, Value};
use std::process::ExitCode;

const USAGE: &str = "Usage: blasto spec check SPEC [--against BASE] [--plan | --results REPORT [--target ID] | --proposal DRAFT | --compare SOURCE_ID SOURCE_REPORT CANDIDATE_ID CANDIDATE_REPORT] [--json]
       blasto spec check SPEC [--results REPORT --target ID] --also SPEC [--results REPORT --target ID] ... [--json]";
const HELP: &str = "Check a spec, a proposed decision or saved results offline.

  blasto spec check cart.json
  blasto spec check cart.json --plan
  blasto spec check cart.json --results run.json --target blasto-browser
  blasto spec check revised.json --against cart.json
  blasto spec check cart.json --also greeting.json

The default checks the file alone. A plan lists inputs without answers.
Measure your app separately. Choose the target yourself when checking reports.
Use --compare to check two reports or --proposal to review an open question.
Repeat --also to check up to 8 single-call specs. Give each report its own
--target. Without a report, that file's examples are skipped.
Output is JSON. Exit 0 means valid or matched, 1 invalid, 2 partial (some
reports omitted and the rest matched), 3 review needed, 4 mismatch.";
const OFFLINE: &str = "runs your app, calls a model or approves a decision.";

#[derive(Default)]
struct Options<'a> {
    file: &'a str,
    against: Option<&'a str>,
    plan: bool,
    proposal: Option<&'a str>,
    reports: Vec<(&'a str, &'a str)>,
}

fn value<'a>(args: &mut impl Iterator<Item = &'a str>) -> Result<&'a str> {
    args.next()
        .filter(|arg| !arg.is_empty() && !arg.starts_with("--"))
        .ok_or_else(|| USAGE.into())
}

fn arguments<'a>(args: &'a [String], json: &mut bool) -> Result<Options<'a>> {
    let mut args = args.iter().map(String::as_str);
    let mut opt = Options {
        file: value(&mut args)?,
        ..Options::default()
    };
    let (mut report, mut target) = (None, None);
    while let Some(flag) = args.next() {
        let mut next = || value(&mut args);
        match flag {
            "--json" if !*json => *json = true,
            "--against" if opt.against.is_none() => opt.against = Some(next()?),
            "--plan" if !opt.plan => opt.plan = true,
            "--proposal" if opt.proposal.is_none() => opt.proposal = Some(next()?),
            "--results" if report.is_none() => report = Some(next()?),
            "--target" if target.is_none() => target = Some(next()?),
            "--compare" if opt.reports.is_empty() => {
                let (source, before, candidate, after) = (next()?, next()?, next()?, next()?);
                require(id(source) && id(candidate) && source != candidate, USAGE)?;
                opt.reports = vec![(source, before), (candidate, after)];
            }
            _ => return Err(USAGE.into()),
        }
    }
    require(target.is_none_or(|t| id(t) && report.is_some()), USAGE)?;
    let modes = [
        opt.plan,
        opt.proposal.is_some(),
        report.is_some(),
        !opt.reports.is_empty(),
    ];
    require(modes.into_iter().filter(|v| *v).count() <= 1, USAGE)?;
    if let Some(file) = report {
        opt.reports.push((target.unwrap_or_default(), file));
    }
    Ok(opt)
}

/// Check an editor buffer using the same strict JSON reader as spec check.
/// JSON errors carry one-based line and byte column numbers.
pub(crate) fn check_buffer(source: &str) -> std::result::Result<(), (usize, usize, String)> {
    if source.len() as u64 > data::LIMIT {
        return Err((1, 1, "Use a spec up to 64 KiB.".into()));
    }
    let text = source.trim_start_matches('\u{feff}');
    let data::Input(spec) = serde_json::from_str(text).map_err(|e| {
        let bom = if e.line() == 1 {
            source.len() - text.len()
        } else {
            0
        };
        (e.line(), e.column() + bom, e.to_string())
    })?;
    validate(&spec).map_err(|message| (1, 1, message))
}

fn validate(spec: &Value) -> Result<()> {
    if spec["version"] == 4 {
        workflows::validate(spec)
    } else {
        single::validate(spec)
    }
}

fn run(opt: Options<'_>) -> Result<(u8, Value)> {
    let (spec, candidate) = read_spec(opt.file, None)?;
    validate(&spec)?;
    let workflow = spec["version"] == 4;
    let changes = if let Some(path) = opt.against {
        let (baseline, _) = read_spec(path, Some(&candidate))?;
        validate(&baseline)?;
        changes::describe_changes(&baseline, &spec)
    } else {
        Vec::new()
    };
    // Never send a plan or proposal the answers from either revision.
    if let Some(file) = opt.proposal {
        require(!workflow, "Proposals cover a single call only.")?;
        let draft = read_json(file)?;
        single::proposal(&spec, &draft)?;
        let notice = if changes.is_empty() {
            vec![]
        } else {
            vec!["Review the baseline changes separately."]
        };
        return Ok((
            3,
            json!({"state":"review-needed","scenario":draft["scenario"],"changes":notice}),
        ));
    }
    if !changes.is_empty() {
        let mut result = json!({"state":"review-needed"});
        if !opt.plan {
            result["changes"] = json!(changes);
        }
        return Ok((3, result));
    }
    if opt.plan {
        let plan = if workflow {
            workflows::plan(&spec)
        } else {
            single::plan(&spec)
        };
        return Ok((0, plan));
    }
    if opt.reports.is_empty() {
        let count = spec["examples"]
            .as_array()
            .expect("validated examples")
            .len();
        return Ok((0, json!({"state":"valid","examples":count})));
    }
    if workflow {
        workflows::check(&spec, &opt.reports)
    } else {
        single::check(&spec, &opt.reports)
    }
}

fn check(args: &[String]) -> Result<(u8, Value)> {
    let (command, args) = args.split_first().ok_or(USAGE)?;
    require(command == "check", USAGE)?;
    let mut json = false;
    if !args.iter().any(|arg| arg == "--also") {
        return run(arguments(args, &mut json)?);
    }
    // Validate the entire command before reading any files.
    let mut checks = Vec::new();
    for file in args.split(|arg| arg == "--also") {
        require(checks.len() < 8, "Check at most 8 specs together.")?;
        let opt = arguments(file, &mut json)?;
        require(
            !opt.plan
                && opt.against.is_none()
                && opt.proposal.is_none()
                && opt.reports.len() <= 1
                && opt.reports.iter().all(|(target, _)| !target.is_empty()),
            USAGE,
        )?;
        checks.push(opt);
    }
    Ok(group::check(checks))
}

pub(super) fn execute(args: &[String]) -> ExitCode {
    let help = |s: &str| matches!(s, "--help" | "-h");
    match args {
        [flag] if help(flag) => println!(
            "{USAGE}\n       {}\n       {}\n\n{HELP}\nA check never {OFFLINE}\n\n{}\n\n{}",
            describe::USAGE,
            ask::USAGE,
            describe::HELP,
            ask::HELP
        ),
        [cmd, flag] if cmd == "check" && help(flag) => {
            println!("{USAGE}\n\n{HELP}\nNothing here {OFFLINE}");
        }
        [cmd, rest @ ..] if cmd == "describe" => return describe::execute(rest),
        [cmd, rest @ ..] if cmd == "ask" => return ask::execute(rest),
        _ => {
            let (code, response) = check(args)
                .unwrap_or_else(|message| (1, json!({"state":"invalid","message":message})));
            println!("{response}");
            return ExitCode::from(code);
        }
    }
    ExitCode::SUCCESS
}
