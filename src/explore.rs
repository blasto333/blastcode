//! Bounded offline search. Only the normal test harness executes code.
use crate::backend::{quoted, Failure};
use crate::{frontend, replay, save, Options};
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
            || !(result == "boolean" || frontend::INTEGERS.contains(&result.as_str()))
        {
            return Err(Failure::new(
                "scope",
                "choose a pure helper with one or two unsigned integer inputs and a boolean or integer result",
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
        let placeholder = if self.result == "boolean" {
            "true"
        } else {
            "0"
        };
        let mut combined = self.source.clone();
        combined.push('\n');
        for call in calls {
            writeln!(combined, "test({call} === {placeholder});").unwrap();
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

// Accept just the reviewed call and a typed answer. Only the generated
// call from the bounded search ever reaches the test file.
fn expectation<'a>(
    text: &'a str,
    name: &str,
    ty: &str,
    calls: &[String],
) -> Result<(usize, &'a str), Failure> {
    let invalid = || {
        Failure::new("expectation",
        "give the reported call and a literal answer of its result type, like 'seats(0, 1) === 1'")
    };
    if text.len() as u64 > crate::hidden::LIMIT || text.chars().any(char::is_control) {
        return Err(invalid());
    }
    let (call, value) = text.split_once("===").ok_or_else(invalid)?;
    let call = frontend::literal_call(call.trim(), name, true).ok_or_else(invalid)?;
    let index = calls.iter().position(|c| *c == call).ok_or_else(invalid)?;
    let value = value.trim();
    let valid = match ty {
        "boolean" => matches!(value, "true" | "false"),
        _ => {
            frontend::integer_fits(value, ty)
                && value.parse::<i128>().is_ok_and(|n| n.to_string() == value)
        }
    };
    if !valid || (format!("test({call} === {value});\n").len() as u64) > crate::hidden::LIMIT {
        return Err(invalid());
    }
    Ok((index, value))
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
    if right.is_none() && left.result != "boolean" {
        return Err((
            file,
            Failure::new(
                "scope",
                "choose a boolean rule or supply --against for a comparison",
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
    let reviewed = opt
        .expectation
        .as_deref()
        .map(|text| expectation(text, name, &left.result, &calls))
        .transpose()
        .map_err(|e| (file, e))?;
    if let Some(path) = opt.save_as.as_deref() {
        save::available(path).map_err(|e| (path, e))?;
    }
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
    let expected = if let Some((index, value)) = reviewed {
        if found != Some(index) {
            return Err((file, Failure::new("expectation",
                "the first finding does not match the reviewed call. Run explore again without --expect.")));
        }
        if let Some(path) = opt.save_as.as_deref() {
            let test = format!("test({} === {value});\n", calls[index]);
            save::publish(path, test.as_bytes()).map_err(|e| (path, e))?;
        }
        value
    } else if other.is_some() {
        "?"
    } else {
        "true"
    };
    let count = calls.len();
    let tests = left.tests;
    if opt.json {
        let against = right
            .as_ref()
            .map_or("null".into(), |(_, c)| c.tests.to_string());
        let example = found.map_or("null".into(), |i| {
            let saved = if opt.save_as.is_some() { r#","saved":true"# } else { "" };
            let second = other.as_ref().map_or("null".into(), |v| quoted(&v[i]));
            format!(
                r#"{{"inputs":[{}],"call":{},"result":{},"against_result":{second},"test":{}{saved}}}"#,
                inputs[i],
                quoted(&calls[i]),
                quoted(&first[i]),
                quoted(&format!("test({} === {expected});", calls[i]))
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
                let question = if reviewed.is_none() {
                    " Which answer is right?"
                } else {
                    ""
                };
                println!(
                    "{} returned {} in the first file and {} in the second.{question}",
                    calls[i], first[i], second[i]
                );
            } else {
                println!("{} returned false. Review this counterexample.", calls[i]);
            }
            println!("test({} === {expected});", calls[i]);
            if let Some(path) = &opt.save_as {
                println!(
                    "Saved {}. The original files are unchanged.",
                    path.display()
                );
            }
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
    fn reviewed_answers_are_checked_before_becoming_source() {
        let calls = ["room.seats(0, 1)".to_string()];
        let review = |text: &str, ty: &str| {
            expectation(text, "room.seats", ty, &calls).map(|(i, v)| (i, v.to_owned()))
        };
        assert_eq!(
            review("room.seats(0,1) === -128", "i8").unwrap(),
            (0, "-128".to_owned())
        );
        assert!(review("room.seats(0,1)===18446744073709551615", "u64").is_ok());
        for bad in [
            "-129",
            "128",
            "+1",
            "01",
            "-0",
            "true",
            "1 // comment",
            "1\n",
        ] {
            assert!(review(&format!("room.seats(0, 1) === {bad}"), "i8").is_err());
        }
        assert!(review("room.seats(0,1) === false", "boolean").is_ok());
        assert!(review("room.seats(0,1) === 0", "boolean").is_err());
    }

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
