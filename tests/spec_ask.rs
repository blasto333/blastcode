//! Ask questions about local spec files. No network, key or model is used.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const SIGNUP: &str = r#"{
  "version": 5,
  "kind": "service",
  "service": "clean-app",
  "repo": "example/clean-app",
  "revision": 1,
  "purpose": "Let a person create an account and book a cleaning.",
  "runtime": ["node"],
  "compatibility": {
    "policy": "additive-only",
    "min_client_api_version": "v1",
    "supports_unupdated_clients": true,
    "rules": ["Add new fields. Keep the old ones."]
  },
  "invariants": [
    {"id": "signup-password", "rule": "A person can register with email and a password.", "severity": "must"},
    {"id": "signup-google", "rule": "A new account can sign up with Google SSO.", "severity": "must"},
    {"id": "signup-apple", "rule": "A new account can sign up with Apple.", "severity": "must"},
    {"id": "signup-microsoft", "rule": "A new account can sign up with Microsoft Entra.", "severity": "must"}
  ],
  "provides": [],
  "consumes": [],
  "architecture": {
    "auth": {
      "mechanisms": [
        "Email and password",
        "Google SSO",
        "Apple SSO",
        "Microsoft SSO"
      ]
    }
  }
}"#;

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "blasto ask {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("spec")).unwrap();
        let work = Self(dir);
        work.write("spec/signup.blastospec", SIGNUP);
        work.write(
            "spec/room.blastospec",
            &fs::read_to_string(
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/room.blastospec"),
            )
            .unwrap(),
        );
        work.write(
            "spec/class-api.blastospec",
            &fs::read_to_string(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("spec/examples/service-provider.blastospec"),
            )
            .unwrap(),
        );
        work.write("notes.md", "PRIVATE NOTES");
        work
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
        cmd.current_dir(&self.0).env_clear().env("PATH", "");
        cmd
    }

    fn ask(&self, args: &[&str]) -> Output {
        self.command()
            .args(["spec", "ask"])
            .args(args)
            .output()
            .unwrap()
    }

    #[track_caller]
    fn ok(&self, args: &[&str]) -> String {
        let out = self.ask(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    #[track_caller]
    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.ok(args)).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_single_file_answers_from_the_spec_and_counts_signup_methods() {
    let work = Work::new();
    let text = work.ok(&[
        "spec/signup.blastospec",
        "How",
        "many",
        "different",
        "ways",
        "are",
        "there",
        "to",
        "sign",
        "up",
        "in",
        "terms",
        "of",
        "SSO",
        "and",
        "username",
        "password?",
    ]);
    assert!(text.contains("4 different ways"), "{text}");
    for method in ["password", "google", "apple", "microsoft"] {
        assert!(text.to_lowercase().contains(method), "{text}");
    }
    assert!(text.contains("signup.blastospec"), "{text}");
    assert!(text.contains("SSO"), "{text}");
}

#[test]
fn a_folder_combines_specs_and_json_output_lists_matches() {
    let work = Work::new();
    let reply = work.json(&[
        "spec",
        "--question",
        "How many seats are left before anyone signs up?",
        "--json",
    ]);
    assert_eq!(reply["state"], "answered");
    assert!(reply["count"].is_null(), "{reply}");
    let files: Vec<_> = reply["matches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["file"].as_str().unwrap())
        .collect();
    assert!(
        files.iter().any(|file| *file == "room.blastospec"),
        "{reply}"
    );
    assert!(
        reply["answer"].as_str().unwrap().contains("seat")
            || reply["answer"].as_str().unwrap().contains("Seat")
            || reply["matches"].to_string().contains("seat"),
        "{reply}"
    );
}

#[test]
fn version_five_specs_can_answer_about_routes_and_register_synonyms() {
    let work = Work::new();
    let booking = work.ok(&[
        "spec/class-api.blastospec",
        "Which",
        "route",
        "creates",
        "a",
        "booking?",
    ]);
    assert!(booking.contains("/v1/bookings"), "{booking}");
    let register = work.ok(&[
        "spec/signup.blastospec",
        "How",
        "can",
        "someone",
        "register?",
    ]);
    assert!(
        register.to_lowercase().contains("password") || register.to_lowercase().contains("google"),
        "{register}"
    );
}

#[test]
fn spanish_json_and_no_match_stay_offline() {
    let work = Work::new();
    let spanish = work.json(&[
        "spec/signup.blastospec",
        "--question",
        "¿Cuántas formas hay de registrarse?",
        "--language",
        "es",
        "--json",
    ]);
    assert_eq!(spanish["language"], "es");
    let answer = spanish["answer"].as_str().unwrap();
    assert!(
        answer.contains("Hay") || answer.contains("especificaciones"),
        "{answer}"
    );
    assert!(!answer.to_lowercase().contains("tú"), "{answer}");

    let missing = work.json(&[
        "spec/room.blastospec",
        "--question",
        "What is the weather on Mars?",
        "--json",
    ]);
    assert_eq!(missing["state"], "no-match");
    assert!(
        missing["matches"].as_array().unwrap().is_empty(),
        "{missing}"
    );
    assert!(missing["answer"]
        .as_str()
        .unwrap()
        .contains("do not mention"));
}

#[test]
fn missing_questions_and_unknown_flags_fail_without_json_from_check() {
    let work = Work::new();
    let out = work.ask(&["spec/signup.blastospec"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("Usage: blasto spec ask"), "{err}");
    assert!(!err.contains("\"state\""), "{err}");
}
