//! Exercise the Phase 2 modules through the CLI without opening a connection
//! or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Case {
    module: &'static str,
    source: &'static str,
    native: &'static [&'static str],
    secret: &'static str,
}

const CASES: &[Case] = &[
    Case {
        module: "postgres",
        source: r#"import { query } from "blasto:postgres";
function main(): void { console.log(query("SELECT 1") ?? "[]"); }
test((query("SELECT 1") ?? "off") === "off");
"#,
        native: &[
            "sqlx::query::<sqlx::Postgres>",
            "POSTGRES_REST_URL",
            "POSTGRES_URL",
        ],
        secret: "query(\"SELECT 1\", { urlEnv: \"postgres://sam:sample-pw@db.test/menu\" })",
    },
    Case {
        module: "mysql",
        source: r#"import { query } from "blasto:mysql";
function main(): void { console.log(query("SELECT 1") ?? "[]"); }
"#,
        native: &["sqlx::query::<sqlx::MySql>", "MYSQL_REST_URL", "MYSQL_URL"],
        secret: "query(\"SELECT 1\", { urlEnv: \"mysql://sam:sample-pw@db.test/menu\" })",
    },
    Case {
        module: "kafka",
        source: r#"import { produce } from "blasto:kafka";
function main(): void { console.log(produce("orders", "Tea") ?? "none"); }
"#,
        native: &[
            "rskafka::client::ClientBuilder",
            "KAFKA_REST_URL",
            "KAFKA_BROKERS",
        ],
        secret: "produce(\"orders\", \"Tea\", { urlEnv: \"not a name\" })",
    },
    Case {
        module: "rabbitmq",
        source: r#"import { publish } from "blasto:rabbitmq";
function main(): void { console.log(publish("orders", "Tea") ?? "none"); }
"#,
        native: &["Connection::connect", "RABBITMQ_REST_URL", "RABBITMQ_URL"],
        secret: "publish(\"orders\", \"Tea\", { urlEnv: \"amqp://sam:sample-pw@db.test\" })",
    },
    Case {
        module: "sqs",
        source: r#"import { send } from "blasto:sqs";
function main(): void { console.log(send("https://sqs.us-east-1.amazonaws.com/1/orders", "Tea") ?? "none"); }
"#,
        native: &["aws_sdk_sqs::Client::new", "SQS_ENDPOINT_URL"],
        secret: "send(\"queue\", \"Tea\", { restEnv: \"https://sam:sample-pw@example.com\" })",
    },
    Case {
        module: "supabase",
        source: r#"import { select } from "blasto:supabase";
function main(): void { console.log(select("menu", "select=name") ?? "[]"); }
"#,
        native: &["SUPABASE_URL", "SUPABASE_KEY", "reqwest::blocking::Client"],
        secret: "select(\"menu\", \"select=name\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "firebase",
        source: r#"import { get } from "blasto:firebase";
function main(): void { console.log(get("menus/today") ?? "none"); }
"#,
        native: &["FIREBASE_URL", "FIREBASE_TOKEN"],
        secret: "get(\"menus/today\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "auth0",
        source: r#"import { getUser } from "blasto:auth0";
function main(): void { console.log(getUser("auth0|1") ?? "none"); }
"#,
        native: &["AUTH0_DOMAIN", "AUTH0_TOKEN"],
        secret: "getUser(\"auth0|1\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "clerk",
        source: r#"import { getUser } from "blasto:clerk";
function main(): void { console.log(getUser("user_1") ?? "none"); }
"#,
        native: &["CLERK_API_URL", "CLERK_SECRET_KEY"],
        secret: "getUser(\"user_1\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "s3",
        source: r#"import { get } from "blasto:s3";
function main(): void { console.log(get("cafe-menu", "today.txt") ?? "none"); }
"#,
        native: &["aws_sdk_s3::Client::new", "S3_ENDPOINT_URL"],
        secret:
            "get(\"cafe-menu\", \"today.txt\", { restEnv: \"https://sam:sample-pw@example.com\" })",
    },
    Case {
        module: "r2",
        source: r#"import { get } from "blasto:r2";
function main(): void { console.log(get("today.txt") ?? "none"); }
"#,
        native: &[
            "aws_sdk_s3::Client::from_conf",
            "R2_ENDPOINT_URL",
            "R2_BUCKET",
        ],
        secret: "get(\"today.txt\", { restEnv: \"https://sam:sample-pw@example.com\" })",
    },
    Case {
        module: "datadog",
        source: r#"import { metric } from "blasto:datadog";
function main(): void { console.log(metric("cafe.cups", "3") ?? "none"); }
"#,
        native: &["DATADOG_URL", "DATADOG_API_KEY"],
        secret: "metric(\"cafe.cups\", \"3\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "sentry",
        source: r#"import { capture } from "blasto:sentry";
function main(): void { console.log(capture("menu missing") ?? "none"); }
"#,
        native: &["SENTRY_URL", "SENTRY_TOKEN"],
        secret: "capture(\"menu missing\", { tokenEnv: \"sample-pw\" })",
    },
    Case {
        module: "pagerduty",
        source: r#"import { trigger } from "blasto:pagerduty";
function main(): void { console.log(trigger("oven down") ?? "none"); }
"#,
        native: &["PAGERDUTY_URL", "PAGERDUTY_TOKEN"],
        secret: "trigger(\"oven down\", { tokenEnv: \"sample-pw\" })",
    },
];

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto phase2 {} {}",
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
fn generated_code_uses_the_native_client_and_reads_settings_when_it_runs() {
    for case in CASES {
        let rust = Work::new(case.source).rust();
        for part in case.native {
            assert!(rust.contains(part), "{}: {part}", case.module);
        }
        assert!(
            !rust.contains("Err(\"the network is off"),
            "{}",
            case.module
        );
        let transport = format!("fn blasto_{}_transport(", case.module);
        assert_eq!(rust.matches(&transport).count(), 1, "{}", case.module);
    }
}

