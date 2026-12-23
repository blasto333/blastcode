//! Exercise `blasto:azure`, `blasto:digitalocean` and `blasto:cloudflare`
//! through the CLI without opening a connection or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const AZURE: &str = r#"import { blobGet, blobPut, blobDelete, queueSend, getSecret } from "blasto:azure";

@GET("/menu")
function menu(): string {
    return blobGet("cafe-menu", "today.txt") ?? "Tea";
}

function save(container: string, text: string): string {
    if (const saved: string = blobPut(container, "today.txt", text, { accountEnv: "CAFE_ACCOUNT" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function order(queue: string): string {
    if (const id = queueSend(queue, "One tea")) {
        return id;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = blobDelete("cafe-menu", "today.txt") ?? "none";
    const secret = getSecret("menu-key", { vaultUrlEnv: "CAFE_VAULT" }) ?? "none";
    return removed + secret;
}

test(menu() === "Tea");
test(save("cafe-menu", "Tea") === "the network is off in tests");
test(save("a/b", "Tea") === "use a container name of 3 to 63 small letters, digits and single dashes");
test(order("Orders") === "use a queue name of 3 to 63 small letters, digits and single dashes");
test(others() === "nonenone");

function main(): void {
    blobPut("cafe-menu", "today.txt", "Tea");
    console.log(menu());
}
"#;

const DIGITALOCEAN: &str = r#"import { spacesGet, spacesPut, spacesDelete, apiGet, apiPost, apiDelete } from "blasto:digitalocean";

@GET("/menu")
function menu(): string {
    return spacesGet("cafe-menu", "today.txt") ?? "Tea";
}

function save(bucket: string, text: string): string {
    if (const saved: string = spacesPut(bucket, "today.txt", text, { regionEnv: "CAFE_REGION" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function look(path: string): string {
    if (const reply = apiGet(path, { tokenEnv: "CAFE_TOKEN" })) {
        return reply;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = spacesDelete("cafe-menu", "today.txt") ?? "none";
    const added = apiPost("/v2/tags", "{\"name\":\"cafe\"}") ?? "none";
    const gone = apiDelete("/v2/tags/cafe") ?? "none";
    return removed + added + gone;
}

test(menu() === "Tea");
test(save("cafe-menu", "Tea") === "the network is off in tests");
test(save("a/b", "Tea") === "use a bucket name of 3 to 63 small letters, digits and dashes");
test(look("/droplets") === "use a path that starts with /v2/, such as /v2/droplets");
test(others() === "nonenonenone");

function main(): void {
    spacesPut("cafe-menu", "today.txt", "Tea");
    console.log(menu());
}
"#;

const CLOUDFLARE: &str = r#"import { r2Get, r2Put, r2Delete, kvGet, kvPut, kvDelete, apiGet, apiPost } from "blasto:cloudflare";

@GET("/menu")
function menu(): string {
    return r2Get("today.txt") ?? "Tea";
}

function save(key: string, text: string): string {
    if (const saved: string = kvPut(key, text, { namespaceEnv: "CAFE_KV", binding: "MENU_KV" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function look(path: string): string {
    if (const reply = apiGet(path, { tokenEnv: "CAFE_TOKEN" })) {
        return reply;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const kept = r2Put("today.txt", "Tea", { bucketEnv: "CAFE_BUCKET" }) ?? "none";
    const removed = r2Delete("today.txt") ?? "none";
    const drink = kvGet("drink") ?? "none";
    const gone = kvDelete("drink") ?? "none";
    const added = apiPost("/zones", "{}") ?? "none";
    return kept + removed + drink + gone + added;
}

test(menu() === "Tea");
test(save("drink", "Tea") === "the network is off in tests");
test(save("", "Tea") === "use a key of 1 to 512 bytes");
test(look("/client/v4/zones") === "use a path such as /zones, without /client/v4 in front");
test(others() === "nonenonenonenonenone");

function main(): void {
    kvPut("drink", "Tea");
    console.log(menu());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto providers {} {}",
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
    for source in [AZURE, DIGITALOCEAN, CLOUDFLARE] {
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
fn generated_azure_code_uses_the_sdk_and_its_own_credentials() {
    let rust = Work::new(AZURE).rust();
    for part in [
        "azure_storage_blob::BlobServiceClient::new(url, credential, None)",
        "azure_storage_queue::QueueServiceClient::new(url, credential, None)",
        "azure_security_keyvault_secrets::SecretClient::new(&place, credential, None)",
        "ClientSecretCredential::new(&tenant, client, secret.into(), None)",
        "WorkloadIdentityCredential::new(None)",
        "DeveloperToolsCredential::new(None)",
        "rustls::crypto::ring::default_provider()",
        "std::env::var(key)",
        "unwrap_or(\"AZURE_STORAGE_ACCOUNT\")",
        "unwrap_or(\"AZURE_KEYVAULT_URL\")",
        "account_env: Some(\"CAFE_ACCOUNT\")",
        "vault_url_env: Some(\"CAFE_VAULT\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_azure_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_digitalocean_transport("));
}

#[test]
fn generated_digitalocean_code_reads_only_its_own_variables() {
    let rust = Work::new(DIGITALOCEAN).rust();
    for part in [
        "https://{region}.digitaloceanspaces.com",
        "https://api.digitalocean.com{}",
        "blasto_digitalocean_env(\"DO_SPACES_KEY\")",
        "blasto_digitalocean_env(\"DO_SPACES_SECRET\")",
        "unwrap_or(\"DO_SPACES_REGION\")",
        "unwrap_or(\"DIGITALOCEAN_TOKEN\")",
        "redirect::Policy::none()",
        "token.set_sensitive(true)",
        "region_env: Some(\"CAFE_REGION\")",
        "token_env: Some(\"CAFE_TOKEN\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    // The settings of an AWS account must not change where a request goes.
    assert!(!rust.contains("aws_config::"));
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_digitalocean_transport(").count(), 1);
}

#[test]
fn generated_cloudflare_code_reads_variables_outside_a_worker() {
    let rust = Work::new(CLOUDFLARE).rust();
    for part in [
        "https://{account}.r2.cloudflarestorage.com",
        "https://api.cloudflare.com/client/v4{path}",
        "/storage/kv/namespaces/{namespace}/values/{name}",
        "blasto_cloudflare_env(\"R2_ACCESS_KEY_ID\")",
        "blasto_cloudflare_env(\"R2_SECRET_ACCESS_KEY\")",
        "unwrap_or(\"CLOUDFLARE_API_TOKEN\")",
        "unwrap_or(\"CLOUDFLARE_ACCOUNT_ID\")",
        "unwrap_or(\"CLOUDFLARE_R2_BUCKET\")",
        "unwrap_or(\"CLOUDFLARE_KV_NAMESPACE_ID\")",
        "redirect::Policy::none()",
        "token.set_sensitive(true)",
        "namespace_env: Some(\"CAFE_KV\")",
        "binding: Some(\"MENU_KV\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("aws_config::"));
    assert!(!rust.contains("fn blasto_std_host("));
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_cloudflare_transport(").count(), 1);
}

#[test]
fn a_credential_in_the_source_is_rejected_without_repeating_it() {
    for (module, name, option, problem) in [
        ("azure", "getSecret", "vaultUrlEnv", "environment variable"),
        ("azure", "getSecret", "clientSecret", "unknown option"),
        ("digitalocean", "apiGet", "tokenEnv", "environment variable"),
        ("digitalocean", "apiGet", "token", "unknown option"),
        ("cloudflare", "apiGet", "tokenEnv", "environment variable"),
        ("cloudflare", "kvGet", "binding", "environment variable"),
        ("cloudflare", "kvGet", "apiToken", "unknown option"),
    ] {
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({name}(\"/menu\", {{ {option}: \"sample-pw\" }}));\n}}"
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
        ("azure", "blobGet", "blobGet(\"cafe-menu\", 5)"),
        ("azure", "queueSend", "queueSend(5, \"Tea\")"),
        ("digitalocean", "spacesGet", "spacesGet(\"cafe-menu\", 5)"),
        ("digitalocean", "apiGet", "apiGet(5)"),
        ("cloudflare", "r2Get", "r2Get(5)"),
        ("cloudflare", "kvPut", "kvPut(\"drink\", 5)"),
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
    for (source, module) in [(AZURE, "azure"), (DIGITALOCEAN, "digitalocean")] {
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
    for (source, has_worker) in [(AZURE, false), (DIGITALOCEAN, false), (CLOUDFLARE, true)] {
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
            assert_eq!(stderr.contains("Cloudflare Worker"), has_worker, "{stderr}");
            assert!(!work.0.join("cafe.out").exists());
        }
    }
}
