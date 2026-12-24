//! Describe specs with fake AI programs. No network, key or real model is used.
#![cfg(unix)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

// Record the request beside the fake program, then answer.
const ANSWER: &str = r#"#!/bin/sh
/bin/cat > "$0.request"
printf '%s\n' "$@" > "$0.args"
printf '%s' "${ANTHROPIC_API_KEY-}${OPENAI_API_KEY-}${BLASTO_REMOTE_KEY-}" > "$0.key"
printf '\n\033A class booking app.\nFive seats.\n\n'
"#;

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "blasto describe {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::create_dir(dir.join("spec")).unwrap();
        let work = Self(dir);
        work.write("spec/service.json", r#"{"service":"class-api","seats":5}"#);
        work.write("spec/i18n.json", r#"{"title":"Clase de cerámica"}"#);
        work.write("spec/seats.blasto.json", r#"{"rule":"no overbooking"}"#);
        work.write("spec/notes.md", "PRIVATE NOTES");
        work
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    // Let a separate process write the script. A concurrent test could otherwise
    // inherit the open file and make it too busy to run.
    fn program(&self, name: &str, script: &str) {
        let status = Command::new("/bin/sh")
            .args(["-c", r#"printf '%s' "$1" > "$0" && /bin/chmod 700 "$0""#])
            .arg(self.0.join("bin").join(name))
            .arg(script)
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
        cmd.current_dir(&self.0)
            .env_clear()
            .env("PATH", self.0.join("bin"))
            .env("HOME", &self.0)
            .env("ANTHROPIC_API_KEY", "fixture-key-anthropic")
            .env("OPENAI_API_KEY", "fixture-key-openai");
        cmd
    }

    fn describe(&self, args: &[&str]) -> Output {
        self.command()
            .args(["spec", "describe"])
            .args(args)
            .output()
            .unwrap()
    }

    #[track_caller]
    fn ok(&self, args: &[&str]) -> String {
        let out = self.describe(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    #[track_caller]
    fn fails(&self, args: &[&str], message: &str) {
        let out = self.describe(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{args:?}: {out:?}");
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(text.contains(message), "{args:?}: {text}");
        assert!(!text.contains("fixture-key"), "{text}");
    }

    fn connect(&self, provider: &str) {
        let out = self
            .command()
            .args(["connect", "ai", provider, "demo"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    fn called(&self, name: &str) -> bool {
        Path::new(&self.0)
            .join(format!("bin/{name}.request"))
            .exists()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_folder_sends_every_json_spec_and_prints_only_the_description() {
    let work = Work::new();
    work.program("claude", ANSWER);
    work.write("outside.json", r#"{"secret":"PRIVATE LINK"}"#);
    std::os::unix::fs::symlink(work.0.join("outside.json"), work.0.join("spec/link.json")).unwrap();
    // The default is the spec folder here.
    for args in [&["--ai"][..], &["--ai", "spec"]] {
        let out = work.describe(args);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, b"A class booking app.\nFive seats.\n");
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            "Sending to Claude Code: i18n.json, seats.blasto.json, service.json\n"
        );
        let sent = work.read("bin/claude.request");
        for text in [
            "=== i18n.json ===\n{\"title\":\"Clase de cerámica\"}",
            "=== seats.blasto.json ===",
            "=== service.json ===",
            "The specs may be written in any language.",
            "given as a name or code: English.",
        ] {
            assert!(sent.contains(text), "{text}: {sent}");
        }
        assert!(!sent.contains("PRIVATE"), "{sent}");
        assert!(!sent.contains(work.0.to_str().unwrap()), "{sent}");
    }
    // Claude gets no tools, and uses its own sign-in instead of a key.
    let args = work.read("bin/claude.args");
    assert!(args.starts_with("-p\n"), "{args}");
    assert!(args.ends_with("--tools\n\n"), "{args}");
    assert_eq!(work.read("bin/claude.key"), "");
}

#[test]
fn files_can_be_named_one_by_one() {
    let work = Work::new();
    work.program("claude", ANSWER);
    work.ok(&["--ai", "spec/service.json"]);
    let sent = work.read("bin/claude.request");
    assert!(sent.contains("class-api") && !sent.contains("cerámica"));
    work.ok(&["--ai", "spec/service.json", "spec/i18n.json"]);
    let sent = work.read("bin/claude.request");
    assert!(sent.contains("class-api") && sent.contains("cerámica"));
    assert!(!sent.contains("overbooking"));
}

#[test]
fn a_folder_reads_blastospec_files_and_prefers_them_over_json() {
    let work = Work::new();
    work.program("claude", ANSWER);
    let sent = |args: &[&str], names: &str| {
        let out = work.describe(&[args, &["--ai"]].concat());
        assert!(out.status.success(), "{args:?}: {out:?}");
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            format!("Sending to Claude Code: {names}\n")
        );
        work.read("bin/claude.request")
    };
    fs::create_dir_all(work.0.join("new/inner.blastospec")).unwrap();
    work.write("new/room.blastospec", r#"{"rule":"new room"}"#);
    work.write("new/SHOP.BlastoSpec", r#"{"rule":"shop"}"#);
    let link = work.0.join("new/link.blastospec");
    std::os::unix::fs::symlink(work.0.join("spec/service.json"), link).unwrap();
    // Only .blastospec files. The folder and the link are skipped.
    sent(&["new"], "SHOP.BlastoSpec, room.blastospec");
    // Mixed files. A .json file with another name is still included.
    work.write("new/cart.JSON", r#"{"rule":"cart"}"#);
    sent(&["new"], "SHOP.BlastoSpec, cart.JSON, room.blastospec");
    // The same spec under both names is described once.
    work.write("new/room.json", r#"{"rule":"old room"}"#);
    let text = sent(&["new"], "SHOP.BlastoSpec, cart.JSON, room.blastospec");
    assert!(text.contains("new room") && !text.contains("old room"));
    // A file you name yourself is always used.
    let text = sent(&["new/room.blastospec"], "room.blastospec");
    assert!(text.contains("new room") && !text.contains("shop"));
    let text = sent(&["new/room.json"], "room.json");
    assert!(text.contains("old room"));
}

#[test]
fn the_output_language_is_requested_and_spanish_is_formal() {
    let work = Work::new();
    work.program("claude", ANSWER);
    for (flag, language) in [("--language", "es"), ("--lang", "español")] {
        work.ok(&["--ai", "spec", flag, language]);
        let sent = work.read("bin/claude.request");
        assert!(
            sent.contains(&format!("given as a name or code: {language}.")),
            "{sent}"
        );
        assert!(
            sent.contains("If you write in Spanish, always address the reader as formal \"usted\""),
            "{sent}"
        );
    }
}

#[test]
fn out_saves_a_new_file_and_never_replaces_one() {
    let work = Work::new();
    work.program("claude", ANSWER);
    assert_eq!(work.ok(&["--ai", "--out", "about.txt"]), "");
    let saved = work.read("about.txt");
    assert_eq!(saved, "A class booking app.\nFive seats.\n");
    fs::remove_file(work.0.join("bin/claude.request")).unwrap();
    work.fails(&["--ai", "--out", "about.txt"], "never replaced");
    work.fails(&["--ai", "--out", "missing/about.txt"], "does not exist");
    assert!(!work.called("claude"));
    assert_eq!(work.read("about.txt"), saved);
}

#[test]
fn codex_is_used_when_chosen_or_when_claude_is_missing() {
    let work = Work::new();
    work.program("codex", ANSWER);
    work.ok(&["--ai"]);
    let args = work.read("bin/codex.args");
    assert!(args.starts_with("exec\n") && args.ends_with("-\n"));
    assert!(args.contains("--sandbox\nread-only\n"), "{args}");
    assert_eq!(work.read("bin/codex.key"), "");
    work.fails(&["--ai", "claude"], "Cannot find claude");
    work.program("claude", ANSWER);
    work.ok(&["--ai", "codex"]);
    assert!(!work.called("claude"));
}

#[test]
fn a_saved_choice_comes_first_and_uses_the_existing_adapter() {
    let work = Work::new();
    work.program("claude", ANSWER);
    work.program("node", ANSWER);
    for (provider, mode, key) in [
        ("ollama", "ollama", ""),
        ("openai", "remote-openai", "fixture-key-openai"),
    ] {
        work.connect(provider);
        assert_eq!(work.ok(&["--ai"]), "A class booking app.\nFive seats.\n");
        assert_eq!(
            work.ok(&["--ai", "saved"]),
            "A class booking app.\nFive seats.\n"
        );
        let args = work.read("bin/node.args");
        assert!(
            args.ends_with(&format!("--\n--describe\n{mode}\ndemo\n")),
            "{args}"
        );
        assert!(!args.contains("fixture-key"));
        assert_eq!(work.read("bin/node.key"), key);
        let sent: serde_json::Value = serde_json::from_str(&work.read("bin/node.request")).unwrap();
        assert!(sent["prompt"].as_str().unwrap().contains("usted"));
        assert!(sent["content"].as_str().unwrap().contains("class-api"));
    }
    assert!(!work.called("claude"));
    work.ok(&["--ai", "claude"]);
    assert!(work.called("claude"));
    work.connect("gemini");
    work.fails(&["--ai"], "set GEMINI_API_KEY");
}

#[test]
fn mistakes_are_explained_before_any_model_call() {
    let work = Work::new();
    work.fails(&["--ai", "--ai"], "Usage:");
    work.fails(&["--ai", "codex", "--ai"], "Usage:");
    work.fails(&["--ai"], "No AI is set up");
    work.fails(&["--ai", "saved"], "blasto connect ai");
    work.program("claude", ANSWER);
    fs::create_dir(work.0.join("empty")).unwrap();
    work.write("bad.json", "{");
    fs::write(work.0.join("binary.json"), [255u8, 254]).unwrap();
    work.write("large.json", &format!("\"{}\"", "a".repeat(512 * 1024)));
    let cases: [(&[&str], &str); 10] = [
        (&["missing"], "Cannot open missing"),
        (&["empty"], "no .blastospec or .json spec files"),
        (&["bad.json"], "bad.json is not valid JSON"),
        (&["binary.json"], "UTF-8"),
        (&["large.json"], "512 KiB"),
        (&["--language"], "--language needs a value"),
        (&["--language", "--out"], "--language needs a value"),
        (
            &["--lang", "es", "--language", "fr"],
            "Usage: blasto spec describe",
        ),
        (&["--ai", "other"], "Choose --ai"),
        (&["--key", "x"], "Usage: blasto spec describe"),
    ];
    for (args, message) in cases {
        work.fails(args, message);
    }
    work.fails(&["--ai", "bad.json"], "bad.json is not valid JSON");
    work.fails(&["--ai", "large.json"], "512 KiB");
    fs::remove_dir_all(work.0.join("spec")).unwrap();
    work.fails(&[], "There is no spec folder here");
    assert!(!work.called("claude"));
}

#[test]
fn a_failed_or_empty_reply_is_an_error_without_provider_output() {
    let work = Work::new();
    work.program("claude", "#!/bin/sh\necho fixture-key-leak\nexit 1\n");
    work.fails(&["--ai"], "Claude Code did not write a description");
    work.program("claude", "#!/bin/sh\necho\n");
    work.fails(&["--ai", "--out", "about.txt"], "empty description");
    assert!(!work.0.join("about.txt").exists());
}

#[test]
fn offline_needs_no_program_or_key_and_summarizes_the_specs() {
    let work = Work::new();
    let spec = r#"{
        "purpose":"Book classes.", "users":["teachers"],
        "actions":{"book":{}}, "state":{"seats":5},
        "examples":[{"rule":"A full class refuses bookings."}],
        "provides":[{"endpoints":[{"method":"POST","path":"/book","auth":"session"}]}],
        "consumes":[{"required_endpoints":[{"method":"GET","path":"/calendar"}]}],
        "invariants":[{"rule":"Only teachers may cancel."}],
        "runtime":["WASI"], "compatibility":{"policy":"rolling"},
        "openQuestions":["Who can refund?"], "notes":"TODO: decide dates",
        "refundPolicy":"undecided"
    }"#;
    work.write("spec/service.blastospec", spec);
    work.write("spec/service.json", "invalid shadowed JSON");
    std::os::unix::fs::symlink("service.json", work.0.join("spec/link.json")).unwrap();
    let out = work
        .command()
        .env_clear()
        .env("PATH", "")
        .args(["spec", "describe"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text, work.ok(&["spec", "--lang", "fr"]));
    assert!(text.ends_with('\n'));
    for heading in [
        "Purpose and users",
        "Key actions / workflows",
        "Sign-in, safety, and runtime",
        "What is missing or undecided",
    ] {
        assert!(text.lines().any(|line| line == heading), "{text}");
    }
    for fact in [
        "Book classes.",
        "teachers",
        "seats",
        "A full class refuses bookings.",
        "POST /book",
        "session",
        "GET /calendar",
        "Only teachers may cancel.",
        "WASI",
        "rolling",
        "Who can refund?",
        "decide dates",
        "refundPolicy: undecided",
    ] {
        assert!(text.contains(fact), "{fact}: {text}");
    }
    assert_eq!(work.read("spec/service.blastospec"), spec);
    assert_eq!(work.read("spec/service.json"), "invalid shadowed JSON");
}

#[test]
fn offline_ignores_installed_and_saved_providers() {
    let work = Work::new();
    for program in ["claude", "codex", "node"] {
        work.program(program, ANSWER);
    }
    let text = work.ok(&[]);
    assert!(text.contains("class-api") && text.contains("The specs do not"));
    work.connect("gemini");
    let out = work.describe(&[]);
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    assert_eq!(out.stdout, text.as_bytes());
    for program in ["claude", "codex", "node"] {
        assert!(!work.called(program));
    }
}

#[test]
fn offline_spanish_saves_only_to_a_new_file() {
    let work = Work::new();
    assert_eq!(work.ok(&["--language", "es", "--out", "about.txt"]), "");
    let saved = work.read("about.txt");
    for heading in [
        "Propósito y usuarios",
        "Acciones principales",
        "Inicio de sesión",
        "Qué falta",
    ] {
        assert!(saved.contains(heading), "{saved}");
    }
    for language in ["spa", "Spanish", "español", "espanol"] {
        assert_eq!(saved, work.ok(&["--lang", language]));
    }
    work.fails(&["--out", "about.txt"], "never replaced");
    work.fails(&["--out", "missing/about.txt"], "does not exist");
    assert_eq!(work.read("about.txt"), saved);
}

#[test]
fn offline_limits_the_combined_input_and_bounds_each_section() {
    let work = Work::new();
    work.write("a.json", &format!("{{}}{}", " ".repeat(256 * 1024 - 2)));
    work.write("b.json", &work.read("a.json"));
    work.ok(&["a.json", "b.json"]);
    work.fails(&["a.json", "b.json", "spec/service.json"], "512 KiB");
    let rules: Vec<_> = (0..20).map(|i| format!("Rule {i}")).collect();
    work.write(
        "rules.json",
        &serde_json::json!({"invariants": rules}).to_string(),
    );
    let text = work.ok(&["rules.json"]);
    assert!(text.contains("Rule 0") && !text.contains("Rule 19") && text.contains("more"));
}
