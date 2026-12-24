//! Exercise the Phase 4B Hybrid SDKs through the CLI without opening a
//! connection. Each module sends its calls through `blasto:http`.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Case {
    module: &'static str,
    import: &'static str,
    call: &'static str,
    bad: Option<&'static str>,
    env: &'static str,
}

const CASES: &[Case] = &[
    Case {
        module: "appstore",
        import: "getTransaction",
        call: r#"getTransaction("abc123")"#,
        bad: Some(r#"getTransaction("bad id")"#),
        env: "APPSTORE_TOKEN",
    },
    Case {
        module: "apns",
        import: "send",
        call: r#"send("abc123", "{\"aps\":{}}")"#,
        bad: Some(r#"send("bad id", "{\"aps\":{}}")"#),
        env: "APNS_TOKEN",
    },
    Case {
        module: "applepay",
        import: "startSession",
        call: r#"startSession("{\"ok\":true}")"#,
        bad: Some(r#"startSession("not-json")"#),
        env: "APPLEPAY_TOKEN",
    },
    Case {
        module: "cloudkit",
        import: "queryRecords",
        call: r#"queryRecords("iCloud.cafe", "{\"query\":{}}")"#,
        bad: Some(r#"queryRecords("bad id", "{\"query\":{}}")"#),
        env: "CLOUDKIT_TOKEN",
    },
    Case {
        module: "quickbooks",
        import: "getCompany",
        call: r#"getCompany("abc123")"#,
        bad: Some(r#"getCompany("bad id")"#),
        env: "QUICKBOOKS_TOKEN",
    },
    Case {
        module: "xero",
        import: "getOrganisation",
        call: "getOrganisation()",
        bad: None,
        env: "XERO_TOKEN",
    },
    Case {
        module: "plaid",
        import: "createLinkToken",
        call: r#"createLinkToken("{\"ok\":true}")"#,
        bad: Some(r#"createLinkToken("not-json")"#),
        env: "PLAID_SECRET",
    },
    Case {
        module: "coinbase",
        import: "getAccounts",
        call: "getAccounts()",
        bad: None,
        env: "COINBASE_TOKEN",
    },
    Case {
        module: "zendesk",
        import: "listTickets",
        call: "listTickets()",
        bad: None,
        env: "ZENDESK_BASIC",
    },
    Case {
        module: "intercom",
        import: "listConversations",
        call: "listConversations()",
        bad: None,
        env: "INTERCOM_TOKEN",
    },
    Case {
        module: "freshdesk",
        import: "listTickets",
        call: "listTickets()",
        bad: None,
        env: "FRESHDESK_BASIC",
    },
    Case {
        module: "shippo",
        import: "getRates",
        call: r#"getRates("abc123")"#,
        bad: Some(r#"getRates("bad id")"#),
        env: "SHIPPO_TOKEN",
    },
    Case {
        module: "easypost",
        import: "getTracker",
        call: r#"getTracker("abc123")"#,
        bad: Some(r#"getTracker("bad id")"#),
        env: "EASYPOST_KEY",
    },
    Case {
        module: "ups",
        import: "track",
        call: r#"track("abc123")"#,
        bad: Some(r#"track("bad id")"#),
        env: "UPS_TOKEN",
    },
    Case {
        module: "fedex",
        import: "track",
        call: r#"track("{\"ok\":true}")"#,
        bad: Some(r#"track("not-json")"#),
        env: "FEDEX_TOKEN",
    },
    Case {
        module: "usps",
        import: "track",
        call: r#"track("abc123")"#,
        bad: Some(r#"track("bad id")"#),
        env: "USPS_TOKEN",
    },
    Case {
        module: "mux",
        import: "getAsset",
        call: r#"getAsset("abc123")"#,
        bad: Some(r#"getAsset("bad id")"#),
        env: "MUX_BASIC",
    },
    Case {
        module: "cloudinary",
        import: "getResource",
        call: r#"getResource("cafe", "today")"#,
        bad: Some(r#"getResource("bad id", "today")"#),
        env: "CLOUDINARY_BASIC",
    },
    Case {
        module: "elevenlabs",
        import: "listVoices",
        call: "listVoices()",
        bad: None,
        env: "ELEVENLABS_KEY",
    },
    Case {
        module: "spotify",
        import: "getMe",
        call: "getMe()",
        bad: None,
        env: "SPOTIFY_TOKEN",
    },
    Case {
        module: "figma",
        import: "getFile",
        call: r#"getFile("abc123")"#,
        bad: Some(r#"getFile("bad id")"#),
        env: "FIGMA_TOKEN",
    },
    Case {
        module: "gmaps",
        import: "geocode",
        call: r#"geocode("Tea shop")"#,
        bad: None,
        env: "GMAPS_KEY",
    },
    Case {
        module: "mapbox",
        import: "geocode",
        call: r#"geocode("Tea shop")"#,
        bad: Some(r#"geocode("bad/id")"#),
        env: "MAPBOX_TOKEN",
    },
    Case {
        module: "openweather",
        import: "current",
        call: r#"current("London")"#,
        bad: None,
        env: "OPENWEATHER_KEY",
    },
];

fn source(case: &Case) -> String {
    let mut text = format!(
        "import {{ {} }} from \"blasto:{}\";\n\nfunction reason(): string {{\n    if (const reply = {}) {{\n        return reply;\n    }} else (const problem) {{\n        return problem;\n    }}\n}}\n\ntest(reason() === \"the network is off in tests\");\n",
        case.import, case.module, case.call
    );
    if let Some(bad) = case.bad {
        let reason = if bad.contains("not-json") {
            "write the body as JSON text"
        } else if bad.contains("bad/id") {
            "use a path value without a slash, question mark, hash or backslash, up to 1024 bytes"
        } else {
            "use an id of letters, digits and - _ . : @, up to 256 bytes"
        };
        text += &format!(
            "\nfunction bad(): string {{\n    if (const reply = {bad}) {{\n        return reply;\n    }} else (const problem) {{\n        return problem;\n    }}\n}}\n\ntest(bad() === \"{reason}\");\n"
        );
    }
    text += "\nfunction main(): void {\n    console.log(reason());\n}\n";
    text
}

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto sdks {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("cafe.blasto"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn rust(&self) -> String {
        let build = self.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
        assert!(build.status.success(), "{build:?}");
        fs::read_to_string(self.0.join("cafe.rs")).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn checks_and_tests_work_offline() {
    for case in CASES {
        let work = Work::new(&source(case));
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{} {check:?}", case.module);
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{} {tests:?}", case.module);
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        let count = if case.bad.is_some() { 2 } else { 1 };
        assert_eq!(report["tests"], count, "{}", case.module);
        assert!(!work.0.join("target").exists());
    }
}

#[test]
fn generated_code_uses_the_portable_http_client() {
    for case in CASES {
        let rust = Work::new(&source(case)).rust();
        for part in [
            "reqwest::blocking::Client::builder()",
            "fn blasto_http_transport(",
            "fn blasto_sdkrest_send(",
            "fn blasto_sdkrest_base(",
            case.env,
        ] {
            assert!(rust.contains(part), "{} {part}", case.module);
        }
        assert!(!rust.contains("Err(\"the network is off"));
        assert_eq!(
            rust.matches(&format!("fn blasto_{}_transport(", case.module))
                .count(),
            1,
            "{}",
            case.module
        );
        assert_eq!(rust.matches("fn blasto_http_transport(").count(), 1);
    }
}

#[test]
fn a_key_in_the_source_is_rejected_without_repeating_it() {
    for case in CASES {
        let call = case.call.strip_suffix(')').unwrap();
        let with_options = if call.ends_with('(') {
            format!("{call}{{ tokenEnv: \"sample-pw\" }})")
        } else {
            format!("{call}, {{ tokenEnv: \"sample-pw\" }})")
        };
        let work = Work::new(&format!(
            "import {{ {} }} from \"blasto:{}\";\nfunction main(): void {{\nconsole.log({with_options} ?? \"\");\n}}",
            case.import, case.module
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success(), "{}", case.module);
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = error.to_string();
        assert!(
            text.contains("environment variable"),
            "{} {text}",
            case.module
        );
        assert!(!text.contains("sample-pw"), "{} {text}", case.module);
    }
}

#[test]
fn unsupported_builds_explain_where_each_module_works() {
    let work = Work::new(
        "import { getTransaction } from \"blasto:appstore\";\n@GET(\"/order\")\nfunction order(): string {\n    return getTransaction(\"abc123\") ?? \"none\";\n}\nfunction main(): void {}\n",
    );
    for (args, place) in [
        (&["--emit=cgi"][..], "CGI builds"),
        (&["--emit=asm"][..], "assembly listings"),
        (&["--target", "wasm32-wasip1"][..], "builds with --target"),
    ] {
        let args = [&["build", "cafe.blasto", "-o", "cafe.out"][..], args].concat();
        let output = work.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(place), "{stderr}");
        assert!(stderr.contains("Cloudflare Worker"), "{stderr}");
    }
}

#[test]
fn a_worker_check_accepts_each_sdk() {
    for case in CASES {
        let work = Work::new(&format!(
            "import {{ {} }} from \"blasto:{}\";\n@GET(\"/cafe\")\nfunction cafe(): string {{\n    return {} ?? \"none\";\n}}\nfunction main(): void {{}}\n",
            case.import, case.module, case.call
        ));
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{} {check:?}", case.module);
    }
    let work = Work::new(
        "import { getCompany } from \"blasto:quickbooks\";\n@GET(\"/company\")\nfunction company(): string {\n    return getCompany(\"abc123\") ?? \"none\";\n}\nfunction main(): void {}\n",
    );
    let worker = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "cafe-worker"]);
    let stderr = String::from_utf8_lossy(&worker.stderr);
    assert!(
        !stderr.contains("does not support Cloudflare Workers"),
        "{stderr}"
    );
}
