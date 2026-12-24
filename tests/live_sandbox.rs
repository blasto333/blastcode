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
        if key == "BLASTO_LIVE_SLACK_TOKEN" {
            assert!(value.starts_with("xoxb-"), "Slack requires a bot token");
        }
        if key == "BLASTO_LIVE_TWILIO_SID" {
            assert!(value.starts_with("AC"), "Twilio requires an account SID");
        }
        if key == "BLASTO_LIVE_SENDGRID_KEY" {
            assert!(value.starts_with("SG."), "SendGrid requires an API key");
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

fn object(text: &str) -> bool {
    json(text).is_object()
}

fn array_field(text: &str, name: &str) -> bool {
    json(text)[name].is_array()
}

fn compile_only(name: &str, source: &str, settings: &[(&str, &str)]) {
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
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
    cmd.current_dir(&work.0);
    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("BLASTO_LIVE_") {
            cmd.env_remove(key);
        }
    }
    let check = cmd.args(["check", "main.blasto"]).output().unwrap();
    assert!(
        check.status.success(),
        "{name}: blasto check failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    for &(key, _) in settings {
        match env::var(key) {
            Err(_) => {
                eprintln!("{name}: checked offline, skipped live write ({key} unset)");
                return;
            }
            Ok(value) if value.trim().is_empty() => panic!("{name}: set a nonempty {key}"),
            Ok(value) => {
                if key == "BLASTO_LIVE_SENDGRID_KEY" {
                    assert!(value.starts_with("SG."), "SendGrid requires an API key");
                }
            }
        }
    }
    eprintln!("{name}: checked offline, skipped live write");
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

#[test]
fn aws() {
    sandbox(
        "aws",
        r#"import { s3Get } from "blasto:aws";
import { get } from "blasto:env";
function main(): void {
    const bucket = get("AWS_BUCKET") ?? "";
    const key = get("AWS_KEY") ?? "";
    console.log(s3Get(bucket, key) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_AWS_ACCESS_KEY_ID", "AWS_ACCESS_KEY_ID"),
            ("BLASTO_LIVE_AWS_SECRET_ACCESS_KEY", "AWS_SECRET_ACCESS_KEY"),
            ("BLASTO_LIVE_AWS_REGION", "AWS_REGION"),
            ("BLASTO_LIVE_AWS_BUCKET", "AWS_BUCKET"),
            ("BLASTO_LIVE_AWS_KEY", "AWS_KEY"),
        ],
        |s| s == "blasto-ok",
    );
}

#[test]
fn s3() {
    sandbox(
        "s3",
        r#"import { get } from "blasto:s3";
import { get as envGet } from "blasto:env";
function main(): void {
    const bucket = envGet("S3_BUCKET") ?? "";
    const key = envGet("S3_KEY") ?? "";
    console.log(get(bucket, key) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_S3_ACCESS_KEY_ID", "AWS_ACCESS_KEY_ID"),
            ("BLASTO_LIVE_S3_SECRET_ACCESS_KEY", "AWS_SECRET_ACCESS_KEY"),
            ("BLASTO_LIVE_S3_REGION", "AWS_REGION"),
            ("BLASTO_LIVE_S3_BUCKET", "S3_BUCKET"),
            ("BLASTO_LIVE_S3_KEY", "S3_KEY"),
        ],
        |s| s == "blasto-ok",
    );
}

#[test]
fn sqs() {
    sandbox(
        "sqs",
        r#"import { receive } from "blasto:sqs";
import { get } from "blasto:env";
function main(): void {
    const queue = get("SQS_QUEUE_URL") ?? "";
    console.log(receive(queue) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_SQS_ACCESS_KEY_ID", "AWS_ACCESS_KEY_ID"),
            ("BLASTO_LIVE_SQS_SECRET_ACCESS_KEY", "AWS_SECRET_ACCESS_KEY"),
            ("BLASTO_LIVE_SQS_REGION", "AWS_REGION"),
            ("BLASTO_LIVE_SQS_QUEUE_URL", "SQS_QUEUE_URL"),
        ],
        |s| object(s) && json(s)["body"].is_string(),
    );
}

#[test]
fn openai() {
    sandbox(
        "openai",
        r#"import { listModels } from "blasto:openai";
function main(): void {
    console.log(listModels() ?? "");
}
"#,
        &[("BLASTO_LIVE_OPENAI_KEY", "OPENAI_API_KEY")],
        |s| array_field(s, "data"),
    );
}

#[test]
fn anthropic() {
    compile_only(
        "anthropic",
        r#"import { messages } from "blasto:anthropic";
function main(): void {
    console.log(messages("{\"model\":\"claude-3-haiku-20240307\",\"max_tokens\":1,\"messages\":[{\"role\":\"user\",\"content\":\"Tea\"}]}") ?? "");
}
"#,
        &[("BLASTO_LIVE_ANTHROPIC_KEY", "ANTHROPIC_API_KEY")],
    );
}

#[test]
fn xai() {
    sandbox(
        "xai",
        r#"import { listModels } from "blasto:xai";
function main(): void {
    console.log(listModels() ?? "");
}
"#,
        &[("BLASTO_LIVE_XAI_KEY", "XAI_API_KEY")],
        |s| array_field(s, "data"),
    );
}

#[test]
fn slack() {
    sandbox(
        "slack",
        r#"import { listChannels } from "blasto:slack";
function main(): void {
    console.log(listChannels() ?? "");
}
"#,
        &[("BLASTO_LIVE_SLACK_TOKEN", "SLACK_BOT_TOKEN")],
        |s| json(s)["ok"] == true,
    );
}

#[test]
fn discord() {
    sandbox(
        "discord",
        r#"import { getMe } from "blasto:discord";
function main(): void {
    console.log(getMe() ?? "");
}
"#,
        &[("BLASTO_LIVE_DISCORD_TOKEN", "DISCORD_BOT_TOKEN")],
        |s| json(s)["id"].is_string(),
    );
}

#[test]
fn twilio() {
    sandbox(
        "twilio",
        r#"import { listMessages } from "blasto:twilio";
function main(): void {
    console.log(listMessages() ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_TWILIO_SID", "TWILIO_ACCOUNT_SID"),
            ("BLASTO_LIVE_TWILIO_TOKEN", "TWILIO_AUTH_TOKEN"),
        ],
        |s| array_field(s, "messages"),
    );
}

#[test]
fn sendgrid() {
    compile_only(
        "sendgrid",
        r#"import { sendEmail } from "blasto:sendgrid";
function main(): void {
    console.log(sendEmail("{\"personalizations\":[{\"to\":[{\"email\":\"tea@example.com\"}]}],\"from\":{\"email\":\"cafe@example.com\"},\"subject\":\"Tea\",\"content\":[{\"type\":\"text/plain\",\"value\":\"Tea\"}]}") ?? "");
}
"#,
        &[("BLASTO_LIVE_SENDGRID_KEY", "SENDGRID_API_KEY")],
    );
}

#[test]
fn gmail() {
    sandbox(
        "gmail",
        r#"import { listLabels } from "blasto:gmail";
function main(): void {
    console.log(listLabels() ?? "");
}
"#,
        &[("BLASTO_LIVE_GMAIL_TOKEN", "GMAIL_ACCESS_TOKEN")],
        |s| array_field(s, "labels"),
    );
}

#[test]
fn gdrive() {
    sandbox(
        "gdrive",
        r#"import { listFiles } from "blasto:gdrive";
function main(): void {
    console.log(listFiles("") ?? "");
}
"#,
        &[("BLASTO_LIVE_GDRIVE_TOKEN", "GOOGLE_DRIVE_ACCESS_TOKEN")],
        |s| json(s).is_array(),
    );
}

#[test]
fn gdocs() {
    sandbox(
        "gdocs",
        r#"import { getDocument } from "blasto:gdocs";
import { get } from "blasto:env";
function main(): void {
    const id = get("GOOGLE_DOCS_DOCUMENT_ID") ?? "";
    console.log(getDocument(id) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_GDOCS_TOKEN", "GOOGLE_DOCS_ACCESS_TOKEN"),
            ("BLASTO_LIVE_GDOCS_ID", "GOOGLE_DOCS_DOCUMENT_ID"),
        ],
        object,
    );
}

#[test]
fn gsheets() {
    sandbox(
        "gsheets",
        r#"import { getSpreadsheet } from "blasto:gsheets";
import { get } from "blasto:env";
function main(): void {
    const id = get("GOOGLE_SHEETS_SPREADSHEET_ID") ?? "";
    console.log(getSpreadsheet(id) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_GSHEETS_TOKEN", "GOOGLE_SHEETS_ACCESS_TOKEN"),
            ("BLASTO_LIVE_GSHEETS_ID", "GOOGLE_SHEETS_SPREADSHEET_ID"),
        ],
        object,
    );
}

#[test]
fn gcalendar() {
    sandbox(
        "gcalendar",
        r#"import { listEvents } from "blasto:gcalendar";
function main(): void {
    console.log(listEvents("") ?? "");
}
"#,
        &[(
            "BLASTO_LIVE_GCALENDAR_TOKEN",
            "GOOGLE_CALENDAR_ACCESS_TOKEN",
        )],
        object,
    );
}

#[test]
fn gcontacts() {
    sandbox(
        "gcontacts",
        r#"import { listContacts } from "blasto:gcontacts";
function main(): void {
    console.log(listContacts("") ?? "");
}
"#,
        &[(
            "BLASTO_LIVE_GCONTACTS_TOKEN",
            "GOOGLE_CONTACTS_ACCESS_TOKEN",
        )],
        object,
    );
}

#[test]
fn dropbox() {
    sandbox(
        "dropbox",
        r#"import { listFolder } from "blasto:dropbox";
function main(): void {
    console.log(listFolder("") ?? "");
}
"#,
        &[("BLASTO_LIVE_DROPBOX_TOKEN", "DROPBOX_ACCESS_TOKEN")],
        |s| json(s).is_array(),
    );
}

#[test]
fn outlook() {
    sandbox(
        "outlook",
        r#"import { listLabels } from "blasto:outlook";
function main(): void {
    console.log(listLabels() ?? "");
}
"#,
        &[("BLASTO_LIVE_OUTLOOK_TOKEN", "OUTLOOK_ACCESS_TOKEN")],
        object,
    );
}

#[test]
fn onedrive() {
    sandbox(
        "onedrive",
        r#"import { listFiles } from "blasto:onedrive";
function main(): void {
    console.log(listFiles("") ?? "");
}
"#,
        &[("BLASTO_LIVE_ONEDRIVE_TOKEN", "ONEDRIVE_ACCESS_TOKEN")],
        object,
    );
}

#[test]
fn teams() {
    sandbox(
        "teams",
        r#"import { listTeams } from "blasto:teams";
function main(): void {
    console.log(listTeams() ?? "");
}
"#,
        &[("BLASTO_LIVE_TEAMS_TOKEN", "TEAMS_ACCESS_TOKEN")],
        object,
    );
}

#[test]
fn mscalendar() {
    sandbox(
        "mscalendar",
        r#"import { listEvents } from "blasto:mscalendar";
function main(): void {
    console.log(listEvents("") ?? "");
}
"#,
        &[("BLASTO_LIVE_MSCALENDAR_TOKEN", "MSCALENDAR_ACCESS_TOKEN")],
        object,
    );
}

#[test]
fn clickup() {
    sandbox(
        "clickup",
        r#"import { listTasks } from "blasto:clickup";
import { get } from "blasto:env";
function main(): void {
    const id = get("CLICKUP_LIST_ID") ?? "";
    console.log(listTasks(id) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_CLICKUP_TOKEN", "CLICKUP_ACCESS_TOKEN"),
            ("BLASTO_LIVE_CLICKUP_LIST_ID", "CLICKUP_LIST_ID"),
        ],
        object,
    );
}

#[test]
fn calendly() {
    sandbox(
        "calendly",
        r#"import { getUser } from "blasto:calendly";
function main(): void {
    console.log(getUser() ?? "");
}
"#,
        &[("BLASTO_LIVE_CALENDLY_TOKEN", "CALENDLY_ACCESS_TOKEN")],
        object,
    );
}

#[test]
fn coinbase() {
    sandbox(
        "coinbase",
        r#"import { getAccounts } from "blasto:coinbase";
function main(): void {
    console.log(getAccounts() ?? "");
}
"#,
        &[("BLASTO_LIVE_COINBASE_TOKEN", "COINBASE_TOKEN")],
        object,
    );
}

#[test]
fn x() {
    sandbox(
        "x",
        r#"import { getUser } from "blasto:x";
import { get } from "blasto:env";
function main(): void {
    const id = get("X_USER_ID") ?? "";
    console.log(getUser(id) ?? "");
}
"#,
        &[
            ("BLASTO_LIVE_X_TOKEN", "X_ACCESS_TOKEN"),
            ("BLASTO_LIVE_X_USER_ID", "X_USER_ID"),
        ],
        object,
    );
}

#[test]
fn pagerduty() {
    compile_only(
        "pagerduty",
        r#"import { trigger } from "blasto:pagerduty";
function main(): void {
    console.log(trigger("Tea is ready") ?? "");
}
"#,
        &[("BLASTO_LIVE_PAGERDUTY_TOKEN", "PAGERDUTY_TOKEN")],
    );
}

#[test]
fn datadog() {
    compile_only(
        "datadog",
        r#"import { metric } from "blasto:datadog";
function main(): void {
    console.log(metric("cafe.cups", "1") ?? "");
}
"#,
        &[("BLASTO_LIVE_DATADOG_KEY", "DATADOG_API_KEY")],
    );
}

#[test]
fn mysql() {
    sandbox(
        "mysql",
        r#"import { queryOne } from "blasto:mysql";
function main(): void {
    console.log(queryOne("SELECT 1 AS answer") ?? "");
}
"#,
        &[("BLASTO_LIVE_MYSQL_URL", "MYSQL_URL")],
        |s| json(s)["answer"] == 1,
    );
}

#[test]
fn sql() {
    sandbox(
        "sql",
        r#"import { queryOne } from "blasto:sql";
function main(): void {
    console.log(queryOne("SELECT 1 AS answer") ?? "");
}
"#,
        &[("BLASTO_LIVE_SQL_URL", "DATABASE_URL")],
        |s| json(s)["answer"] == 1,
    );
}
