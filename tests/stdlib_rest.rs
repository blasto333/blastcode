//! Exercise the Phase 1 REST modules through the CLI and a local mock server.
//!
//! `cargo test --offline` compiles the generated Rust with the small `reqwest`
//! stand-in in `tests/support`. No test calls an outside service.
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MODULES: &[(&str, &str, &str)] = &[
    (
        "stripe",
        "createCustomer, getCustomer, createPaymentIntent, getPaymentIntent, createRefund",
        r#"if (action === "createCustomer") { if (const reply = createCustomer(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getCustomer") { if (const reply = getCustomer(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createPaymentIntent") { if (const reply = createPaymentIntent(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getPaymentIntent") { if (const reply = getPaymentIntent(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createRefund") { if (const reply = createRefund(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "retry") { if (const reply = getCustomer(text, { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 2 })) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "slack",
        "postMessage, updateMessage, listChannels, getUser",
        r#"if (action === "postMessage") { if (const reply = postMessage("cafe", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "updateMessage") { if (const reply = updateMessage("cafe", "1.2", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listChannels") { if (const reply = listChannels(cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getUser") { if (const reply = getUser(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "twilio",
        "sendSms, getMessage, listMessages",
        r#"if (action === "sendSms") { if (const reply = sendSms("+15551212", "+15550000", text, twilio)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getMessage") { if (const reply = getMessage(text, twilio)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listMessages") { if (const reply = listMessages(twilio)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "sendgrid",
        "sendEmail",
        r#"if (action === "sendEmail") { if (const reply = sendEmail(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "resend",
        "sendEmail, getEmail",
        r#"if (action === "sendEmail") { if (const reply = sendEmail(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getEmail") { if (const reply = getEmail(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "discord",
        "sendMessage, getChannel, editMessage, deleteMessage, getMe",
        r#"if (action === "sendMessage") { if (const reply = sendMessage("123", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getChannel") { if (const reply = getChannel(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "editMessage") { if (const reply = editMessage("123", "456", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "deleteMessage") { if (const reply = deleteMessage("123", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getMe") { if (const reply = getMe(cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "openai",
        "chat, embeddings, listModels",
        r#"if (action === "chat") { if (const reply = chat(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "embeddings") { if (const reply = embeddings(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listModels") { if (const reply = listModels(cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "anthropic",
        "messages",
        r#"if (action === "messages") { if (const reply = messages(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "xai",
        "chat, listModels",
        r#"if (action === "chat") { if (const reply = chat(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listModels") { if (const reply = listModels(cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "github",
        "getRepo, listIssues, createIssue, getUser, listPulls",
        r#"if (action === "getRepo") { if (const reply = getRepo("cafe", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listIssues") { if (const reply = listIssues("cafe", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createIssue") { if (const reply = createIssue("cafe", "menu", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getUser") { if (const reply = getUser(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listPulls") { if (const reply = listPulls("cafe", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "linear",
        "query, createIssue, getIssue",
        r#"if (action === "query") { if (const reply = query(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createIssue") { if (const reply = createIssue(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getIssue") { if (const reply = getIssue(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "notion",
        "getPage, queryDatabase, createPage, search",
        r#"if (action === "getPage") { if (const reply = getPage(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "queryDatabase") { if (const reply = queryDatabase("db1", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createPage") { if (const reply = createPage(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "search") { if (const reply = search(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "hubspot",
        "getContact, createContact, updateContact, listContacts",
        r#"if (action === "getContact") { if (const reply = getContact(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createContact") { if (const reply = createContact(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "updateContact") { if (const reply = updateContact("42", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "listContacts") { if (const reply = listContacts(cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
    (
        "salesforce",
        "query, getRecord, createRecord, updateRecord",
        r#"if (action === "query") { if (const reply = query(text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "getRecord") { if (const reply = getRecord("Account", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "createRecord") { if (const reply = createRecord("Account", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }
if (action === "updateRecord") { if (const reply = updateRecord("Account", "001", text, cafe)) { return reply; } else (const reason) { return "failed " + reason; } }"#,
    ),
];

fn source(module: &str, names: &str, calls: &str) -> String {
    let cafe = "{ tokenEnv: \"CAFE_TOKEN\", baseUrlEnv: \"CAFE_BASE\", maxRetries: 0 }";
    let twilio = "{ tokenEnv: \"CAFE_TOKEN\", baseUrlEnv: \"CAFE_BASE\", accountEnv: \"CAFE_ACCOUNT\", maxRetries: 0 }";
    let calls = calls
        .replace("twilio)", &format!("{twilio})"))
        .replace("cafe)", &format!("{cafe})"));
    format!(
        "import {{ {names} }} from \"blasto:{module}\";\n\
         export function {module}(action: string, text: string): string {{\n\
             {calls}\n\
             return \"unknown\";\n\
         }}\n"
    )
}

fn project() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rest mock");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let mut main = String::new();
    let mut choose = String::new();
    for (module, names, calls) in MODULES {
        fs::write(
            dir.join(format!("{module}.blasto")),
            source(module, names, calls),
        )
        .unwrap();
        main += &format!("import {{ {module} }} from \"./{module}.blasto\";\n");
        choose +=
            &format!("if (module === \"{module}\") {{ console.log({module}(action, text)); }}\n");
    }
    main += &format!(
        "function main(module: string, action: string, text: string): void {{\n{choose}}}\n"
    );
    fs::write(dir.join("main.blasto"), main).unwrap();
    dir
}

