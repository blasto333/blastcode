//! One local suggestion from an explicitly selected replay report.
//! Parse the source to check scope. Never compile or run the program here.
use crate::backend::{quoted, Failure};
use crate::{fix, frontend, replay, Options};
use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema: u32,
    id: String,
    rev: String,
    signature: String,
    line: usize,
    expression: String,
    failure: Example,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    line: usize,
    expr: String,
    got: String,
    want: String,
}

fn read(path: &Path, limit: u64) -> Result<String, Failure> {
    if !fs::metadata(path)?.is_file() {
        return Err(Failure::new("report", "expected a regular input file"));
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > limit {
        return Err(Failure::new(
            "report",
            "limit the source to 256 KiB and the report to 64 KiB",
        ));
    }
    Ok(text)
}

fn fits(value: &str, ty: &str) -> bool {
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

fn numeric_call(case: &Example, helper: &frontend::Declaration) -> bool {
    let Some(ty) = helper.result_type.as_deref() else {
        return false;
    };
    let Some(values) = case
        .expr
        .strip_prefix(&helper.name)
        .and_then(|tail| tail.trim_start().strip_prefix('('))
        .and_then(|args| args.strip_suffix(')'))
    else {
        return false;
    };
    let values = values.trim();
    let mut args = values.split(',').filter(|_| !values.is_empty());
    fits(&case.got, ty)
        && fits(&case.want, ty)
        && case.got.parse::<i128>() != case.want.parse::<i128>()
        && helper
            .parameter_types
            .iter()
            .all(|ty| args.next().is_some_and(|n| fits(n.trim(), ty)))
        && args.next().is_none()
}

fn check(source: &str, name: &str, report: &Report) -> Result<(), Failure> {
    if report.schema != 1 || report.id != format!("{name}.body") {
        return Err(Failure::new(
            "scope",
            "choose the helper named in the replay report",
        ));
    }
    let (rev, _) = replay::proposal(source, &report.id, None)?;
    if rev != report.rev {
        return Err(Failure::new("stale", "the file changed. Run replay again"));
    }
    let parsed = frontend::translate_docs(source)?;
    replay::require_expression_scope(&parsed)?;
    let mut matches = parsed.functions.iter().filter(|f| f.name == name);
    let Some(function) = matches.next() else {
        return Err(Failure::new(
            "scope",
            "helper missing from the current file",
        ));
    };
    if !function.pure
        || matches.next().is_some()
        || report.signature != function.signature
        || report.signature.contains("//")
        || report.line != function.line
        || report.expression != source[function.body.clone()]
        || report.expression.contains('"')
        || frontend::validate_replacement(&report.expression).is_err()
    {
        return Err(Failure::new(
            "scope",
            "expected the current signature and a simple expression from one pure helper",
        ));
    }

    // A report is input data, not proof of a failure. The expected value
    // and direct call must belong to the file. Keep the claimed result numeric.
    let case = &report.failure;
    if !parsed
        .declarations
        .iter()
        .any(|helper| helper.name == name && numeric_call(case, helper))
        || !parsed
            .tests
            .iter()
            .any(|test| case.line == test.line && case.expr == test.expr && case.want == test.want)
    {
        return Err(Failure::new(
            "report",
            "use a failing direct test with literal numeric inputs and an integer answer",
        ));
    }
    Ok(())
}

pub fn execute(opt: &Options) -> Result<ExitCode, Failure> {
    let name = opt.function.as_deref().expect("propose requires a helper");
    let path = opt.request.as_deref().expect("propose requires a report");
    let source = read(&opt.source, 256 * 1024)?;
    let request = read(path, 64 * 1024)?;
    let report: Report = serde_json::from_str(&request)
        .map_err(|_| Failure::new("report", "use the JSON report from replay without a reply"))?;
    check(&source, name, &report)?;
    let current = || {
        if read(&opt.source, 256 * 1024)? != source || read(path, 64 * 1024)? != request {
            return Err(Failure::new(
                "stale",
                "source or report changed. Run replay again",
            ));
        }
        Ok(())
    };
    current()?;
    let edit = fix::ask(opt, &source, &report.id, &request)?;
    current()?;
    if edit.contains('"') {
        return Err(Failure::new(
            "expression",
            "expected an integer calculation",
        ));
    }
    frontend::validate_replacement(&edit).map_err(|e| Failure::new("expression", e.message))?;
    if !opt.json {
        eprintln!("Untested suggestion. Check it with replay --reply before using it.");
    }
    println!(
        r#"{{"id":{},"rev":{},"replace":{}}}"#,
        quoted(&report.id),
        quoted(&report.rev),
        quoted(&edit)
    );
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_the_call_against_the_actual_integer_types_without_compiling_it() {
        let docs = frontend::translate_docs(
            "fn total(price: u32, count: i8) -> i64 !pure { 3 } fn main() {}",
        )
        .unwrap();
        let helper = &docs.declarations[0];
        let mut case = Example {
            line: 2,
            expr: "total(4294967295, -128)".into(),
            got: i64::MIN.to_string(),
            want: i64::MAX.to_string(),
        };
        assert!(numeric_call(&case, helper));
        for expr in [
            "total(4294967296, -128)",
            "total(-1, 1)",
            "total(3, -129)",
            "total(2, true)",
            "total(3)",
            "total(1, 2, 3)",
            "total(1, 2) + 1",
            "other(1, 2)",
            "total(1, other(2))",
        ] {
            case.expr = expr.into();
            assert!(!numeric_call(&case, helper), "{expr}");
        }
        case.expr = "total(2, 1)".into();
        case.got = "00".into();
        case.want = "0".into();
        assert!(!numeric_call(&case, helper));
    }
}
