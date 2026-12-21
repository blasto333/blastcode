//! Single-call specs (versions 1–3) and their saved measurements.
use super::data::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn outcome(value: &Value, output: &Value, label: &str) -> Result<()> {
    if output["allowMissing"] == true && value.is_object() {
        exact(value, &["missing"], &format!("{label} result"))?;
        return require(
            value["missing"] == true,
            "Use only true for a missing result.",
        );
    }
    number(value, output, label)
}

fn inputs(spec: &Value, values: &Value) -> Result<()> {
    let ranges = spec["inputs"].as_object().expect("validated input ranges");
    let names: Vec<_> = ranges.keys().map(String::as_str).collect();
    exact(values, &names, "example inputs")?;
    for (name, range) in ranges {
        number(&values[name], range, name)?;
    }
    Ok(())
}

pub(super) fn validate(spec: &Value) -> Result<()> {
    exact(
        spec,
        &[
            "version",
            "operation",
            "revision",
            "purpose",
            "inputs",
            "output",
            "examples",
        ],
        "spec",
    )?;
    header(spec, &[1, 2, 3])?;
    let version = spec["version"].as_u64().expect("validated version");
    require(line(&spec["purpose"]), "Provide a short purpose.")?;
    let ranges = spec["inputs"]
        .as_object()
        .filter(|map| map.len() <= 16)
        .ok_or("Use up to 16 named inputs.")?;
    for (name, range) in ranges {
        require(id(name), "Check input name.")?;
        bound(range, version, false)?;
    }
    bound(&spec["output"], version, true)?;
    let examples = spec["examples"]
        .as_array()
        .filter(|rows| (1..=64).contains(&rows.len()))
        .ok_or("Provide 1 to 64 examples.")?;
    let mut seen = BTreeSet::new();
    for (index, row) in examples.iter().enumerate() {
        exact(row, &["id", "rule", "inputs", "expected"], "example")?;
        let name = row["id"].as_str().unwrap_or_default();
        require(
            id(name) && seen.insert(name) && line(&row["rule"]),
            "Use a unique example ID and a short rule.",
        )?;
        inputs(spec, &row["inputs"])?;
        outcome(&row["expected"], &spec["output"], name)?;
        require(
            examples[..index]
                .iter()
                .all(|prior| prior["inputs"] != row["inputs"]),
            "Repeated or contradictory example inputs.",
        )?;
    }
    Ok(())
}

// Versions 1 and 2 share the same measured report format.
fn measurement_version(spec: &Value) -> u64 {
    if spec["version"] == 3 {
        3
    } else {
        2
    }
}

pub(super) fn plan(spec: &Value) -> Value {
    let cases: Vec<_> = spec["examples"]
        .as_array()
        .expect("validated examples")
        .iter()
        .map(|row| json!({"id": row["id"], "inputs": row["inputs"]}))
        .collect();
    json!({
        "version": measurement_version(spec),
        "operation": spec["operation"],
        "revision": spec["revision"],
        "inputs": spec["inputs"],
        "output": spec["output"],
        "cases": cases,
    })
}

fn match_header(spec: &Value, other: &Value, version: u64) -> Result<()> {
    require(
        other["version"] == version
            && other["operation"] == spec["operation"]
            && other["revision"] == spec["revision"],
        "Check the file version, operation and revision.",
    )
}

pub(super) fn proposal(spec: &Value, draft: &Value) -> Result<()> {
    exact(
        draft,
        &[
            "version",
            "operation",
            "revision",
            "scenario",
            "inputs",
            "question",
        ],
        "proposal",
    )?;
    match_header(
        spec,
        draft,
        spec["version"].as_u64().expect("validated version"),
    )?;
    require(
        draft["scenario"].as_str().is_some_and(id) && line(&draft["question"]),
        "Check proposal ID and question.",
    )?;
    inputs(spec, &draft["inputs"])?;
    for row in spec["examples"].as_array().expect("validated examples") {
        require(
            row["id"] != draft["scenario"] && row["inputs"] != draft["inputs"],
            "A proposal must use a new example ID and new inputs.",
        )?;
    }
    Ok(())
}