fn finish(command: &mut Command) {
    let output = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}\n{stderr}");
}

fn blasto(dir: &Path, args: &[&str]) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
    finish(command.current_dir(dir).args(args));
}

fn program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let dir = project();
        blasto(
            &dir,
            &["build", "main.blasto", "--emit=rust", "-o", "main.rs"],
        );
        let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/reqwest.rs");
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let mut command = Command::new(&rustc);
        command
            .current_dir(&dir)
            .args(["--edition=2021", "--crate-type=rlib"]);
        finish(
            command
                .args(["--cap-lints=allow", "--crate-name=reqwest"])
                .arg(library),
        );
        let program = format!("main{}", std::env::consts::EXE_SUFFIX);
        let mut command = Command::new(&rustc);
        command
            .current_dir(&dir)
            .args(["--edition=2021", "main.rs", "-o"]);
        finish(
            command
                .arg(&program)
                .args(["--extern", "reqwest=libreqwest.rlib"]),
        );
        dir.join(program)
    })
}

#[derive(Clone, Debug)]
struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }

    fn text(&self) -> &str {
        std::str::from_utf8(&self.body).unwrap()
    }
}

struct Mock {
    url: String,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Mock {
    fn new(
        answer: impl Fn(&Request, usize) -> (u16, &'static str) + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve(stream, &log, &answer);
            }
        });
        Self { url, seen }
    }

    fn always(body: &'static str) -> Self {
        Self::new(move |_, _| (200, body))
    }

    fn seen(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }

    fn only(&self) -> Request {
        let seen = self.seen();
        assert_eq!(seen.len(), 1, "{seen:?}");
        seen[0].clone()
    }
}

