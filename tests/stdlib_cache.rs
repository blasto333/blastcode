//! Exercise `blasto:redis` and `blasto:memcached` through the CLI without
//! opening a connection or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const REDIS: &str = r#"import { get, set, del, exists, incr } from "blasto:redis";

@GET("/menu")
function menu(): string {
    return get("menu") ?? "Tea";
}

function save(key: string, seconds: u32): string {
    if (const saved: string = set(key, "Tea", { urlEnv: "CAFE_REDIS_URL", ttlSeconds: seconds })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = del("menu") ?? "none";
    const found = exists("menu", { binding: "MENU_KV" }) ?? "none";
    const visits = incr("visits") ?? "none";
    return removed + found + visits;
}

test(menu() === "Tea");
test(save("menu", 60) === "the network is off in tests");
test(save("menu", 0) === "use a ttlSeconds of 1 or more");
test(save("", 60) === "use a key of 1 to 512 bytes");
test(others() === "nonenonenone");

function main(): void {
    set("menu", "Tea", { ttlSeconds: 300 });
    console.log(menu());
}
"#;

const MEMCACHED: &str = r#"import { get, set, del, incr } from "blasto:memcached";

@GET("/menu")
function menu(): string {
    return get("menu") ?? "Tea";
}

function save(key: string, seconds: u32): string {
    if (const saved = set(key, "Tea", { urlEnv: "CAFE_CACHE_URL", ttlSeconds: seconds })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = del("menu") ?? "none";
    const visits = incr("visits") ?? "none";
    return removed + visits;
}

test(menu() === "Tea");
test(save("menu", 60) === "the network is off in tests");
test(save("menu", 2592001) === "use a ttlSeconds from 1 to 2592000, which is 30 days");
test(save("hot tea", 60) === "use a key of 1 to 250 bytes without spaces");
test(others() === "nonenone");

function main(): void {
    set("menu", "Tea");
    console.log(menu());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto cache {} {}",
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
    for source in [REDIS, MEMCACHED] {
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
fn generated_redis_code_uses_the_client_and_reads_the_address_when_it_runs() {
    let rust = Work::new(REDIS).rust();
    for part in [
        "redis::Client::open(url)",
        "get_connection_with_timeout(wait)",
        "rustls::crypto::ring::default_provider()",
        "redis::cmd(\"GET\")",
        "command.arg(\"EX\").arg(seconds)",
        "std::env::var(key)",
        "unwrap_or(\"REDIS_URL\")",
        "url_env: Some(\"CAFE_REDIS_URL\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_redis_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_memcached_transport("));
}

#[test]
fn generated_memcached_code_uses_the_client_and_reads_the_address_when_it_runs() {
    let rust = Work::new(MEMCACHED).rust();
    for part in [
        "memcache::Client::builder()",
        "client.set(key, request.value.as_str(), request.ttl_seconds)",
        "client.delete(key)",
        "client.increment(key, 1)",
        "std::env::var(key)",
        "unwrap_or(\"MEMCACHED_URL\")",
        "url_env: Some(\"CAFE_CACHE_URL\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_memcached_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_redis_transport("));
}

#[test]
fn an_address_in_the_source_is_rejected_without_repeating_it() {
    for (module, scheme) in [("redis", "redis"), ("memcached", "memcache")] {
        let work = Work::new(&format!(
            "import {{ get }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log(get(\"menu\", {{ urlEnv: \"{scheme}://sam:sample-pw@cache.test\" }}));\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["line"], 3, "{error}");
        let text = error.to_string();
        assert!(text.contains("name of an environment variable"), "{text}");
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn a_wrong_type_points_to_the_call() {
    for module in ["redis", "memcached"] {
        for call in [
            "set(5, \"Tea\")",
            "set(\"menu\", \"Tea\", { ttlSeconds: \"60\" })",
        ] {
            let work = Work::new(&format!(
                "import {{ set }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
            ));
            let output = work.run(&["check", "cafe.blasto", "--json"]);
            assert!(!output.status.success(), "{call}");
            let error: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(error["ok"], false);
            assert_eq!(error["line"], 3, "{error}");
        }
    }
}

#[test]
fn memcached_stops_a_worker_build_before_it_needs_any_tools() {
    let work = Work::new(MEMCACHED);
    let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "worker"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("`blasto:memcached` does not support Cloudflare Workers"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Use a native program or a native server"),
        "{stderr}"
    );
    assert!(stderr.contains("cafe.blasto:5"), "{stderr}");
    assert!(!work.0.join("worker").exists());
}

#[test]
fn other_unsupported_builds_explain_where_each_module_works() {
    for (source, has_worker) in [(REDIS, true), (MEMCACHED, false)] {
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
