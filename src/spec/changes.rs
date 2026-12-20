//! Compare validated specs. Never copy free-form purpose or rule text into a report.
use super::data::cases;
use serde_json::Value;
use std::collections::BTreeSet;

fn range(value: &Value) -> String {
    let mut text = format!("{} through {}", value["min"], value["max"]);
    if let Some(unit) = value["unit"].as_str() {
        text.push(' ');
        text.push_str(unit);
    }
    if let Some(missing) = value["allowMissing"].as_bool() {
        text.push_str(if missing { " or missing" } else { " only" });
    }
    text
}

fn pairs(values: &Value, format: fn(&Value) -> String, empty: &str) -> String {
    let fields = values.as_object().unwrap();
    if fields.is_empty() {
        return empty.into();
    }
    // Field names and IDs are ASCII, so lexical order matches the spec checker.
    let mut names: Vec<_> = fields.keys().collect();
    names.sort_unstable();
    names
        .into_iter()
        .map(|name| format!("{name}={}", format(&fields[name])))
        .collect::<Vec<_>>()
        .join(", ")
}

fn example(row: &Value) -> String {
    let inputs = pairs(&row["inputs"], Value::to_string, "no inputs");
    let expected = &row["expected"];
    if expected["missing"] == true {
        format!("({inputs} → missing)")
    } else {
        format!("({inputs} → {expected})")
    }
}

fn start(row: &Value) -> String {
    let initial = pairs(&row["initial"], Value::to_string, "");
    format!("({initial} → {})", row["expected"])
}

fn step(row: &Value) -> String {
    let action = row["action"].as_str().unwrap();
    let inputs = pairs(&row["inputs"], Value::to_string, "");
    let state = pairs(&row["state"], Value::to_string, "");
    format!("{action}({inputs}) → {state}, output {}", row["expected"])
}

fn changed(label: &str, before: &Value, after: &Value, format: fn(&Value) -> String) -> String {
    format!(
        "Changed {label} from {} to {}.",
        format(before),
        format(after)
    )
}

fn compare_names(
    changes: &mut Vec<String>,
    label: &str,
    before: &Value,
    after: &Value,
    format: fn(&Value) -> String,
) {
    let before = before.as_object().unwrap();
    let after = after.as_object().unwrap();
    let names: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    for name in names {
        let field = format!("{label} {name}");
        match (before.get(name), after.get(name)) {
            (None, Some(new)) => changes.push(format!("Added {field} ({}).", format(new))),
            (Some(old), None) => changes.push(format!("Removed {field} ({}).", format(old))),
            (Some(old), Some(new)) if old != new => changes.push(changed(&field, old, new, format)),
            _ => {}
        }
    }
}

fn compare_scenario(changes: &mut Vec<String>, id: &str, before: &Value, after: &Value) {
    if before["rule"] != after["rule"] {
        changes.push(format!("Changed rule text for scenario {id}."));
    }
    if before["initial"] != after["initial"] || before["expected"] != after["expected"] {
        changes.push(changed(
            &format!("starting values for {id}"),
            before,
            after,
            start,
        ));
    }
    let old = before["steps"].as_array().unwrap();
    let new = after["steps"].as_array().unwrap();
    for i in 0..old.len().max(new.len()) {
        let label = format!("{id} step {}", i + 1);
        match (old.get(i), new.get(i)) {
            (None, Some(b)) => changes.push(format!("Added {label} {}.", step(b))),
            (Some(a), None) => changes.push(format!("Removed {label} {}.", step(a))),
            (Some(a), Some(b)) if a != b => changes.push(changed(&label, a, b, step)),
            _ => {}
        }
    }
}

fn summary(id: &str, row: &Value, workflow: bool) -> String {
    if workflow {
        let count = row["steps"].as_array().unwrap().len();
        format!("scenario {id} with {count} steps")
    } else {
        format!("{id} {}", example(row))
    }
}

