//! Emit ordinary, readable .blasto. No interpreter or model ships in the app.
use crate::{
    case::{quote, Case},
    parser::Policy,
};
use std::fmt::Write;

type Fields = [(String, String)];

fn interface(fields: &Fields) -> String {
    fields
        .iter()
        .map(|(name, ty)| format!("{name}: {ty}; "))
        .collect()
}

fn object(fields: &Fields, values: &[String]) -> String {
    let pairs = fields
        .iter()
        .zip(values)
        .map(|((key, _), value)| format!("{key}: {value}"))
        .collect::<Vec<_>>();
    format!("{{ {} }}", pairs.join(", "))
}

fn evaluate(p: &Policy, out: &mut String) -> Result<(), String> {
    let scores: Vec<_> = p
        .rules
        .iter()
        .filter(|r| matches!(r.kind.as_str(), "minimize" | "maximize"))
        .collect();
    if scores.len() > 12 || p.rules.len() > 64 {
        return Err("use at most 64 rules including at most 12 preferences".into());
    }
    write!(
        out,
        "interface Verdict {{ id: string; status: string; failed: string; matched: string; "
    )
    .unwrap();
    for i in 0..scores.len() {
        write!(out, "score{i}: i64; ").unwrap();
    }
    out.push_str("}\n\nfunction evaluate(facts: Facts, choice: Choice, id: string): Verdict {\n    const failed: string[] = [];\n    const matched: string[] = [];\n");
    // Evaluate *all* rules before granting anything. A bad score on an
    // unselected or already rejected quote must also fail the request.
    let mut index = 0;
    for rule in &p.rules {
        let (label, expr) = (&rule.name, &rule.expr);
        match rule.kind.as_str() {
            "require" => writeln!(out, "    if (!({expr})) {{ failed.push(\"{label}\"); }}"),
            "allow" => writeln!(out, "    if ({expr}) {{ matched.push(\"{label}\"); }}"),
            _ => {
                let line = writeln!(
                    out,
                    "    const score{index}: i64 = {expr}; // {} {label}",
                    rule.kind
                );
                index += 1;
                line
            }
        }
        .unwrap();
    }
    out.push_str(r#"    const status = failed.length > 0 ? "rejected" : (matched.length > 0 ? "allowed" : "needs_approval");
    return { id, status, failed: failed.join(","), matched: matched.join(",")"#);
    for i in 0..scores.len() {
        write!(out, ", score{i}").unwrap();
    }
    out.push_str(" };\n}\n\nfunction better(candidate: Verdict, best: Verdict): boolean {\n");
    for (i, score) in scores.iter().enumerate() {
        let op = if score.kind == "minimize" { "<" } else { ">" };
        writeln!(out, "    if (candidate.score{i} !== best.score{i}) {{ return candidate.score{i} {op} best.score{i}; }}").unwrap();
    }
    out.push_str("    return false;\n}\n\n");
    Ok(())
}

// No second parser for data. Emit validated literals as compact JSON and
// let Blasto's bounded typed array reader check them on every target.
fn array(fields: &Fields, case: &Case) -> Result<String, String> {
    let keys = fields
        .iter()
        .map(|(k, _)| quote(k))
        .collect::<Result<Vec<_>, _>>()?;
    let rows = case
        .options
        .iter()
        .map(|(_, values)| {
            let row = keys
                .iter()
                .zip(values)
                .map(|(k, v)| format!("{k}:{v}"))
                .collect::<Vec<_>>()
                .join(",");
            format!("{{{row}}}")
        })
        .collect::<Vec<_>>()
        .join(",");
    quote(&format!("[{rows}]"))
}

fn data(p: &Policy, case: &Case, sweep: bool) -> Result<String, String> {
    let ids = case
        .options
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>();
    let mut order = (0..ids.len()).collect::<Vec<_>>();
    order.sort_by_key(|i| ids[*i]);
    let ids = quote(&serde_json::to_string(&ids).unwrap())?;
    let order = quote(&serde_json::to_string(&order).unwrap())?;
    let choices = array(&p.options, case)?;
    let end = case.options.len() - 1;
    let results = format!(
        r#"function results(): string {{
    const ids: string[] = JSON.parse({ids});
    const choices: Choice[] = JSON.parse({choices});
    const facts = trustedFacts();
    const rows: Verdict[] = [];
    for (let i: u32 = 0; i < ids.length; i++) {{
        rows.push(evaluate(facts, choices[i], ids[i]));
    }}
    return JSON.stringify(rows);
}}

"#
    );
    if sweep {
        return Ok(results);
    }
    Ok(format!(
        r#"{results}@GET("/api/decision", "status", choice <= {end})
function decision(choice: u32): string {{
    const rows: Verdict[] = JSON.parse(results());
    return rows[choice].status;
}}

@GET("/api/preferred", "choice")
function preferred(): string {{
    const rows: Verdict[] = JSON.parse(results());
    const order: u32[] = JSON.parse({order});
    let best = rows[0];
    let winners = "";
    for (const i of order) {{
        const item = rows[i];
        if (item.status === "allowed") {{
            if (winners === "" || better(item, best)) {{
                winners = item.id;
                best = item;
            }} else if (!better(best, item)) {{
                winners = winners + "," + item.id;
            }}
        }}
    }}
    return winners;
}}

function main(): void {{
    const winners = preferred();
    console.log(results());
    console.log(winners);
}}
"#
    ))
}

pub fn generate(
    p: &Policy,
    case: &Case,
    sweep: Option<(&str, &str, u32)>,
) -> Result<String, String> {
    let (fields, values) = if p.facts.is_empty() {
        ("unused: boolean; ".into(), "{ unused: true }".into())
    } else {
        (interface(&p.facts), object(&p.facts, &case.facts))
    };
    let mut out = format!("// Generated from {}. Edit the reviewed agreement and case.\ninterface Facts {{ {fields}}}\ninterface Choice {{ {}}}\nfunction trustedFacts(): Facts {{ return {values}; }}\n\n", p.name, interface(&p.options));
    evaluate(p, &mut out)?;
    out.push_str(&data(p, case, sweep.is_some())?);
    if let Some((id, field, end)) = sweep {
        let (_, values) = case
            .options
            .iter()
            .find(|(key, _)| key == id)
            .ok_or("unknown option ID")?;
        let column = p
            .options
            .iter()
            .position(|(name, ty)| name == field && ty == "i64")
            .ok_or("choose an integer option field")?;
        let mut sample = values.clone();
        sample[column] = "i64(value)".into();
        let input = object(&p.options, &sample);
        writeln!(
            out,
            r#"function main(): void {{
    // Check every original option before varying a single price.
    const original = results();
    const facts = trustedFacts();
    for (let value: u32 = 0; value <= {end}; value++) {{
        const item: Choice = {input};
        const row = evaluate(facts, item, "{id}");
        console.log(row.status);
    }}
}}"#
        )
        .unwrap();
    }
    Ok(out)
}
