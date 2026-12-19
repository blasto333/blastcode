//! Bounded offline search. Only the normal test harness executes code.
use crate::backend::{quoted, Failure};
use crate::{frontend, replay, Options};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

struct Candidate {
    source: String,
    parameters: Vec<String>,
    result: String,
    tests: usize,
}

impl Candidate {
    fn parse(source: String, name: &str) -> Result<Self, Failure> {
        let docs = frontend::translate_docs(&source)?;
        let mut matches = docs.declarations.into_iter().filter(|d| d.name == name);
        let (Some(helper), None) = (matches.next(), matches.next()) else {
            return Err(Failure::new("scope", "select exactly one helper by name"));
        };
        let result = helper.result_type.unwrap_or_default();
        if !helper.pure
            || !(1..=2).contains(&helper.parameter_types.len())
            || !helper
                .parameter_types
                .iter()
                .all(|ty| matches!(ty.as_str(), "u8" | "u16" | "u32" | "u64"))
            || !(result == "bool" || frontend::INTEGERS.contains(&result.as_str()))
        {
            return Err(Failure::new(
                "scope",
                "choose a !pure helper with one or two unsigned integer inputs and a bool or integer result",
            ));
        }
        Ok(Self {
            source,
            parameters: helper.parameter_types,
            result,
            tests: docs.tests.len(),
        })
    }

    fn run(&self, calls: &[String]) -> Result<Vec<String>, Failure> {
        // Append Blasto tests in memory and parse them normally. For a
        // comparison the right side merely lets the harness capture 'got'.
        let placeholder = if self.result == "bool" { "true" } else { "0" };
        let mut combined = self.source.clone();
        combined.push('\n');
        for call in calls {
            writeln!(combined, "test {call} == {placeholder}").unwrap();
        }
        let code = frontend::translate_tests(&combined)?;
        if code.tests.len() != self.tests + calls.len() {
            return Err(Failure::new(
                "scope",
                "could not isolate generated test cases",
            ));
        }
        let mut results = replay::cross_check(&code)?;
        let probes = results.split_off(self.tests);
        if let Some(i) = results.iter().position(|r| !r.passed) {
            return Err(Failure::new(
                "existing_tests",
                format!(
                    "test on line {} failed. Run blasto test first.",
                    code.tests[i].line
                ),
            ));
        }
        Ok(probes.into_iter().map(|r| r.got).collect())
    }
}

fn cases(arity: usize, max: u8) -> Vec<String> {
    if arity == 1 {
        return (0..=max).map(|n| n.to_string()).collect();
    }
    let mut pairs = Vec::new();
    // For a fixed sum, visiting smaller first arguments first breaks ties.
    for sum in 0..=max * 2 {
        for first in sum.saturating_sub(max)..=sum.min(max) {
            pairs.push(format!("{first}, {}", sum - first));
        }
    }
    pairs
}

pub fn execute(opt: &Options) -> Result<ExitCode, (&Path, Failure)> {
    let file = opt.source.as_path();
    let name = opt.function.as_deref().expect("checked by the CLI");
    let max = opt.explore_max.unwrap_or(5);
    let load = |path| {
        fs::read_to_string(path)
            .map_err(Failure::from)
            .and_then(|source| Candidate::parse(source, name))
            .map_err(|e| (path, e))
    };
    let left = load(file)?;
    let right = opt
        .against
        .as_deref()
        .map(|path| {
            let other = load(path)?;
            if other.parameters != left.parameters || other.result != left.result {
                return Err((
                    path,
                    Failure::new(
                        "signature",
                        "both helpers must have the same input and result types",
                    ),
                ));
            }
            Ok((path, other))
        })
        .transpose()?;
    if right.is_none() && left.result != "bool" {
        return Err((
            file,
            Failure::new(
                "scope",
                "choose a bool rule or supply --against for a comparison",
            ),
        ));
    }

    // Both signatures are valid before either program can run. The name has
    // matched a parsed identifier and the arguments are decimal literals.
    let inputs = cases(left.parameters.len(), max);
    let calls: Vec<_> = inputs
        .iter()
        .map(|args| format!("{name}({args})"))
        .collect();
    let first = left.run(&calls).map_err(|e| (file, e))?;
    let other = right
        .as_ref()
        .map(|(path, c)| c.run(&calls).map_err(|e| (*path, e)))
        .transpose()?;
    for (path, candidate) in
        std::iter::once((file, &left)).chain(right.as_ref().map(|(path, c)| (*path, c)))
    {
        if !fs::read(path).is_ok_and(|bytes| bytes == candidate.source.as_bytes()) {
            return Err((
                path,
                Failure::new("stale", "source changed during exploration"),
            ));
        }
    }

    let found = match &other {
        Some(second) => first.iter().zip(second).position(|(a, b)| a != b),
        None => first.iter().position(|value| value != "true"),
    };
    let status = match (other.is_some(), found.is_some()) {
        (false, true) => "counterexample",
        (true, true) => "disagreement",
        (false, false) => "no_counterexample",
        (true, false) => "no_difference",
    };
    let expected = if other.is_some() { "?" } else { "true" };
    let count = calls.len();
    let tests = left.tests;
    if opt.json {
        let against = right
            .as_ref()
            .map_or("null".into(), |(_, c)| c.tests.to_string());
        let example = found.map_or("null".into(), |i| {
            let second = other.as_ref().map_or("null".into(), |v| quoted(&v[i]));
            format!(
                r#"{{"inputs":[{}],"call":{},"result":{},"against_result":{second},"test":{}}}"#,
                inputs[i],
                quoted(&calls[i]),
                quoted(&first[i]),
                quoted(&format!("test {} == {expected}", calls[i]))
            )
        });
        println!(
            r#"{{"schema":1,"ok":{},"status":"{status}","function":{},"max":{max},"cases":{count},"tests":{tests},"against_tests":{against},"targets":["native","wasm32-wasip1"],"example":{example}}}"#,
            found.is_none(),
            quoted(name)
        );
    } else {
        let unit = if count == 1 { "case" } else { "cases" };
        println!("Checked {count} {unit} from 0 through {max} on native and WASI.");
        let report = |file: &str, n| match n {
            0 => println!("{file} has 0 existing tests."),
            1 => println!("{file} passed 1 existing test."),
            _ => println!("{file} passed {n} existing tests."),
        };
        if let Some((_, candidate)) = right {
            report("The first file", tests);
            report("The second file", candidate.tests);
        } else {
            report("This file", tests);
        }
        if let Some(i) = found {
            if let Some(second) = &other {
                println!(
                    "{} returned {} in the first file and {} in the second. Which answer is right?",
                    calls[i], first[i], second[i]
                );
            } else {
                println!("{} returned false. Review this counterexample.", calls[i]);
            }
            println!("test {} == {expected}", calls[i]);
        } else {
            println!(
                "No {} in this sample. This does not prove correctness.",
                if other.is_some() {
                    "difference"
                } else {
                    "counterexample"
                }
            );
        }
    }
    Ok(if found.is_some() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases_include_both_bounds_in_sum_then_lexicographic_order() {
        assert_eq!(cases(1, 0), ["0"]);
        assert_eq!(cases(1, 2), ["0", "1", "2"]);
        assert_eq!(
            cases(2, 2),
            ["0, 0", "0, 1", "1, 0", "0, 2", "1, 1", "2, 0", "1, 2", "2, 1", "2, 2"]
        );
        assert_eq!(cases(2, 15).len(), 256);
    }
}