// Describe only validated argument names and numbers, in name order.
fn match_inputs(spec: &Value, name: &str, values: &Value, expected: &Value) -> Result<()> {
    let fields = expected.as_object().expect("validated example inputs");
    if let Some(reported) = values.as_object() {
        if let Some(key) = fields
            .keys()
            .filter(|key| !reported.contains_key(*key))
            .min()
        {
            return Err(format!("Missing input {key} for example {name}."));
        }
    }
    inputs(spec, values)?;
    if values == expected {
        return Ok(());
    }
    let mut fields: Vec<_> = fields.iter().collect();
    fields.sort_unstable_by_key(|(name, _)| *name);
    let mut details = String::new();
    for (key, required) in fields {
        let used = &values[key];
        if used != required {
            details.push_str(&format!(
                " Report used {key}={used}, spec requires {key}={required}."
            ));
        }
    }
    Err(format!("Different inputs for example {name}.{details}"))
}

type Rows<'a> = BTreeMap<&'a str, &'a Value>;

fn replay<'a>(spec: &Value, cases: &Rows<'_>, report: &'a Value, target: &str) -> Result<Rows<'a>> {
    let fields: &[&str] = if target.is_empty() {
        require(
            spec["version"] == 1 && report["version"] == 1,
            "Select a target with --target for measured reports.",
        )?;
        exact(
            report,
            &["version", "operation", "revision", "results"],
            "report",
        )?;
        match_header(spec, report, 1)?;
        eprintln!("Version 1 checks answers by ID only. Use --target with a version 2 report to verify inputs.");
        &["id", "actual"]
    } else {
        exact(
            report,
            &[
                "version",
                "operation",
                "revision",
                "target",
                "inputs",
                "output",
                "results",
            ],
            "target report",
        )?;
        match_header(spec, report, measurement_version(spec))?;
        require(report["target"] == target, "Wrong measurement target.")?;
        require(
            report["inputs"] == spec["inputs"] && report["output"] == spec["output"],
            "The reported names, limits, units or missing value policy differ from the spec.",
        )?;
        &["id", "inputs", "actual"]
    };
    let results = report["results"]
        .as_array()
        .filter(|rows| rows.len() == cases.len())
        .ok_or("Provide exactly one result per example.")?;
    let mut actual = Rows::new();
    for row in results {
        exact(row, fields, "result")?;
        let name = row["id"].as_str().unwrap_or_default();
        let example = cases
            .get(name)
            .filter(|_| !actual.contains_key(name))
            .ok_or("Unknown or repeated result ID.")?;
        if !target.is_empty() {
            match_inputs(spec, name, &row["inputs"], &example["inputs"])?;
        }
        outcome(&row["actual"], &spec["output"], name)?;
        actual.insert(name, &row["actual"]);
    }
    Ok(actual)
}

pub(super) fn check(spec: &Value, reports: &[(&str, &str)]) -> Result<(u8, Value)> {
    let cases = cases(spec);
    let ((target, file), second) = match reports {
        [first] => (*first, None),
        [first, second] => (*first, Some(*second)),
        _ => return Err("Provide one or two reports.".into()),
    };
    let report = read_json(file)?;
    let source = replay(spec, &cases, &report, target)?;

    let (mut result, field, failures) = if let Some((candidate_target, file)) = second {
        // Finish validating both measurements before showing any comparisons.
        let other = read_json(file)?;
        let candidate = replay(spec, &cases, &other, candidate_target)?;
        let mut mismatches = Vec::new();
        for (&name, row) in &cases {
            let expected = &row["expected"];
            if source[name] != expected || candidate[name] != expected {
                mismatches.push(json!({
                    "id": name, "inputs": row["inputs"], "expected": expected,
                    "source": source[name], "candidate": candidate[name],
                }));
            }
        }
        let targets = json!({"sourceTarget": target, "candidateTarget": candidate_target});
        (targets, "mismatches", mismatches)
    } else {
        let mut failed = Vec::new();
        for (&name, row) in &cases {
            if source[name] != &row["expected"] {
                failed.push(json!(name));
            }
        }
        let target = if target.is_empty() {
            json!({})
        } else {
            json!({"target": target})
        };
        (target, "failed", failed)
    };
    if failures.is_empty() {
        result["state"] = json!("examples-match");
        result["examples"] = json!(cases.len());
        Ok((0, result))
    } else {
        result["state"] = json!("mismatch");
        result[field] = Value::Array(failures);
        Ok((4, result))
    }
}
