//! Ordered actions start fresh for each scenario. Only the step order matters.
use super::data::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const INTERFACE: &[&str] = &[
    "version",
    "operation",
    "revision",
    "state",
    "actions",
    "output",
];

// Every required array has a positive minimum length.
fn items(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn declarations(ranges: &Value, minimum: usize, label: &str) -> Result<()> {
    let fields = ranges
        .as_object()
        .filter(|fields| (minimum..=16).contains(&fields.len()))
        .ok_or_else(|| format!("Use {minimum} to 16 names for {label}."))?;
    for (name, range) in fields {
        require(id(name), format!("Check name in {label}."))?;
        bound(range, 4, false)?;
    }
    Ok(())
}

fn values(data: &Value, ranges: &Value, label: &str) -> Result<()> {
    let fields = ranges
        .as_object()
        .ok_or_else(|| format!("Check fields in {label}."))?;
    let names: Vec<_> = fields.keys().map(String::as_str).collect();
    exact(data, &names, label)?;
    for (name, range) in fields {
        number(&data[name], range, &format!("{label} {name}"))?;
    }
    Ok(())
}

// Scenarios may stop early or diverge, but identical calls from the same
// starting values must have identical results up to the branch.
fn check_shared_steps(row: &Value, prior: &Value) -> Result<()> {
    if row["initial"] != prior["initial"] {
        return Ok(());
    }
    require(
        row["expected"] == prior["expected"],
        "Conflicting starting outputs.",
    )?;
    let steps = items(&row["steps"]);
    let other = items(&prior["steps"]);
    for (index, (a, b)) in steps.iter().zip(other).enumerate() {
        if a["action"] != b["action"] || a["inputs"] != b["inputs"] {
            return Ok(());
        }
        if a["expected"] != b["expected"] || a["state"] != b["state"] {
            return Err(format!(
                "Conflicting expectations for {} and {} at step {}.",
                row["id"].as_str().unwrap_or_default(),
                prior["id"].as_str().unwrap_or_default(),
                index + 1
            ));
        }
    }
    require(steps.len() != other.len(), "Repeated scenario.")
}

pub(super) fn validate(spec: &Value) -> Result<()> {
    exact(
        spec,
        &[INTERFACE, &["purpose", "examples"]].concat(),
        "workflow",
    )?;
    header(spec, &[4])?;
    require(line(&spec["purpose"]), "Provide a short purpose.")?;
    declarations(&spec["state"], 1, "state")?;
    let actions = spec["actions"]
        .as_object()
        .filter(|a| (1..=16).contains(&a.len()))
        .ok_or("Use 1 to 16 actions.")?;
    for (action, inputs) in actions {
        require(id(action), "Check action name.")?;
        declarations(inputs, 0, "action inputs")?;
    }
    bound(&spec["output"], 4, false)?;
    let rows = items(&spec["examples"]);
    require((1..=16).contains(&rows.len()), "Provide 1 to 16 scenarios.")?;
    for (index, row) in rows.iter().enumerate() {
        exact(
            row,
            &["id", "rule", "initial", "expected", "steps"],
            "scenario",
        )?;
        let prior = &rows[..index];
        require(
            row["id"].as_str().is_some_and(id) && prior.iter().all(|r| r["id"] != row["id"]),
            "Use a unique scenario ID.",
        )?;
        values(&row["initial"], &spec["state"], "initial state")?;
        require(line(&row["rule"]), "Provide a short rule.")?;
        number(&row["expected"], &spec["output"], "Initial output")?;
        let steps = items(&row["steps"]);
        require(
            (1..=32).contains(&steps.len()),
            "Provide 1 to 32 steps per scenario.",
        )?;
        for step in steps {
            exact(step, &["action", "inputs", "state", "expected"], "step")?;
            let inputs = step["action"]
                .as_str()
                .and_then(|name| actions.get(name))
                .ok_or("Unknown action.")?;
            values(&step["inputs"], inputs, "action inputs")?;
            values(&step["state"], &spec["state"], "expected state")?;
            number(&step["expected"], &spec["output"], "Expected output")?;
        }
        for other in prior {
            check_shared_steps(row, other)?;
        }
    }
    Ok(())
}

pub(super) fn plan(spec: &Value) -> Value {
    let cases = items(&spec["examples"])
        .iter()
        .map(|row| {
            let steps: Vec<_> = items(&row["steps"])
                .iter()
                .map(|step| json!({"action": step["action"], "inputs": step["inputs"]}))
                .collect();
            json!({"id": row["id"], "initial": row["initial"], "steps": steps})
        })
        .collect();
    let mut result = json!({});
    for &key in INTERFACE {
        result[key] = spec[key].clone();
    }
    result["cases"] = Value::Array(cases);
    result
}

type Cases<'a> = BTreeMap<&'a str, &'a Value>;

// Check the complete call history before comparing or revealing any answers.
fn observations(
    spec: &Value,
    cases: &Cases<'_>,
    (target, file): (&str, &str),
) -> Result<BTreeMap<String, Value>> {
    require(
        !target.is_empty(),
        "Select a workflow target with --target.",
    )?;
    let mut report = read_json(file)?;
    exact(
        &report,
        &[INTERFACE, &["target", "results"]].concat(),
        "workflow report",
    )?;
    require(report["target"] == target, "Wrong measurement target.")?;
    require(
        INTERFACE.iter().all(|&key| report[key] == spec[key]),
        "Check workflow version, operation, revision, ranges and actions.",
    )?;
    let rows = report["results"]
        .as_array_mut()
        .filter(|rows| rows.len() == cases.len())
        .ok_or("Provide exactly one result per scenario.")?;
    let mut results = BTreeMap::new();
    for row in rows {
        exact(
            row,
            &["id", "initial", "actual", "steps"],
            "workflow result",
        )?;
        let id = row["id"].as_str().unwrap_or_default();
        let example = cases
            .get(id)
            .filter(|_| !results.contains_key(id))
            .ok_or("Unknown or repeated scenario ID.")?;
        require(
            row["initial"] == example["initial"],
            format!("Different initial state for {id}."),
        )?;
        number(&row["actual"], &spec["output"], "Initial output")?;
        let steps = items(&row["steps"]);
        let calls = items(&example["steps"]);
        require(
            steps.len() == calls.len(),
            format!("Different step count for {id}."),
        )?;
        for (index, (step, call)) in steps.iter().zip(calls).enumerate() {
            let label = format!("{id} step {}", index + 1);
            exact(step, &["action", "inputs", "state", "actual"], &label)?;
            require(
                step["action"] == call["action"] && step["inputs"] == call["inputs"],
                format!("Different action or inputs for {label}."),
            )?;
            values(&step["state"], &spec["state"], &label)?;
            number(&step["actual"], &spec["output"], &format!("{label} output"))?;
        }
        results.insert(id.to_owned(), row.take());
    }
    Ok(results)
}

fn snapshot(row: &Value, step: usize) -> Value {
    let (state, value) = if step == 0 {
        (&row["initial"], row)
    } else {
        let call = &row["steps"][step - 1];
        (&call["state"], call)
    };
    json!({"state": state, "output": value.get("expected").unwrap_or(&value["actual"])})
}

pub(super) fn check(spec: &Value, reports: &[(&str, &str)]) -> Result<(u8, Value)> {
    let cases = cases(spec);
    let (first, second) = match reports {
        [first] => (*first, None),
        [first, second] => (*first, Some(*second)),
        _ => return Err("Select a workflow target with --target.".into()),
    };
    let source = observations(spec, &cases, first)?;
    let candidate = second
        .map(|report| observations(spec, &cases, report))
        .transpose()?;
    let mut result = match second {
        Some((target, _)) => json!({"sourceTarget": first.0, "candidateTarget": target}),
        None => json!({"target": first.0}),
    };
    let mut mismatches = Vec::new();
    for (&id, row) in &cases {
        for step in 0..=items(&row["steps"]).len() {
            let expected = snapshot(row, step);
            let before = snapshot(&source[id], step);
            let after = candidate.as_ref().map(|rows| snapshot(&rows[id], step));
            if before == expected && after.as_ref().is_none_or(|v| *v == expected) {
                continue;
            }
            let mut difference = json!({"id": id, "step": step});
            if step > 0 {
                let call = &row["steps"][step - 1];
                difference["action"] = call["action"].clone();
                difference["inputs"] = call["inputs"].clone();
            }
            difference["expected"] = expected;
            if let Some(after) = after {
                difference["source"] = before;
                difference["candidate"] = after;
            } else {
                difference["actual"] = before;
            }
            mismatches.push(difference);
        }
    }
    if mismatches.is_empty() {
        result["state"] = json!("examples-match");
        result["examples"] = json!(cases.len());
        Ok((0, result))
    } else {
        result["state"] = json!("mismatch");
        result["mismatches"] = Value::Array(mismatches);
        Ok((4, result))
    }
}
