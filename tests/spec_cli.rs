//! Run the installed command with only local JSON files and no tools on PATH.
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Work(PathBuf);

impl Work {
    fn new(fixtures: &[&str]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "blasto spec {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
        for name in fixtures {
            fs::write(dir.join(name), fs::read(source.join(name)).unwrap()).unwrap();
        }
        Self(dir)
    }

    fn read(&self, name: &str) -> Value {
        serde_json::from_slice(&fs::read(self.0.join(name)).unwrap()).unwrap()
    }

    fn write(&self, name: &str, data: &Value) {
        fs::write(self.0.join(name), serde_json::to_vec(data).unwrap()).unwrap();
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
        cmd.current_dir(&self.0)
            .env_clear()
            .env("PATH", "")
            .arg("spec");
        cmd
    }

    #[track_caller]
    fn run(&self, code: i32, args: &[&str]) -> Value {
        let out = self.command().arg("check").args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    #[track_caller]
    fn check(&self, code: i32, args: &[&str]) -> Value {
        let reply = self.run(code, args);
        if code == 1 {
            assert_eq!(reply["state"], "invalid", "{args:?}: {reply}");
            assert!(reply["message"].as_str().is_some_and(|s| !s.is_empty()));
            assert_eq!(reply.as_object().unwrap().len(), 2, "{args:?}: {reply}");
        }
        reply
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn standalone_check_and_plans_expose_only_the_interface_and_calls() {
    let work = Work::new(&["room.blastospec", "cart.blastospec", "catalog.blastospec"]);
    let help = work.command().arg("--help").output().unwrap();
    assert!(help.status.success(), "{help:?}");
    let text = String::from_utf8(help.stdout).unwrap();
    for option in [
        "spec check",
        "--against",
        "--plan",
        "--results",
        "--target",
        "--proposal",
        "--compare",
        "--also",
    ] {
        assert!(text.contains(option), "{text}");
    }
    let valid = json!({"state":"valid", "examples":2});
    assert_eq!(work.check(0, &["room.blastospec"]), valid);
    assert_eq!(work.check(0, &["room.blastospec", "--json"]), valid);
    for (name, version) in [
        ("room.blastospec", 2),
        ("cart.blastospec", 2),
        ("catalog.blastospec", 3),
    ] {
        let spec = work.read(name);
        let cases: Vec<_> = spec["examples"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| json!({"id":row["id"], "inputs":row["inputs"]}))
            .collect();
        assert_eq!(
            work.check(0, &[name, "--plan"]),
            json!({
                "version":version, "operation":spec["operation"], "revision":spec["revision"],
                "inputs":spec["inputs"], "output":spec["output"], "cases":cases
            })
        );
    }
}

#[test]
fn describe_reads_a_spec_without_tools_on_path() {
    let work = Work::new(&["room.blastospec"]);
    let out = work
        .command()
        .args(["describe", "room.blastospec"])
        .output()
        .unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Show how many seats are left in a five-seat class."));
    assert!(text.contains("Before anyone signs up, all five seats are available."));
}

#[test]
fn describe_has_its_own_help_and_leaves_check_messages_unchanged() {
    let work = Work::new(&[]);
    let text = |args: &[&str]| {
        let out = work.command().args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let check = text(&["check", "--help"]);
    assert!(
        check.ends_with("\nNothing here runs your app, calls a model or approves a decision.\n")
    );
    assert!(!check.contains("describe"), "{check}");
    let all = text(&["--help"]);
    let describe = text(&["describe", "--help"]);
    let ask = text(&["ask", "--help"]);
    for option in [
        "spec describe",
        "--language",
        "--out",
        "--ai",
        "offline by default",
    ] {
        assert!(all.contains(option), "{all}");
        assert!(describe.contains(option), "{describe}");
    }
    for option in ["spec ask", "--question", "--json", "never calls a model"] {
        assert!(all.contains(option), "{all}");
        assert!(ask.contains(option), "{ask}");
    }
    assert!(!check.contains("ask"), "{check}");
    let reply = work.check(1, &[]);
    let message = reply["message"].as_str().unwrap();
    assert!(message.starts_with("Usage: blasto spec check SPEC"));
    assert!(!message.contains("describe"), "{message}");
    // Mistakes in describe are plain text, away from the description on stdout.
    let out = work.command().arg("describe").output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("There is no spec folder here"));
}

#[test]
fn invalid_options_return_json_and_exit_one() {
    let work = Work::new(&[
        "room.blastospec",
        "room-results-v2.json",
        "room-proposal.json",
    ]);
    for args in [
        &[][..],
        &["--plan"],
        &["room.blastospec", "--against"],
        &["room.blastospec", "--apply"],
        &["room.blastospec", "--plan", "--plan"],
        &["room.blastospec", "--target", "python"],
        &["room.blastospec", "--json", "--json"],
        &[
            "room.blastospec",
            "--plan",
            "--proposal",
            "room-proposal.json",
        ],
        &[
            "room.blastospec",
            "--results",
            "room-results-v2.json",
            "--target",
            "python",
            "--plan",
        ],
        &[
            "room.blastospec",
            "--compare",
            "python",
            "room-results-v2.json",
            "other",
        ],
        &[
            "room.blastospec",
            "--compare",
            "python",
            "room-results-v2.json",
            "python",
            "room-results-v2.json",
        ],
    ] {
        work.check(1, args);
    }
}

#[test]
fn grouped_specs_require_an_explicit_target_for_each_report_and_no_other_modes() {
    let work = Work::new(&["room.blastospec", "catalog.blastospec"]);
    work.check(1, &["room.blastospec", "--also"]);
    work.check(
        1,
        &["room.blastospec", "--also", "--also", "catalog.blastospec"],
    );
    work.check(
        1,
        &[
            "room.blastospec",
            "--json",
            "--also",
            "catalog.blastospec",
            "--json",
        ],
    );
    for flags in [
        &["--plan"][..],
        &["--against", "base"],
        &["--proposal", "draft"],
        &["--compare", "old", "a", "new", "b"],
        &["--target", "python"],
        &["--results", "report"],
        &[
            "--results",
            "report",
            "--target",
            "python",
            "--target",
            "other",
        ],
        &["--target", "python", "--results", "a", "--results", "b"],
    ] {
        work.check(
            1,
            &[
                &["room.blastospec"],
                flags,
                &["--also", "catalog.blastospec"],
            ]
            .concat(),
        );
        work.check(
            1,
            &[&["room.blastospec", "--also", "catalog.blastospec"], flags].concat(),
        );
        let third = &[
            "room.blastospec",
            "--also",
            "catalog.blastospec",
            "--also",
            "cart.blastospec",
        ];
        work.check(1, &[third, flags].concat());
    }
}

#[test]
fn at_most_eight_checks_can_share_one_command() {
    let work = Work::new(&["room.blastospec"]);
    let mut args = vec!["room.blastospec"];
    for _ in 1..8 {
        args.extend(["--also", "room.blastospec"]);
    }
    let valid = work.run(0, &args);
    assert_eq!(valid["state"], "valid");
    let checks = valid["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 8);
    for item in checks {
        assert_eq!(item["skipped"], json!(["start", "two"]));
    }
    args.extend(["--also", "room.blastospec"]);
    assert_eq!(
        work.check(1, &args)["message"],
        "Check at most 8 specs together."
    );
}

#[test]
fn paired_checks_replay_each_report_and_keep_invalid_data_out_of_the_summary() {
    let work = Work::new(&[
        "room.blastospec",
        "room-results-v2.json",
        "catalog.blastospec",
        "catalog-results.json",
        "class-flow.blastospec",
    ]);
    let room = &[
        "room.blastospec",
        "--target",
        "python",
        "--results",
        "room-results-v2.json",
    ][..];
    let catalog = &[
        "catalog.blastospec",
        "--results",
        "catalog-results.json",
        "--target",
        "python",
    ][..];
    let args = [room, &["--also"], catalog, &["--json"]].concat();
    let matched = work.run(0, &args);
    assert_eq!(matched["checks"][0]["passed"], json!(["start", "two"]));
    assert_eq!(
        matched["checks"][1]["passed"],
        json!(["item-1", "item-2", "item-3"])
    );

    let mut report = work.read("catalog-results.json");
    report["results"][2]["actual"] = json!(0);
    work.write("catalog-results.json", &report);
    let mismatch = work.run(4, &[&["room.blastospec", "--also"], catalog].concat());
    assert_eq!(mismatch["state"], "mismatch");
    assert_eq!(mismatch["checks"][0]["skipped"], json!(["start", "two"]));
    assert_eq!(
        mismatch["checks"][1]["failed"],
        work.check(4, catalog)["failed"]
    );

    let mut invalid = work.read("room-results-v2.json");
    invalid["results"][1]["inputs"]["guests"] = json!("private input");
    work.write("room-results-v2.json", &invalid);
    let both = work.run(1, &args);
    assert_eq!(both["state"], "invalid");
    assert_eq!(both["checks"][0]["report"], "invalid");
    assert_eq!(both["checks"][0]["skipped"], json!(["start", "two"]));
    assert_eq!(both["checks"][1], mismatch["checks"][1]);
    assert!(!both.to_string().contains("private"));

    let mut bad = work.read("room.blastospec");
    bad["examples"][0]["id"] = json!("private-id");
    bad["examples"][0]["expected"] = json!(6);
    work.write("private.json", &bad);
    fs::write(work.0.join("large.json"), vec![b' '; 65537]).unwrap();
    for file in [
        "private.json",
        "large.json",
        "class-flow.blastospec",
        "missing-private.json",
        ".",
    ] {
        let result = work.run(
            1,
            &[catalog, &["--also", file, "--also", "room.blastospec"]].concat(),
        );
        assert_eq!(result["state"], "invalid");
        assert_eq!(result["checks"][0], mismatch["checks"][1]);
        assert_eq!(result["checks"][2]["skipped"], json!(["start", "two"]));
        assert_eq!(result["checks"][1]["file"], "invalid");
        assert_eq!(result["checks"][1]["skipped"], json!([]));
        assert!(!result.to_string().contains("private"));
    }
}

#[test]
fn files_must_be_regular_bounded_utf8_with_unique_keys_and_unsigned_integers() {
    let work = Work::new(&["room.blastospec"]);
    let file = work.0.join("input.json");
    let room = work.read("room.blastospec").to_string();
    for raw in ["-0", "3.0", "3e0", r#"2,"exp\u0065cted":3"#] {
        let bad = room.replace(r#""expected":3"#, &format!(r#""expected":{raw}"#));
        fs::write(&file, bad).unwrap();
        work.check(1, &["input.json"]);
    }
    let mut bytes = room.as_bytes().to_vec();
    bytes[room.find("Before").unwrap()] = 0xff;
    fs::write(&file, bytes).unwrap();
    work.check(1, &["input.json"]);
    let mut padded = room.into_bytes();
    padded.resize(65536, b' ');
    fs::write(&file, &padded).unwrap();
    work.check(0, &["input.json"]);
    padded.push(b' ');
    fs::write(&file, padded).unwrap();
    work.check(1, &["input.json"]);
    work.check(1, &["."]);
    work.check(1, &["missing.json"]);
    work.check(1, &["room.blastospec", "--against", "./room.json"]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("room.blastospec", work.0.join("link.json")).unwrap();
        work.check(1, &["link.json"]);
    }
    #[cfg(any(unix, windows))]
    {
        fs::hard_link(work.0.join("room.blastospec"), work.0.join("alias.json")).unwrap();
        work.check(1, &["room.blastospec", "--against", "alias.json"]);
    }
}

#[test]
fn spec_limits_are_inclusive_and_examples_must_be_unambiguous() {
    let work = Work::new(&["room.blastospec"]);
    let mut spec = work.read("room.blastospec");
    spec["purpose"] = json!("a".repeat(240));
    spec["revision"] = json!(u32::MAX);
    spec["inputs"]["guests"]["max"] = json!(u32::MAX);
    spec["examples"] = Value::Array((0..64).map(|i| json!({
        "id":format!("case-{i}"), "rule":"Count guests.", "inputs":{"guests":i}, "expected":0
    })).collect());
    work.write("limit.json", &spec);
    assert_eq!(work.check(0, &["limit.json"])["examples"], 64);
    for (path, value) in [
        ("/purpose", json!("a".repeat(241))),
        ("/purpose", json!("hidden\u{202e}")),
        ("/revision", json!(0)),
        ("/inputs/guests/max", json!(4294967296_u64)),
        ("/examples/1/id", json!("case-0")),
        ("/examples/1/inputs", json!({"guests":0})),
        ("/examples/1/inputs", json!({"guests":1, "extra":0})),
        ("/examples/1/expected", json!(6)),
        ("/examples/1/expected", json!(false)),
    ] {
        let mut bad = spec.clone();
        *bad.pointer_mut(path).unwrap() = value;
        work.write("bad.json", &bad);
        work.check(1, &["bad.json"]);
    }
    spec["examples"].as_array_mut().unwrap().push(json!({
        "id":"extra","rule":"Another case.", "inputs":{"guests":64}, "expected":0
    }));
    work.write("bad.json", &spec);
    work.check(1, &["bad.json"]);
}

#[test]
fn baseline_review_precedes_results_and_keeps_answers_out_of_plans_and_proposals() {
    let files = [
        "room.blastospec",
        "room-proposal.json",
        "candidate.json",
        "report.json",
    ];
    let work = Work::new(&files[..2]);
    let mut spec = work.read("room.blastospec");
    spec["examples"].as_array_mut().unwrap().reverse();
    work.write("candidate.json", &spec);
    work.check(0, &["candidate.json", "--against", "room.blastospec"]);
    spec["examples"][0]["expected"] = json!(4);
    spec["examples"][0]["rule"] = json!("Private decision.");
    work.write("candidate.json", &spec);
    fs::write(work.0.join("report.json"), "{").unwrap();
    let snapshot = || files.map(|name| fs::read(work.0.join(name)).unwrap());
    let before = snapshot();
    let review = |extra: &[&str]| {
        let mut args = vec!["candidate.json", "--against", "room.blastospec"];
        args.extend_from_slice(extra);
        work.check(3, &args)
    };
    assert_eq!(
        review(&["--results", "report.json", "--target", "python"]),
        json!({
            "state":"review-needed", "changes":[
                "Changed example two from (guests=2 → 3) to (guests=2 → 4).",
                "Changed rule text for example two."
            ]
        })
    );
    assert_eq!(review(&["--plan"]), json!({"state":"review-needed"}));
    assert_eq!(
        review(&["--proposal", "room-proposal.json"]),
        json!({
            "state":"review-needed", "scenario":"full", "changes":["Review the baseline changes separately."]
        })
    );
    work.check(
        1,
        &[
            "candidate.json",
            "--results",
            "report.json",
            "--target",
            "python",
        ],
    );
    work.check(
        1,
        &[
            "candidate.json",
            "--against",
            "room.blastospec",
            "--proposal",
            "report.json",
        ],
    );
    assert_eq!(snapshot(), before);
    assert_eq!(fs::read_dir(&work.0).unwrap().count(), files.len());
}

#[test]
fn proposals_can_only_ask_new_unanswered_questions() {
    let work = Work::new(&["room.blastospec", "room-proposal.json"]);
    let args = ["room.blastospec", "--proposal", "room-proposal.json"];
    assert_eq!(
        work.check(3, &args),
        json!({
            "state":"review-needed", "scenario":"full", "changes":[]
        })
    );
    let draft = work.read("room-proposal.json");
    for (field, value) in [
        ("expected", json!(0)),
        ("approved", json!(true)),
        ("revision", json!(2)),
        ("scenario", json!("start")),
        ("inputs", json!({"guests":2})),
        ("inputs", json!({"guests":6})),
        ("question", json!(" ")),
    ] {
        let mut bad = draft.clone();
        bad[field] = value;
        work.write("room-proposal.json", &bad);
        work.check(1, &args);
    }
}

#[test]
fn measured_reports_pin_the_target_interface_and_arguments() {
    let work = Work::new(&[
        "room.blastospec",
        "room-results-v2.json",
        "room-results.json",
    ]);
    let legacy = work
        .command()
        .args(["check", "room.blastospec", "--results", "room-results.json"])
        .output()
        .unwrap();
    assert!(legacy.status.success(), "{legacy:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&legacy.stdout).unwrap(),
        json!({"state":"examples-match","examples":2})
    );
    assert!(String::from_utf8_lossy(&legacy.stderr).contains("by ID only"));
    work.check(
        1,
        &[
            "room.blastospec",
            "--results",
            "room-results.json",
            "--target",
            "python",
        ],
    );
    work.check(1, &["room.blastospec", "--results", "room-results-v2.json"]);

    let args = [
        "room.blastospec",
        "--target",
        "python",
        "--results",
        "measured.json",
        "--json",
    ];
    let mut report = work.read("room-results-v2.json");
    report["results"].as_array_mut().unwrap().reverse();
    work.write("measured.json", &report);
    assert_eq!(
        work.check(0, &args),
        json!({"state":"examples-match","target":"python","examples":2})
    );
    for (path, value) in [
        ("/version", json!(1)),
        ("/revision", json!(2)),
        ("/target", json!("other")),
        ("/inputs/guests/max", json!(6)),
        ("/output/max", json!(6)),
        ("/results/0", report["results"][1].clone()),
        ("/results/0/actual", json!(6)),
        ("/results/0/inputs", json!({"guests":"private text"})),
    ] {
        let mut bad = report.clone();
        *bad.pointer_mut(path).unwrap() = value;
        work.write("measured.json", &bad);
        assert!(!work.check(1, &args)["message"]
            .as_str()
            .unwrap()
            .contains("private text"));
    }
    let mut missing = report.clone();
    missing["results"][1]["inputs"] = json!({"private": "private text"});
    work.write("measured.json", &missing);
    assert_eq!(
        work.check(1, &args)["message"],
        "Missing input guests for example start."
    );
    report["results"][0]["inputs"]["guests"] = json!(3);
    work.write("measured.json", &report);
    assert_eq!(
        work.check(1, &args)["message"],
        "Different inputs for example two. Report used guests=3, spec requires guests=2."
    );
}

#[test]
fn units_are_part_of_the_reviewed_decision() {
    let work = Work::new(&["cart.blastospec"]);
    let mut cart = work.read("cart.blastospec");
    cart["output"]["unit"] = json!("dollars");
    work.write("edited.json", &cart);
    assert_eq!(
        work.check(3, &["edited.json", "--against", "cart.blastospec"])["changes"],
        json!(["Changed output from 0 through 4294967295 cents to 0 through 4294967295 dollars."])
    );
    cart["inputs"]["price"]
        .as_object_mut()
        .unwrap()
        .remove("unit");
    work.write("edited.json", &cart);
    work.check(1, &["edited.json"]);
}

#[test]
fn missing_is_explicit_and_distinct_from_zero() {
    let work = Work::new(&["catalog.blastospec", "catalog-results.json"]);
    let args = [
        "catalog.blastospec",
        "--results",
        "catalog-results.json",
        "--target",
        "python",
    ];
    work.check(0, &args);
    let mut report = work.read("catalog-results.json");
    for bad in [
        json!(null),
        json!({"missing":false}),
        json!({"missing":true,"value":0}),
    ] {
        report["results"][2]["actual"] = bad;
        work.write("catalog-results.json", &report);
        work.check(1, &args);
    }
    report["results"][2]["actual"] = json!(0);
    report["results"][1]["actual"] = json!({"missing":true});
    report["results"].as_array_mut().unwrap().reverse();
    work.write("catalog-results.json", &report);
    assert_eq!(
        work.check(4, &args),
        json!({"state":"mismatch","target":"python","failed":["item-2","item-3"]})
    );
    let mut catalog = work.read("catalog.blastospec");
    catalog["output"]["allowMissing"] = json!(false);
    work.write("catalog.blastospec", &catalog);
    work.check(1, &["catalog.blastospec"]);
}

#[test]
fn comparisons_check_both_reports_before_showing_differences_even_for_shared_errors() {
    let work = Work::new(&["catalog.blastospec", "catalog-results.json"]);
    let args = [
        "catalog.blastospec",
        "--compare",
        "sqlite",
        "old.json",
        "python",
        "new.json",
    ];
    let mut new = work.read("catalog-results.json");
    let mut old = new.clone();
    old["target"] = json!("sqlite");
    old["results"].as_array_mut().unwrap().reverse();
    work.write("old.json", &old);
    work.write("new.json", &new);
    assert_eq!(
        work.check(0, &args),
        json!({
            "state":"examples-match", "sourceTarget":"sqlite", "candidateTarget":"python", "examples":3
        })
    );
    old["results"][2]["actual"] = json!(400);
    new["results"][0]["actual"] = json!(400);
    new["results"][2]["actual"] = json!(0);
    work.write("old.json", &old);
    work.write("new.json", &new);
    assert_eq!(
        work.check(4, &args),
        json!({
            "state":"mismatch", "sourceTarget":"sqlite", "candidateTarget":"python",
            "mismatches":[
                {"id":"item-1","inputs":{"item":1},"expected":500,"source":400,"candidate":400},
                {"id":"item-3","inputs":{"item":3},"expected":{"missing":true},"source":{"missing":true},"candidate":0}
            ]
        })
    );
    new["results"][2]["inputs"]["item"] = json!(2);
    work.write("new.json", &new);
    work.check(1, &args);
}

#[test]
fn workflow_prefixes_must_agree_and_complete_paths_cannot_repeat() {
    let work = Work::new(&["class-flow.blastospec", "room-proposal.json"]);
    work.check(
        1,
        &["class-flow.blastospec", "--proposal", "room-proposal.json"],
    );
    let mut spec = work.read("class-flow.blastospec");
    let first = spec["examples"][0].clone();
    spec["examples"][1] = first;
    spec["examples"][1]["id"] = json!("copy");
    let check = |code, spec: &Value| {
        work.write("flow.json", spec);
        work.check(code, &["flow.json"]);
    };
    check(1, &spec);
    spec["examples"][1]["steps"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    check(0, &spec);
    spec["examples"][1]["steps"][0]["state"]["guests"] = json!(2);
    check(1, &spec);
    let reset = spec["examples"][0]["steps"][3].clone();
    spec["examples"][1]["steps"] = Value::Array(vec![reset.clone(); 32]);
    check(0, &spec);
    spec["examples"][1]["steps"]
        .as_array_mut()
        .unwrap()
        .push(reset);
    check(1, &spec);
}

#[test]
fn workflows_check_the_initial_output_and_every_step_even_after_a_reset() {
    let work = Work::new(&["cart-flow.blastospec"]);
    let mut spec = work.read("cart-flow.blastospec");
    spec["examples"].as_array_mut().unwrap().truncate(1);
    work.write("flow.json", &spec);
    let interface = json!({
        "version":4,"operation":"cart.line.v1","revision":1,
        "state":spec["state"],"actions":spec["actions"],"output":spec["output"]
    });
    let mut plan = interface.clone();
    plan["cases"] = json!([{
        "id":"mugs","initial":{"price":500,"quantity":0},"steps":[
            {"action":"add","inputs":{"count":3}},
            {"action":"remove","inputs":{"count":1}},
            {"action":"clear","inputs":{}}
        ]
    }]);
    assert_eq!(work.check(0, &["flow.json", "--plan"]), plan);

    let mut report = interface;
    report["target"] = json!("old");
    report["results"] = json!([{
        "id":"mugs","initial":{"price":500,"quantity":0},"actual":0,"steps":[
            {"action":"add","inputs":{"count":3},"state":{"price":500,"quantity":3},"actual":1500},
            {"action":"remove","inputs":{"count":1},"state":{"price":500,"quantity":2},"actual":1000},
            {"action":"clear","inputs":{},"state":{"price":500,"quantity":0},"actual":0}
        ]
    }]);
    work.write("old.json", &report);
    report["target"] = json!("new");
    work.write("new.json", &report);
    let single = ["flow.json", "--results", "new.json", "--target", "new"];
    let both = [
        "flow.json",
        "--compare",
        "old",
        "old.json",
        "new",
        "new.json",
    ];
    work.check(0, &single);
    work.check(0, &both);
    report["results"][0]["steps"][1]["state"]["quantity"] = json!(3);
    work.write("new.json", &report);
    let correct = json!({"state":{"price":500,"quantity":2},"output":1000});
    let broken = json!({"state":{"price":500,"quantity":3},"output":1000});
    assert_eq!(
        work.check(4, &both)["mismatches"],
        json!([{
            "id":"mugs","step":2,"action":"remove","inputs":{"count":1},
            "expected":correct,"source":correct,"candidate":broken
        }])
    );
    report["results"][0]["actual"] = json!(500);
    work.write("new.json", &report);
    assert_eq!(
        work.check(4, &single)["mismatches"],
        json!([
            {"id":"mugs","step":0,
                "expected":{"state":{"price":500,"quantity":0},"output":0},
                "actual":{"state":{"price":500,"quantity":0},"output":500}},
            {"id":"mugs","step":2,"action":"remove","inputs":{"count":1},"expected":correct,"actual":broken}
        ])
    );
    report["results"][0]["steps"][1]["inputs"]["count"] = json!(2);
    work.write("new.json", &report);
    work.check(1, &both);
}