#[test]
fn a_secret_in_the_source_is_rejected_without_repeating_it() {
    for case in CASES {
        let name = case.secret.split('(').next().unwrap();
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{}\";\nfunction main(): void {{\nconsole.log({});\n}}",
            case.module, case.secret
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success(), "{}", case.module);
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("name of an environment variable"), "{text}");
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn check_and_test_stay_offline() {
    for case in CASES {
        let work = Work::new(case.source);
        let check = work.run(&["check", "cafe.blasto"]);
        assert!(check.status.success(), "{} {check:?}", case.module);
        if case.source.contains("test(") {
            let test = work.run(&["test", "cafe.blasto"]);
            assert!(test.status.success(), "{} {test:?}", case.module);
        }
        let rust = work.rust();
        assert!(rust.contains(&format!("fn blasto_{}_transport(", case.module)));
    }
}

fn wasm32_ready() -> bool {
    Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .ok()
        .is_some_and(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.trim() == "wasm32-wasip1")
        })
}

#[test]
fn worker_builds_use_the_portable_host() {
    // cargo test runs before CI installs wasm32-wasip1. The compiler unit test
    // still checks that Worker Rust leaves native crates out.
    if !wasm32_ready() {
        eprintln!("skipping Worker compile: rustup target add wasm32-wasip1");
        return;
    }
    for case in CASES {
        let work = Work::new(&format!(
            "{}\n@GET(\"/menu\") function menu(): string {{ return \"ok\"; }}\n",
            case.source
        ));
        let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "worker"]);
        assert!(output.status.success(), "{} {output:?}", case.module);
        let rust = fs::read_to_string(work.0.join("worker/program.rs")).unwrap_or_else(|_| {
            fs::read_dir(work.0.join("worker"))
                .unwrap()
                .filter_map(|entry| entry.ok())
                .map(|entry| fs::read_to_string(entry.path()).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n")
        });
        for native in [
            "sqlx::",
            "reqwest::",
            "aws_sdk_",
            "rskafka::",
            "lapin::",
            "mongodb::",
        ] {
            assert!(!rust.contains(native), "{} {native}", case.module);
        }
    }
}

#[test]
fn a_wrong_input_type_points_to_the_call() {
    let work = Work::new(
        "import { select } from \"blasto:supabase\";\nfunction main(): void {\nconsole.log(select(5, \"q\"));\n}",
    );
    let output = work.run(&["check", "cafe.blasto", "--json"]);
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["ok"], false);
    assert_eq!(error["line"], 3, "{error}");
}
