//! `blasto:process`: arguments, other programs and the exit code through
//! Rust's own `std::process` and `std::env`.
use super::{Function, Input, Module};

pub(super) static MODULE: Module = Module {
    name: "process",
    uses_http: false,
    functions: &[
        Function {
            name: "args",
            rust: "blasto_process_args",
            inputs: &[],
        },
        Function {
            name: "run",
            rust: "blasto_process_run",
            inputs: &[Input::Text("program"), Input::Text("argsJson")],
        },
        Function {
            name: "exit",
            rust: "blasto_process_exit",
            // A number. Rust checks that it is a u32.
            inputs: &[Input::Text("code")],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("argv", "args"),
        ("exec", "run"),
        ("spawn", "run"),
        ("quit", "exit"),
    ],
    // The server adds its own copy of json.rs, so keep this one in a module.
    runtime: concat!(
        "mod blasto_process_json {\n",
        include_str!("../json.rs"),
        "}\n",
        include_str!("process.rs.template")
    ),
    offline: include_str!("process_offline.rs.template"),
    native: include_str!("process_native.rs.template"),
    crates: "",
    // A Worker cannot start a program and has no arguments.
    worker: None,
};

// Run the same code that goes into a command-line program. The other program
// in these tests is this test program, since every system has that one.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json as blasto_process_json;

    // `link` writes these two values into a real program.
    const __BLASTO_SERVER__: bool = false;
    const __BLASTO_SECONDS__: u64 = 30;

    include!("process.rs.template");
    include!("process_native.rs.template");

    pub(super) fn this_program() -> String {
        let path = std::env::current_exe().unwrap();
        path.into_os_string().into_string().unwrap()
    }

    /// Arguments that make this test program run one ignored test.
    pub(super) fn child(name: &str) -> String {
        let name = format!("stdlib::process::children::{name}");
        let args = ["--ignored", "--exact", "--nocapture", &name];
        blasto_process_array(&args.map(String::from))
    }

    fn run(args: &str) -> Result<String, String> {
        blasto_process_run(this_program(), args.into())
    }

    fn report(args: &str) -> serde_json::Value {
        serde_json::from_str(&run(args).unwrap()).unwrap()
    }

    #[test]
    fn a_program_returns_its_code_and_both_outputs() {
        let good = report(r#"["--exact", "no test has this name"]"#);
        assert_eq!(good["code"], 0);
        assert!(good["stdout"].as_str().unwrap().contains("running 0 tests"));
        assert_eq!(good["stderr"], "");

        // A failure is still an answer. The caller reads the code.
        let bad = report(r#"["--no-such-option"]"#);
        assert_ne!(bad["code"], 0);
        assert!(bad["code"].is_i64());
        assert_ne!(bad["stderr"], "");
    }

    #[test]
    fn too_much_output_stops_the_program() {
        let reason = run(&child("a_long_story")).unwrap_err();
        assert_eq!(reason, "the program printed more than 1 MiB");
    }

    #[cfg(unix)]
    #[test]
    fn a_program_stopped_by_a_signal_has_no_code() {
        let data = report(&child("a_sudden_end"));
        assert_eq!(data["code"], serde_json::Value::Null);
    }

    #[test]
    fn arguments_are_a_list_of_strings() {
        let lists: [(&str, &[&str]); 7] = [
            ("[]", &[]),
            (" [ ] ", &[]),
            (r#"["a"]"#, &["a"]),
            ("[ \"a b\" ,\r\n\t\"\" ]", &["a b", ""]),
            (r#"["]", ",", "$HOME; ls"]"#, &["]", ",", "$HOME; ls"]),
            (r#"["\"\\\/\b\f\n\r\t"]"#, &["\"\\/\u{8}\u{c}\n\r\t"]),
            (r#"["\u00e9\ud83c\udf75"]"#, &["\u{e9}\u{1f375}"]),
        ];
        for (json, items) in lists {
            assert_eq!(blasto_process_list(json).unwrap(), items, "{json}");
        }
        for json in [
            "",
            "[",
            "]",
            "tea",
            "\"a\"",
            "[a]",
            "[1]",
            "[null]",
            "[[\"a\"]]",
            "[\"a\",]",
            "[,\"a\"]",
            "[\"a\" \"b\"]",
            "[\"a\"]]",
            "[\"a]",
            "[\"a\nb\"]",
            r#"["\x"]"#,
            r#"["\u12"]"#,
            r#"["\ud83c"]"#,
            r#"["\ud83c\u0041"]"#,
            r#"["\udf75"]"#,
        ] {
            assert!(blasto_process_list(json).is_none(), "{json}");
        }
        let items = ["a\"b".to_owned(), "\\\n".to_owned()];
        let json = blasto_process_array(&items);
        assert_eq!(json, r#"["a\"b","\\\n"]"#);
        assert_eq!(blasto_process_list(&json).unwrap(), items);
        assert!(blasto_process_list(&blasto_process_args().unwrap()).is_some());
    }

    #[test]
    fn mistakes_give_a_reason_that_repeats_nothing() {
        let secret = "blasto-secret-program";
        let reason = blasto_process_run(secret.into(), "[]".into()).unwrap_err();
        assert_eq!(reason, "no program has this name or path");
        for program in ["", "a\0b"] {
            assert!(blasto_process_run(program.into(), "[]".into()).is_err());
        }
        for args in ["--help", r#"["a\u0000b"]"#] {
            let reason = run(args).unwrap_err();
            assert!(reason.contains("argument"), "{reason}");
        }
        let large = format!("[\"{}\"]", "x".repeat(BLASTO_PROCESS_LIMIT));
        assert_eq!(run(&large).unwrap_err(), "the arguments exceed 1 MiB");
        for code in [256, u32::MAX] {
            let reason = blasto_process_exit(code).unwrap_err();
            assert_eq!(reason, "use an exit code from 0 to 255");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_batch_file_never_reaches_a_shell() {
        for name in ["menu.bat", "MENU.CMD", "menu.cmd. "] {
            let reason = blasto_process_run(name.into(), "[]".into()).unwrap_err();
            assert!(reason.contains("shell"), "{name}");
        }
    }
}

// Run the code that goes into a native server.
#[cfg(test)]
#[allow(dead_code)]
mod server {
    use super::runtime::{child, this_program};
    use crate::json as blasto_process_json;

    const __BLASTO_SERVER__: bool = true;
    const __BLASTO_SECONDS__: u64 = 1;

    include!("process.rs.template");
    include!("process_native.rs.template");

    #[test]
    fn a_handler_cannot_stop_the_server() {
        // This test program would end here if the call worked.
        let reason = blasto_process_exit(0).unwrap_err();
        assert!(reason.contains("does not work in a server"));
    }

    #[test]
    fn a_slow_program_is_stopped() {
        let start = std::time::Instant::now();
        let slow = blasto_process_run(this_program(), child("a_long_nap"));
        assert_eq!(
            slow,
            Err("the program took too long, so it was stopped".into())
        );
        assert!(start.elapsed() < std::time::Duration::from_secs(15));
    }
}

// The tests above start these in a program of their own.
#[cfg(test)]
mod children {
    #[test]
    #[ignore = "another test starts this one"]
    fn a_long_story() {
        println!("{}", "tea ".repeat(512 * 1024));
    }

    #[test]
    #[ignore = "another test starts this one"]
    fn a_long_nap() {
        std::thread::sleep(std::time::Duration::from_secs(20));
    }

    #[test]
    #[ignore = "another test starts this one"]
    fn a_sudden_end() {
        std::process::abort();
    }
}
