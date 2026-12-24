//! Always check each example. Only a configured sandbox runs native code.
use serde_json::Value;
use std::{env, fs, path::PathBuf, process::Command};

struct Work(PathBuf);

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sandbox(name: &str, source: &str, settings: &[(&str, &str)], valid: fn(&str) -> bool) {
    let dir = env::temp_dir().join(format!("blasto-live-{name}-{}", std::process::id()));
    #[allow(unused_mut)]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).unwrap();
    let work = Work(dir);
    fs::write(work.0.join("main.blasto"), source).unwrap();
    let cli = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
        cmd.current_dir(&work.0);
        for (key, _) in env::vars_os() {
            if key.to_string_lossy().starts_with("BLASTO_LIVE_") {
                cmd.env_remove(key);
            }
        }
        cmd
    };
    let check = cli().args(["check", "main.blasto"]).output().unwrap();
    assert!(
        check.status.success(),
        "{name}: blasto check failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    let bin = format!("probe{}", env::consts::EXE_SUFFIX);
    let mut probe = Command::new(work.0.join(&bin));
    // Don't inherit alternate endpoints, proxy settings or other credentials.
    probe.current_dir(&work.0).env_clear();
    for &(key, target) in settings {
        let Some(value) = env::var_os(key) else {
            eprintln!("{name}: checked offline, skipped live test ({key} unset)");
            return;
        };
        let value = value
            .to_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| panic!("{name}: set a nonempty {key}"));
        if key == "BLASTO_LIVE_STRIPE_KEY" {
            assert!(
                value.starts_with("sk_test_"),
                "Stripe requires a test secret key"
            );
        }
        probe.env(target, value);
    }
    let build = cli()
        .args(["build", "main.blasto", "-o", &bin])
        .output()
        .unwrap();
    assert!(build.status.success(), "{name}: native build failed");
    let reply = probe.output().unwrap();
    // Never include service output in assertion diagnostics.
    assert!(
        reply.status.success() && std::str::from_utf8(&reply.stdout).is_ok_and(|s| valid(s.trim())),
        "{name}: live request failed or returned an unexpected reply"
    );
    eprintln!("{name}: live response verified");
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

#[test]
fn postgres() {
    sandbox(
        "postgres",
        r#"import { queryOne } from "blasto:postgres";
function main(): void {
    console.log(queryOne("SELECT 42::bigint AS answer") ?? "");
}
"#,
        &[("BLASTO_LIVE_POSTGRES_URL", "POSTGRES_URL")],
        |s| json(s)["answer"] == 42,
    );
}

#[test]
fn redis() {
    sandbox(
        "redis",
        r#"import { exists } from "blasto:redis";
function main(): void {
    console.log(exists("blasto:live:probe") ?? "");
}
"#,
        &[("BLASTO_LIVE_REDIS_URL", "REDIS_URL")],
        |s| matches!(s, "0" | "1"),
    );
}

#[test]
fn r2() {
    sandbox(
        "r2",
        r#"import { get } from "blasto:r2";
function main(): void {
    console.log(get("blasto-live.txt") ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_R2_ACCOUNT_ID", "CLOUDFLARE_ACCOUNT_ID"),
            ("BLASTO_LIVE_R2_BUCKET", "R2_BUCKET"),
            ("BLASTO_LIVE_R2_ACCESS_KEY_ID", "R2_ACCESS_KEY_ID"),
            ("BLASTO_LIVE_R2_SECRET_ACCESS_KEY", "R2_SECRET_ACCESS_KEY"),
        ],
        |s| s == "blasto-ok",
    );
}

#[test]
fn stripe() {
    sandbox(
        "stripe",
        r#"import { getCustomer } from "blasto:stripe";
import { get } from "blasto:env";
function main(): void {
    const id = get("STRIPE_CUSTOMER_ID") ?? "";
    console.log(getCustomer(id) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_STRIPE_KEY", "STRIPE_SECRET_KEY"),
            ("BLASTO_LIVE_STRIPE_CUSTOMER_ID", "STRIPE_CUSTOMER_ID"),
        ],
        |s| {
            let customer = json(s);
            customer["object"] == "customer"
                && customer["livemode"] == false
                && customer["id"] == env::var("BLASTO_LIVE_STRIPE_CUSTOMER_ID").unwrap()
        },
    );
}

#[test]
fn github() {
    sandbox(
        "github",
        r#"import { getUser } from "blasto:github";
function main(): void {
    console.log(getUser("octocat") ?? "");
}
"#,
        &[("BLASTO_LIVE_GITHUB_TOKEN", "GITHUB_TOKEN")],
        |s| json(s)["login"] == "octocat",
    );
}

#[test]
fn cloudflare() {
    sandbox(
        "cloudflare",
        r#"import { apiGet } from "blasto:cloudflare";
function main(): void {
    console.log(apiGet("/user/tokens/verify") ?? "");
}
"#,
        &[("BLASTO_LIVE_CF_TOKEN", "CLOUDFLARE_API_TOKEN")],
        |s| {
            let reply = json(s);
            reply["success"] == true && reply["result"]["status"] == "active"
        },
    );
}
