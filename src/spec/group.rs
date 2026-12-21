//! Check explicit single-call specs independently, even if one is invalid.
use super::{read_json, single, Options};
use serde_json::{json, Value};

fn inspect(opt: Options<'_>) -> Value {
    let mut item = json!({
        "file":"invalid", "report":"skipped", "passed":[], "failed":[], "skipped":[]
    });
    let Ok(spec) = read_json(opt.file).and_then(|spec| {
        single::validate(&spec)?;
        Ok(spec)
    }) else {
        // Keep untrusted file contents, including invalid IDs, out of the summary.
        item["message"] =
            json!("Check this spec separately. Use a single-call spec (versions 1–3).");
        return item;
    };
    item["file"] = json!("valid");
    item["operation"] = spec["operation"].clone();
    item["revision"] = spec["revision"].clone();
    let mut ids: Vec<_> = spec["examples"]
        .as_array()
        .expect("validated examples")
        .iter()
        .map(|example| example["id"].clone())
        .collect();
    let Some((target, _)) = opt.reports.first() else {
        item["skipped"] = Value::Array(ids);
        return item;
    };
    item["target"] = json!(target);
    // Use the same validated spec for IDs and replay. Never reopen it to make a plan.
    match single::check(&spec, &opt.reports) {
        Ok((code, mut reply)) => {
            item["report"] = reply["state"].take();
            if code == 4 {
                let failed = reply["failed"].as_array().expect("single-call failures");
                ids.retain(|id| !failed.contains(id));
                item["failed"] = reply["failed"].take();
            }
            item["passed"] = Value::Array(ids);
        }
        Err(_) => {
            item["report"] = json!("invalid");
            item["message"] = json!("Check this report separately with --results and --target.");
            item["skipped"] = Value::Array(ids);
        }
    }
    item
}

pub(super) fn check(options: Vec<Options<'_>>) -> (u8, Value) {
    let checks: Vec<_> = options.into_iter().map(inspect).collect();
    let (code, state) = if checks
        .iter()
        .any(|item| item["file"] == "invalid" || item["report"] == "invalid")
    {
        (1, "invalid")
    } else if checks.iter().any(|item| item["report"] == "mismatch") {
        (4, "mismatch")
    } else {
        match checks
            .iter()
            .filter(|item| item["report"] == "skipped")
            .count()
        {
            0 => (0, "examples-match"),
            n if n == checks.len() => (0, "valid"),
            _ => (2, "partial"),
        }
    };
    (code, json!({"version":1, "state":state, "checks":checks}))
}