fn serve(
    stream: TcpStream,
    log: &Mutex<Vec<Request>>,
    answer: &dyn Fn(&Request, usize) -> (u16, &'static str),
) -> Option<()> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .ok()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut start = line.split_whitespace().map(str::to_owned);
    let (method, path) = (start.next()?, start.next()?);
    let mut headers = HashMap::new();
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.trim_end().split_once(':') else {
            break;
        };
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    let size = headers
        .get("content-length")
        .and_then(|size| size.parse().ok());
    let mut body = vec![0; size.unwrap_or(0)];
    reader.read_exact(&mut body).ok()?;
    let request = Request {
        method,
        path,
        headers,
        body,
    };
    let number = {
        let mut log = log.lock().unwrap();
        log.push(request.clone());
        log.len() - 1
    };
    let (status, body) = answer(&request, number);
    let stream = reader.get_mut();
    write!(
        stream,
        "HTTP/1.1 {status} Mock\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .ok()?;
    stream.flush().ok()
}

fn call(module: &str, action: &str, text: &str, mock: &Mock) -> Result<String, String> {
    let mut command = Command::new(program());
    for name in ["http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
        command.env_remove(name);
    }
    let output = command
        .env("CAFE_TOKEN", "sample-token")
        .env("CAFE_BASE", &mock.url)
        .env("CAFE_ACCOUNT", "ACcafe")
        .args([module, action, text])
        .output()
        .unwrap();
    assert!(output.status.success(), "{module} {action}: {output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let text = text.trim_end_matches(['\r', '\n']);
    assert_ne!(text, "unknown", "{module} {action}");
    match text.strip_prefix("failed ") {
        Some(reason) => Err(reason.into()),
        None => Ok(text.into()),
    }
}

#[test]
fn checks_and_tests_stay_offline() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rest offline");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("cafe.blasto"),
        r#"import { getCustomer } from "blasto:stripe";

function menu(): string {
    return getCustomer("cus_tea") ?? "Tea";
}

test(menu() === "Tea");

function main(): void {
    console.log(menu());
}
"#,
    )
    .unwrap();
    let mut check = Command::new(env!("CARGO_BIN_EXE_blasto"));
    finish(
        check
            .current_dir(&dir)
            .args(["check", "cafe.blasto", "--json"]),
    );
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&dir)
        .args(["test", "cafe.blasto", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["tests"], 1);
}

