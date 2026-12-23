//! Exercise `blasto:aws` and `blasto:gcp` through the CLI without opening a
//! connection or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const AWS: &str = r#"import { s3Get, s3Put, s3Delete, sqsSend, getSecret } from "blasto:aws";

@GET("/menu")
function menu(): string {
    return s3Get("cafe-menu", "today.txt") ?? "Tea";
}

function save(bucket: string, text: string): string {
    if (const saved: string = s3Put(bucket, "today.txt", text, { regionEnv: "CAFE_REGION" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function order(queue: string): string {
    if (const id = sqsSend(queue, "One tea")) {
        return id;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = s3Delete("cafe-menu", "today.txt") ?? "none";
    const secret = getSecret("menu-key") ?? "none";
    return removed + secret;
}

test(menu() === "Tea");
test(save("cafe-menu", "Tea") === "the network is off in tests");
test(save("a/b", "Tea") === "use a bucket name of 3 to 63 letters, digits, dots and dashes");
test(order("orders") === "use the full address of the queue, starting with https://");
test(others() === "nonenone");

function main(): void {
    s3Put("cafe-menu", "today.txt", "Tea");
    console.log(menu());
}
"#;

const GCP: &str = r#"import { storageGet, storagePut, storageDelete, pubsubPublish, getSecret } from "blasto:gcp";

@GET("/menu")
function menu(): string {
    return storageGet("cafe-menu", "today.txt") ?? "Tea";
}

function save(bucket: string, text: string): string {
    if (const saved: string = storagePut(bucket, "today.txt", text)) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function order(topic: string): string {
    if (const id = pubsubPublish(topic, "One tea", { projectEnv: "CAFE_PROJECT" })) {
        return id;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = storageDelete("cafe-menu", "today.txt") ?? "none";
    const secret = getSecret("menu-key") ?? "none";
    return removed + secret;
}

test(menu() === "Tea");
test(save("cafe-menu", "Tea") === "the network is off in tests");
test(save("a/b", "Tea") === "use a bucket name of 3 or more letters, digits, dots and dashes");
test(order("a/b") === "use a topic such as orders or projects/cafe/topics/orders");
test(others() === "nonenone");

function main(): void {
    storagePut("cafe-menu", "today.txt", "Tea");
    console.log(menu());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto cloud {} {}",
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
    for source in [AWS, GCP] {
        let work = Work::new(source);
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{check:?}");
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{tests:?}");
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        assert_eq!(report["tests"], 5);
        assert!(!work.0.join("target").exists());
    }
}

#[test]
fn generated_aws_code_uses_the_sdk_and_its_own_credentials() {
    let rust = Work::new(AWS).rust();
    for part in [
        "aws_config::defaults(aws_config::BehaviorVersion::latest())",
        "aws_sdk_s3::Client::new(&config)",
        "aws_sdk_sqs::Client::new(&config)",
        "aws_sdk_secretsmanager::Client::new(&config)",
        "Provider::Rustls(CryptoMode::Ring)",
        "std::env::var(key)",
        "region_env: Some(\"CAFE_REGION\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    for part in ["credentials_provider(", "Credentials::new("] {
        assert!(!rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_aws_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_gcp_transport("));
}

#[test]
fn generated_google_code_uses_the_client_libraries_and_their_credentials() {
    let rust = Work::new(GCP).rust();
    for part in [
        "google_cloud_storage::client::Storage",
        "google_cloud_storage::client::StorageControl",
        "google_cloud_pubsub::client::BasePublisher",
        "google_cloud_secretmanager_v1::client::SecretManagerService",
        "rustls::crypto::ring::default_provider()",
        "std::env::var(key)",
        "unwrap_or(\"GOOGLE_CLOUD_PROJECT\")",
        "project_env: Some(\"CAFE_PROJECT\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("with_credentials("));
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_gcp_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_aws_transport("));
}

#[test]
fn a_credential_in_the_source_is_rejected_without_repeating_it() {
    for (module, options, problem) in [
        ("aws", "regionEnv: \"sample-pw\"", "environment variable"),
        ("aws", "secretAccessKey: \"sample-pw\"", "unknown option"),
        ("gcp", "projectEnv: \"sample-pw\"", "environment variable"),
        ("gcp", "credentials: \"sample-pw\"", "unknown option"),
    ] {
        let work = Work::new(&format!(
            "import {{ getSecret }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log(getSecret(\"menu-key\", {{ {options} }}));\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["line"], 3, "{error}");
        let text = error.to_string();
        assert!(text.contains(problem), "{text}");
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn a_wrong_type_points_to_the_call() {
    for (module, name, call) in [
        ("aws", "s3Get", "s3Get(\"cafe-menu\", 5)"),
        ("aws", "sqsSend", "sqsSend(5, \"Tea\")"),
        ("gcp", "storageGet", "storageGet(\"cafe-menu\", 5)"),
        ("gcp", "pubsubPublish", "pubsubPublish(\"orders\", 5)"),
    ] {
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success(), "{call}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false);
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn a_worker_build_stops_before_it_needs_any_tools() {
    for (source, module) in [(AWS, "aws"), (GCP, "gcp")] {
        let work = Work::new(source);
        let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "worker"]);
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8(output.stderr).unwrap();
        let problem = format!("`blasto:{module}` does not support Cloudflare Workers");
        assert!(stderr.contains(&problem), "{stderr}");
        assert!(
            stderr.contains("Use a native program or a native server"),
            "{stderr}"
        );
        assert!(stderr.contains("cafe.blasto:5"), "{stderr}");
        assert!(!work.0.join("worker").exists());
    }
}

#[test]
fn other_unsupported_builds_explain_where_each_module_works() {
    for source in [AWS, GCP] {
        let work = Work::new(source);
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
            assert!(stderr.contains("a native program"), "{stderr}");
            assert!(!work.0.join("cafe.out").exists());
        }
    }
}
