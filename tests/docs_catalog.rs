//! Compiler dumps for the documentation pipeline stay complete and deterministic.
use serde_json::Value;
use std::process::Command;

fn doc(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .arg("doc")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn stdlib_cli_errors_and_reference_dumps_are_complete() {
    let stdlib: Value = serde_json::from_str(&doc(&["--stdlib", "--json"])).unwrap();
    assert_eq!(stdlib["schema"], "blasto.stdlib.v1");
    let modules = stdlib["modules"].as_array().unwrap();
    assert_eq!(modules.len(), 111);
    assert!(modules.iter().any(|module| module["name"] == "blasto:cgi"));
    assert!(modules.iter().any(|module| module["name"] == "blasto:http"));
    assert!(modules
        .iter()
        .any(|module| module["name"] == "blasto:crypto"));
    assert!(modules
        .iter()
        .any(|module| module["name"] == "blasto:stripe"));
    let http = modules
        .iter()
        .find(|module| module["name"] == "blasto:http")
        .unwrap();
    assert_eq!(http["targets"]["native"], true);
    assert_eq!(http["targets"]["workers"], true);
    assert_eq!(http["targets"]["wasi"], false);
    assert_eq!(http["targets"]["browser"], false);
    let get = http["functions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|function| function["name"] == "get")
        .unwrap();
    assert!(get["description"].as_str().unwrap().contains("GET"));
    for module in modules {
        assert!(
            !module["summary"].as_str().unwrap().is_empty(),
            "missing summary for {}",
            module["name"]
        );
        assert!(
            !module["example"].as_str().unwrap().is_empty(),
            "missing example for {}",
            module["name"]
        );
        for function in module["functions"].as_array().unwrap() {
            assert!(
                !function["description"].as_str().unwrap().is_empty(),
                "missing description for {} {}",
                module["name"],
                function["name"]
            );
            assert!(
                !function["example"].as_str().unwrap().is_empty(),
                "missing example for {} {}",
                module["name"],
                function["name"]
            );
        }
    }
    let aws = modules
        .iter()
        .find(|module| module["name"] == "blasto:aws")
        .unwrap();
    assert_eq!(aws["targets"]["workers"], false);

    let cli: Value = serde_json::from_str(&doc(&["--cli", "--json"])).unwrap();
    assert_eq!(cli["schema"], "blasto.cli.v1");
    let commands = cli["commands"].as_array().unwrap();
    assert!(commands.len() >= 40);
    assert!(commands.iter().any(|c| c["command"] == "blasto lsp"));
    for command in commands {
        assert!(!command["command"].as_str().unwrap().is_empty());
        assert!(!command["summary"].as_str().unwrap().is_empty());
        assert!(!command["category"].as_str().unwrap().is_empty());
        assert!(!command["examples"].as_array().unwrap().is_empty());
        assert!(command["flags"].as_array().is_some());
    }
    for needed in [
        "blasto spec check",
        "blasto spec describe",
        "blasto spec ask",
        "blasto d1 migrate",
        "blasto diff",
        "blasto import php",
        "blasto connect github",
        "blasto connect ai",
        "blasto alerts",
        "blasto doctor --target=cloudflare-workers",
        "blasto explore",
        "blasto suggest-tests",
        "blasto fix",
        "blasto generate",
        "blasto propose",
        "blasto replay",
        "blasto --licenses",
    ] {
        assert!(
            commands
                .iter()
                .any(|c| c["command"].as_str().unwrap().contains(needed)),
            "missing CLI docs for {needed}"
        );
    }

    let builtins: Value = serde_json::from_str(&doc(&["--builtins", "--json"])).unwrap();
    for function in builtins["functions"].as_array().unwrap() {
        assert!(!function["description"].as_str().unwrap().is_empty());
        assert!(!function["example"].as_str().unwrap().is_empty());
    }

    let errors: Value = serde_json::from_str(&doc(&["--errors", "--json"])).unwrap();
    assert_eq!(errors["schema"], "blasto.errors.v1");
    assert!(errors["errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|error| error["code"] == "target"));
    for error in errors["errors"].as_array().unwrap() {
        assert!(!error["description"].as_str().unwrap().is_empty());
        assert!(!error["example"].as_str().unwrap().is_empty());
    }

    let reference: Value = serde_json::from_str(&doc(&["--reference", "--json"])).unwrap();
    assert_eq!(reference["schema"], "blasto.reference.v1");
    assert_eq!(
        reference["modules"].as_array().unwrap().len(),
        modules.len()
    );
    assert!(!reference["builtins"].as_array().unwrap().is_empty());
    assert_eq!(
        reference["commands"].as_array().unwrap().len(),
        commands.len()
    );

    let again = doc(&["--stdlib", "--json"]);
    assert_eq!(again, doc(&["--stdlib", "--json"]));
}

#[test]
fn catalog_flags_reject_a_source_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .args(["doc", "--stdlib", "examples/hello.blasto"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}