#[test]
fn a_key_in_the_source_is_rejected_without_repeating_it() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rest secrets");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (module, name, call) in [
        (
            "stripe",
            "getCustomer",
            "getCustomer(\"cus_tea\", { tokenEnv: \"sample-pw\" })",
        ),
        (
            "stripe",
            "getCustomer",
            "getCustomer(\"cus_tea\", { token: \"sample-pw\" })",
        ),
        (
            "openai",
            "listModels",
            "listModels({ tokenEnv: \"sample-pw\" })",
        ),
        (
            "github",
            "getUser",
            "getUser(\"cafe\", { token: \"sample-pw\" })",
        ),
    ] {
        fs::write(
            dir.join("cafe.blasto"),
            format!(
                "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
            ),
        )
        .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&dir)
            .args(["check", "cafe.blasto", "--json"])
            .output()
            .unwrap();
        assert!(!output.status.success(), "{call}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = error.to_string();
        assert!(
            text.contains("environment variable") || text.contains("unknown option"),
            "{text}"
        );
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn generated_code_uses_the_shared_rest_transport() {
    let rust = fs::read_to_string(program().with_file_name("main.rs")).unwrap();
    assert_eq!(rust.matches("fn blasto_rest_transport(").count(), 1);
    for part in [
        "STRIPE_SECRET_KEY",
        "SLACK_BOT_TOKEN",
        "TWILIO_AUTH_TOKEN",
        "SENDGRID_API_KEY",
        "RESEND_API_KEY",
        "DISCORD_BOT_TOKEN",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "XAI_API_KEY",
        "GITHUB_TOKEN",
        "LINEAR_API_KEY",
        "NOTION_TOKEN",
        "HUBSPOT_ACCESS_TOKEN",
        "SALESFORCE_ACCESS_TOKEN",
        "reqwest::redirect::Policy::none()",
        "user_agent(\"blasto\")",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("the network is off in tests"));
}

#[test]
fn each_module_talks_to_a_local_mock_server() {
    let cases = [
        (
            "stripe",
            "createCustomer",
            "{\"name\":\"Tea\"}",
            "POST",
            "/v1/customers",
            "name=Tea",
            "Bearer sample-token",
        ),
        (
            "stripe",
            "getCustomer",
            "cus_tea",
            "GET",
            "/v1/customers/cus_tea",
            "",
            "Bearer sample-token",
        ),
        (
            "slack",
            "postMessage",
            "Tea is ready",
            "POST",
            "/chat.postMessage",
            "{\"channel\":\"cafe\",\"text\":\"Tea is ready\"}",
            "Bearer sample-token",
        ),
        (
            "twilio",
            "sendSms",
            "Tea is ready",
            "POST",
            "/2010-04-01/Accounts/ACcafe/Messages.json",
            "To=%2B15551212&From=%2B15550000&Body=Tea%20is%20ready",
            "",
        ),
        (
            "sendgrid",
            "sendEmail",
            "{\"from\":\"cafe@example.com\"}",
            "POST",
            "/v3/mail/send",
            "{\"from\":\"cafe@example.com\"}",
            "Bearer sample-token",
        ),
        (
            "resend",
            "sendEmail",
            "{\"from\":\"cafe@example.com\"}",
            "POST",
            "/emails",
            "{\"from\":\"cafe@example.com\"}",
            "Bearer sample-token",
        ),
        (
            "discord",
            "sendMessage",
            "Tea is ready",
            "POST",
            "/channels/123/messages",
            "{\"content\":\"Tea is ready\"}",
            "Bot sample-token",
        ),
        (
            "openai",
            "chat",
            "{\"model\":\"cafe\"}",
            "POST",
            "/v1/chat/completions",
            "{\"model\":\"cafe\"}",
            "Bearer sample-token",
        ),
        (
            "anthropic",
            "messages",
            "{\"model\":\"cafe\"}",
            "POST",
            "/v1/messages",
            "{\"model\":\"cafe\"}",
            "",
        ),
        (
            "xai",
            "chat",
            "{\"model\":\"cafe\"}",
            "POST",
            "/v1/chat/completions",
            "{\"model\":\"cafe\"}",
            "Bearer sample-token",
        ),
        (
            "github",
            "getRepo",
            "menu",
            "GET",
            "/repos/cafe/menu",
            "",
            "Bearer sample-token",
        ),
        (
            "linear",
            "query",
            "{\"query\":\"{ viewer { id } }\"}",
            "POST",
            "/graphql",
            "{\"query\":\"{ viewer { id } }\"}",
            "sample-token",
        ),
        (
            "notion",
            "getPage",
            "page1",
            "GET",
            "/v1/pages/page1",
            "",
            "Bearer sample-token",
        ),
        (
            "hubspot",
            "getContact",
            "42",
            "GET",
            "/crm/v3/objects/contacts/42",
            "",
            "Bearer sample-token",
        ),
        (
            "salesforce",
            "getRecord",
            "001",
            "GET",
            "/services/data/v59.0/sobjects/Account/001",
            "",
            "Bearer sample-token",
        ),
    ];
    for (module, action, text, method, path, body, auth) in cases {
        let mock = Mock::always("{\"ok\":true}");
        let reply = call(module, action, text, &mock).unwrap();
        assert_eq!(reply, "{\"ok\":true}", "{module} {action}");
        let seen = mock.only();
        assert_eq!(seen.method, method, "{module} {action}");
        assert_eq!(seen.path, path, "{module} {action}");
        assert_eq!(seen.text(), body, "{module} {action}");
        if module == "anthropic" {
            assert_eq!(seen.header("x-api-key"), "sample-token");
            assert_eq!(seen.header("anthropic-version"), "2023-06-01");
        } else if module == "twilio" {
            assert!(
                seen.header("authorization").starts_with("Basic "),
                "{}",
                seen.header("authorization")
            );
        } else if module == "notion" {
            assert_eq!(seen.header("authorization"), auth);
            assert_eq!(seen.header("notion-version"), "2022-06-28");
        } else if module == "github" {
            assert_eq!(seen.header("authorization"), auth);
            assert_eq!(seen.header("accept"), "application/vnd.github+json");
        } else {
            assert_eq!(seen.header("authorization"), auth, "{module} {action}");
        }
    }
}

#[test]
fn a_busy_service_is_tried_again_and_a_refusal_gives_a_reason() {
    let mock = Mock::new(|_, earlier| {
        if earlier == 0 {
            (503, "busy")
        } else {
            (200, "{\"id\":\"cus_tea\"}")
        }
    });
    let reply = call("stripe", "retry", "cus_tea", &mock).unwrap();
    assert_eq!(reply, "{\"id\":\"cus_tea\"}");
    assert_eq!(mock.seen().len(), 2);

    let mock = Mock::new(|_, _| (401, "no"));
    let reason = call("stripe", "getCustomer", "cus_tea", &mock).unwrap_err();
    assert_eq!(reason, "stripe refused the key");
}

#[test]
fn remaining_calls_reach_the_matching_paths() {
    let extras = [
        (
            "stripe",
            "createPaymentIntent",
            "{\"amount\":\"500\"}",
            "/v1/payment_intents",
        ),
        (
            "stripe",
            "getPaymentIntent",
            "pi_tea",
            "/v1/payment_intents/pi_tea",
        ),
        (
            "stripe",
            "createRefund",
            "{\"payment_intent\":\"pi_tea\"}",
            "/v1/refunds",
        ),
        ("slack", "updateMessage", "Tea is ready", "/chat.update"),
        ("slack", "listChannels", "", "/conversations.list"),
        ("slack", "getUser", "U123", "/users.info?user=U123"),
        (
            "twilio",
            "getMessage",
            "SM123",
            "/2010-04-01/Accounts/ACcafe/Messages/SM123.json",
        ),
        (
            "twilio",
            "listMessages",
            "",
            "/2010-04-01/Accounts/ACcafe/Messages.json",
        ),
        ("resend", "getEmail", "em_1", "/emails/em_1"),
        ("discord", "getChannel", "123", "/channels/123"),
        (
            "discord",
            "editMessage",
            "Tea is ready",
            "/channels/123/messages/456",
        ),
        (
            "discord",
            "deleteMessage",
            "456",
            "/channels/123/messages/456",
        ),
        ("discord", "getMe", "", "/users/@me"),
        (
            "openai",
            "embeddings",
            "{\"input\":\"Tea\"}",
            "/v1/embeddings",
        ),
        ("openai", "listModels", "", "/v1/models"),
        ("xai", "listModels", "", "/v1/models"),
        ("github", "listIssues", "menu", "/repos/cafe/menu/issues"),
        (
            "github",
            "createIssue",
            "{\"title\":\"Tea\"}",
            "/repos/cafe/menu/issues",
        ),
        ("github", "getUser", "cafe", "/users/cafe"),
        ("github", "listPulls", "menu", "/repos/cafe/menu/pulls"),
        ("linear", "createIssue", "{\"title\":\"Tea\"}", "/graphql"),
        ("linear", "getIssue", "ISSUE1", "/graphql"),
        ("notion", "queryDatabase", "{}", "/v1/databases/db1/query"),
        ("notion", "createPage", "{\"parent\":{}}", "/v1/pages"),
        ("notion", "search", "{\"query\":\"Tea\"}", "/v1/search"),
        (
            "hubspot",
            "createContact",
            "{\"properties\":{}}",
            "/crm/v3/objects/contacts",
        ),
        (
            "hubspot",
            "updateContact",
            "{\"properties\":{}}",
            "/crm/v3/objects/contacts/42",
        ),
        ("hubspot", "listContacts", "", "/crm/v3/objects/contacts"),
        (
            "salesforce",
            "query",
            "SELECT Id FROM Account",
            "/services/data/v59.0/query?q=SELECT%20Id%20FROM%20Account",
        ),
        (
            "salesforce",
            "createRecord",
            "{\"Name\":\"Tea\"}",
            "/services/data/v59.0/sobjects/Account",
        ),
        (
            "salesforce",
            "updateRecord",
            "{\"Name\":\"Tea\"}",
            "/services/data/v59.0/sobjects/Account/001",
        ),
    ];
    for (module, action, text, path) in extras {
        let mock = Mock::always("{\"ok\":true}");
        let reply = call(module, action, text, &mock).unwrap();
        assert_eq!(reply, "{\"ok\":true}", "{module} {action}");
        assert_eq!(mock.only().path, path, "{module} {action}");
    }
}