pub(super) fn describe_changes(baseline: &Value, spec: &Value) -> Vec<String> {
    let mut changes = Vec::new();
    for key in ["version", "operation", "revision"] {
        if baseline[key] != spec[key] {
            changes.push(changed(key, &baseline[key], &spec[key], |value| {
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
            }));
        }
    }
    if baseline["purpose"] != spec["purpose"] {
        changes.push("Changed purpose text.".into());
    }
    let workflow = spec["version"] == 4;
    if workflow != (baseline["version"] == 4) {
        changes.push("Review the switch between single calls and ordered actions.".into());
        return changes;
    }
    if workflow {
        compare_names(
            &mut changes,
            "state field",
            &baseline["state"],
            &spec["state"],
            range,
        );
        compare_names(
            &mut changes,
            "action",
            &baseline["actions"],
            &spec["actions"],
            |inputs| pairs(inputs, range, "no inputs"),
        );
    } else {
        compare_names(
            &mut changes,
            "input",
            &baseline["inputs"],
            &spec["inputs"],
            range,
        );
    }
    if baseline["output"] != spec["output"] {
        changes.push(changed(
            "output",
            &baseline["output"],
            &spec["output"],
            range,
        ));
    }

    // Match cases by ID, but keep each scenario's steps in the supplied order.
    let old = cases(baseline);
    let new = cases(spec);
    let ids: BTreeSet<_> = old.keys().chain(new.keys()).copied().collect();
    for id in ids {
        match (old.get(id), new.get(id)) {
            (None, Some(b)) => changes.push(format!("Added {}.", summary(id, b, workflow))),
            (Some(a), None) => changes.push(format!("Removed {}.", summary(id, a, workflow))),
            (Some(a), Some(b)) if workflow => compare_scenario(&mut changes, id, a, b),
            (Some(a), Some(b)) => {
                if a["inputs"] != b["inputs"] || a["expected"] != b["expected"] {
                    changes.push(changed(&format!("example {id}"), a, b, example));
                }
                if a["rule"] != b["rule"] {
                    changes.push(format!("Changed rule text for example {id}."));
                }
            }
            (None, None) => unreachable!(),
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reviews_examples_in_id_order_without_copying_text() {
        let base = json!({
            "version": 1, "operation": "room.v1", "revision": 1, "purpose": "Seats",
            "inputs": {"guests": {"min": 0, "max": 5}}, "output": {"min": 0, "max": 5},
            "examples": [
                {"id": "start", "inputs": {"guests": 0}, "expected": 5, "rule": "Empty"},
                {"id": "two", "inputs": {"guests": 2}, "expected": 3, "rule": "Two guests"}
            ]
        });
        let mut edit = base.clone();
        edit["examples"].as_array_mut().unwrap().reverse();
        assert!(describe_changes(&base, &edit).is_empty());
        edit["revision"] = json!(2);
        edit["purpose"] = json!("Untrusted purpose");
        edit["examples"][0]["rule"] = json!("Untrusted rule");
        edit["examples"][0]["inputs"]["guests"] = json!(3);
        edit["examples"][1] =
            json!({"id": "full", "inputs": {"guests": 5}, "expected": 0, "rule": "Full"});
        assert_eq!(
            describe_changes(&base, &edit),
            [
                "Changed revision from 1 to 2.",
                "Changed purpose text.",
                "Added full (guests=5 → 0).",
                "Removed start (guests=0 → 5).",
                "Changed example two from (guests=2 → 3) to (guests=3 → 3).",
                "Changed rule text for example two.",
            ]
        );
    }

    #[test]
    fn distinguishes_missing_from_zero_and_reports_policy_changes() {
        let base = json!({
            "version": 3, "operation": "price", "revision": 1, "purpose": "Price",
            "inputs": {}, "output": {"min": 0, "max": 100, "unit": "cents", "allowMissing": true},
            "examples": [{"id": "sample", "inputs": {}, "expected": {"missing": true}, "rule": "No price"}]
        });
        let mut edit = base.clone();
        edit["operation"] = json!("price.v2");
        edit["output"]["allowMissing"] = json!(false);
        edit["examples"][0]["expected"] = json!(0);
        assert_eq!(
            describe_changes(&base, &edit),
            [
                "Changed operation from price to price.v2.",
                "Changed output from 0 through 100 cents or missing to 0 through 100 cents only.",
                "Changed example sample from (no inputs → missing) to (no inputs → 0).",
            ]
        );
    }

    #[test]
    fn reviews_starting_values_and_ordered_steps_separately() {
        let before = json!({
            "id": "day", "rule": "Enter", "initial": {"guests": 0}, "expected": 5,
            "steps": [{"action": "enter", "inputs": {"count": 2}, "state": {"guests": 2}, "expected": 3}]
        });
        let after = json!({
            "id": "day", "rule": "Enter and reset", "initial": {"guests": 1}, "expected": 4,
            "steps": [
                {"action": "enter", "inputs": {"count": 2}, "state": {"guests": 3}, "expected": 2},
                {"action": "reset", "inputs": {}, "state": {"guests": 0}, "expected": 5}
            ]
        });
        let mut changes = Vec::new();
        compare_scenario(&mut changes, "day", &before, &after);
        assert_eq!(changes, [
            "Changed rule text for scenario day.",
            "Changed starting values for day from (guests=0 → 5) to (guests=1 → 4).",
            "Changed day step 1 from enter(count=2) → guests=2, output 3 to enter(count=2) → guests=3, output 2.",
            "Added day step 2 reset() → guests=0, output 5.",
        ]);
    }
}
