//! Compile Phase 3 and 4A modules and run them against local mock servers.
//!
//! REST calls go through the same `reqwest` stand-in as the HTTP mock tests, so
//! `cargo test --offline` needs no packages. IMAP and SMTP use plain TCP.
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAIL: &str = r#"{"to":"sam@cafe.test","subject":"Hi","body":"Tea","inReplyTo":"<1>","attachments":[{"filename":"menu.txt","mimeType":"text/plain","contentBase64":"VGVh"}]}"#;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn email_calls() -> Vec<(&'static str, String)> {
    vec![
        ("listMessages", r#"listMessages("tea")"#.into()),
        ("listThreads", r#"listThreads("tea")"#.into()),
        ("getMessage", r#"getMessage("m1")"#.into()),
        ("getAttachment", r#"getAttachment("m1", "a1")"#.into()),
        ("listDrafts", "listDrafts()".into()),
        ("createDraft", format!("createDraft({MAIL:?})")),
        ("updateDraft", format!("updateDraft(\"d1\", {MAIL:?})")),
        ("deleteDraft", r#"deleteDraft("d1")"#.into()),
        ("send", format!("send({MAIL:?})")),
        ("sendDraft", r#"sendDraft("d1")"#.into()),
        ("listLabels", "listLabels()".into()),
        ("createLabel", r#"createLabel("Receipts")"#.into()),
        ("deleteLabel", r#"deleteLabel("Label_1")"#.into()),
        ("addLabel", r#"addLabel("m1", "Label_1")"#.into()),
        ("removeLabel", r#"removeLabel("m1", "Label_1")"#.into()),
        ("markRead", r#"markRead("m1")"#.into()),
        ("markUnread", r#"markUnread("m1")"#.into()),
        ("archive", r#"archive("m1")"#.into()),
        ("trash", r#"trash("m1")"#.into()),
        ("deleteMessage", r#"deleteMessage("m1")"#.into()),
    ]
}

fn work(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "saas-{}-{}-{}",
        name,
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn blasto(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn rust_program(dir: &Path, source: &str) -> PathBuf {
    fs::write(dir.join("main.blasto"), source).unwrap();
    let built = blasto(
        dir,
        &["build", "main.blasto", "--emit=rust", "-o", "main.rs"],
    );
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/reqwest.rs");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let lib = Command::new(&rustc)
        .current_dir(dir)
        .args([
            "--edition=2021",
            "--crate-type=rlib",
            "--crate-name=reqwest",
            "--cap-lints=allow",
        ])
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        lib.status.success(),
        "{}",
        String::from_utf8_lossy(&lib.stderr)
    );
    let program = format!("main{}", std::env::consts::EXE_SUFFIX);
    let bin = Command::new(&rustc)
        .current_dir(dir)
        .args(["--edition=2021", "main.rs", "-o", &program, "--extern"])
        .arg(format!("reqwest={}", dir.join("libreqwest.rlib").display()))
        .output()
        .unwrap();
    assert!(
        bin.status.success(),
        "{}",
        String::from_utf8_lossy(&bin.stderr)
    );
    dir.join(program)
}

fn native_program(dir: &Path, source: &str) -> PathBuf {
    fs::write(dir.join("main.blasto"), source).unwrap();
    let built = blasto(dir, &["build", "main.blasto", "-o", "main"]);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    dir.join("main")
}

struct HttpMock {
    url: String,
    seen: Arc<Mutex<Vec<(String, String, String)>>>,
}

impl HttpMock {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || serve_http(stream, &log));
            }
        });
        Self { url, seen }
    }
}

fn serve_http(stream: TcpStream, log: &Mutex<Vec<(String, String, String)>>) -> Option<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();
    let mut headers = HashMap::new();
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.trim_end().split_once(':') {
            headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    let size = headers
        .get("content-length")
        .and_then(|size| size.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0; size];
    reader.read_exact(&mut body).ok()?;
    log.lock().unwrap().push((
        method,
        path.clone(),
        String::from_utf8_lossy(&body).into_owned(),
    ));
    let reply: &[u8] = if path.contains("/jmap/session") {
        br#"{"ok":true,"apiUrl":"/jmap/","primaryAccounts":{"urn:ietf:params:jmap:mail":"u1"}}"#
    } else if body.windows(11).any(|part| part == b"Mailbox/get") {
        br#"{"ok":true,"methodResponses":[["Mailbox/get",{"list":[{"id":"inbox","role":"inbox"},{"id":"drafts","role":"drafts"},{"id":"archive","role":"archive"},{"id":"trash","role":"trash"}]},"m"]]}"#
    } else {
        br#"{"ok":true,"id":"m1"}"#
    };
    let stream = reader.get_mut();
    write!(
        stream,
        "HTTP/1.1 200 Mock\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.len()
    )
    .ok()?;
    stream.write_all(reply).ok()?;
    stream.flush().ok()
}

fn email_source(module: &str) -> String {
    let calls = email_calls();
    let names: Vec<_> = calls.iter().map(|(name, _)| *name).collect();
    let mut source = format!(
        "import {{ {} }} from \"blasto:{module}\";\n",
        names.join(", ")
    );
    source.push_str("function main(action: string): void {\n");
    for (name, call) in &calls {
        source.push_str(&format!(
            "if (action === \"{name}\") {{ console.log({call} ?? \"failed\"); return; }}\n"
        ));
    }
    source.push_str("console.log(\"unknown\");\n}\n");
    source
}

#[test]
fn every_new_module_checks_and_stays_offline_in_tests() {
    let dir = work("offline");
    let modules = [
        ("gmail", "listMessages", "\"tea\""),
        ("gdocs", "getDocument", "\"abc123\""),
        ("gsheets", "getSpreadsheet", "\"abc123\""),
        ("gslides", "getPresentation", "\"abc123\""),
        ("gcalendar", "listEvents", "\"tea\""),
        ("gcontacts", "listContacts", "\"tea\""),
        ("outlook", "listMessages", "\"tea\""),
        ("onedrive", "listFiles", "\"tea\""),
        ("teams", "listTeams", ""),
        ("mscalendar", "listEvents", "\"tea\""),
        ("imap", "listMessages", "\"tea\""),
        ("smtp", "send", ""),
        ("fastmail", "listMessages", "\"tea\""),
        ("shopify", "listProducts", "\"tea\""),
        ("woocommerce", "listProducts", "\"tea\""),
        ("square", "listPayments", "\"tea\""),
        ("paypal", "getOrder", "\"abc123\""),
        ("amazon", "listOrders", "\"tea\""),
        ("x", "searchPosts", "\"tea\""),
        ("meta", "listPosts", "\"abc123\""),
        ("linkedin", "getProfile", ""),
        ("youtube", "search", "\"tea\""),
        ("tiktok", "listVideos", "\"tea\""),
        ("reddit", "listPosts", "\"tea\""),
        ("airtable", "listRecords", "\"base1\", \"Menu\""),
        ("asana", "listTasks", "\"tea\""),
        ("jira", "searchIssues", "\"tea\""),
        ("clickup", "listTasks", "\"abc123\""),
        ("trello", "listBoards", ""),
        ("calendly", "getUser", ""),
        ("docusign", "listEnvelopes", "\"tea\""),
    ];
    for (module, function, args) in modules {
        let args = if module == "smtp" {
            format!("{MAIL:?}")
        } else {
            args.to_owned()
        };
        let source = format!(
            "import {{ {function} }} from \"blasto:{module}\";\n\
             function main(): void {{\n\
             console.log({function}({args}) ?? \"offline\");\n\
             }}\n\
             test(({function}({args}) ?? \"offline\") === \"offline\");\n"
        );
        fs::write(dir.join("main.blasto"), &source).unwrap();
        let checked = blasto(&dir, &["check", "main.blasto", "--json"]);
        assert!(
            checked.status.success(),
            "{module}: {}",
            String::from_utf8_lossy(&checked.stderr)
        );
        let tested = blasto(&dir, &["test", "main.blasto", "--json"]);
        assert!(
            tested.status.success(),
            "{module}: {}",
            String::from_utf8_lossy(&tested.stderr)
        );
        let report: Value = serde_json::from_slice(&tested.stdout).unwrap();
        assert_eq!(report["ok"], true, "{module}: {report}");
        assert_eq!(report["tests"], 1, "{module}: {report}");
    }
}

#[test]
fn email_rest_modules_cover_inbox_drafts_and_send() {
    for module in ["gmail", "outlook", "fastmail"] {
        let dir = work(module);
        let mock = HttpMock::new();
        let program = rust_program(&dir, &email_source(module));
        let (token, url_env) = match module {
            "gmail" => ("GMAIL_ACCESS_TOKEN", "GMAIL_API_URL"),
            "outlook" => ("OUTLOOK_ACCESS_TOKEN", "OUTLOOK_API_URL"),
            _ => ("FASTMAIL_ACCESS_TOKEN", "FASTMAIL_API_URL"),
        };
        for (action, _) in email_calls() {
            let output = Command::new(&program)
                .args([&action])
                .env(token, "sample-token")
                .env(url_env, &mock.url)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("ok"),
                "{module} {action}: {stdout} {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        let seen = mock.seen.lock().unwrap().clone();
        assert!(
            seen.iter().any(|(_, _, body)| {
                body.contains("sam@cafe.test")
                    || body.contains("raw")
                    || body.contains("draft")
                    || body.contains("Email/set")
                    || body.contains("sendMail")
            }),
            "{module} {seen:?}"
        );
        assert!(seen.iter().any(|(method, path, _)| {
            method == "POST" || method == "PUT" || method == "PATCH" || path.contains("draft")
        }));
    }
}

#[test]
fn rest_modules_accept_a_mock_base_url() {
    let cases = [
        (
            "gdocs",
            "getDocument",
            "GOOGLE_DOCS_ACCESS_TOKEN",
            "GOOGLE_DOCS_API_URL",
            "\"doc1\"",
        ),
        (
            "shopify",
            "listProducts",
            "SHOPIFY_ACCESS_TOKEN",
            "SHOPIFY_STORE_URL",
            "\"tea\"",
        ),
        (
            "square",
            "listPayments",
            "SQUARE_ACCESS_TOKEN",
            "SQUARE_API_URL",
            "\"tea\"",
        ),
        ("x", "searchPosts", "X_ACCESS_TOKEN", "X_API_URL", "\"tea\""),
        (
            "airtable",
            "listRecords",
            "AIRTABLE_ACCESS_TOKEN",
            "AIRTABLE_API_URL",
            "\"base1\", \"Menu\"",
        ),
        (
            "calendly",
            "getUser",
            "CALENDLY_ACCESS_TOKEN",
            "CALENDLY_API_URL",
            "",
        ),
        (
            "docusign",
            "listEnvelopes",
            "DOCUSIGN_ACCESS_TOKEN",
            "DOCUSIGN_API_URL",
            "\"tea\"",
        ),
        (
            "onedrive",
            "listFiles",
            "ONEDRIVE_ACCESS_TOKEN",
            "ONEDRIVE_API_URL",
            "\"tea\"",
        ),
        (
            "woocommerce",
            "listProducts",
            "WOOCOMMERCE_KEY",
            "WOOCOMMERCE_URL",
            "\"tea\"",
        ),
        (
            "jira",
            "searchIssues",
            "JIRA_ACCESS_TOKEN",
            "JIRA_URL",
            "\"tea\"",
        ),
    ];
    for (module, function, token, url_env, args) in cases {
        let dir = work(module);
        let mock = HttpMock::new();
        let source = format!(
            "import {{ {function} }} from \"blasto:{module}\";\n\
             function main(): void {{ console.log({function}({args})); }}\n"
        );
        let program = rust_program(&dir, &source);
        let output = Command::new(&program)
            .env(token, "user:sample-token")
            .env(url_env, &mock.url)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("ok"),
            "{module}: {stdout} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(mock.seen.lock().unwrap().len(), 1, "{module}");
    }
}

fn serve_imap(listener: TcpListener) {
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut stream = stream;
            let _ = stream.write_all(b"* OK ready\r\n");
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let tag = line.split_whitespace().next().unwrap_or("a1").to_owned();
                if line.contains("APPEND") {
                    let size = line
                        .rsplit_once('{')
                        .and_then(|(_, rest)| rest.trim_end_matches(['}', '\r', '\n']).parse().ok())
                        .unwrap_or(0);
                    let _ = stream.write_all(b"+ ready\r\n");
                    let mut literal = vec![0; size];
                    if size > 0 {
                        let _ = reader.read_exact(&mut literal);
                    }
                    let mut crlf = [0; 2];
                    let _ = reader.read_exact(&mut crlf);
                    let _ = write!(stream, "{tag} OK appended\r\n");
                } else if line.contains("FETCH") {
                    let _ = write!(
                        stream,
                        "* 1 FETCH (RFC822 {{4}}\r\nTea!)\r\n{tag} OK fetched\r\n"
                    );
                } else if line.contains("SEARCH") {
                    let _ = write!(stream, "* SEARCH 1\r\n{tag} OK search\r\n");
                } else if line.contains("LIST") {
                    let _ = write!(stream, "* LIST () \"/\" INBOX\r\n{tag} OK list\r\n");
                } else {
                    let _ = write!(stream, "{tag} OK done\r\n");
                }
            }
        });
    }
}

#[test]
fn imap_covers_inbox_drafts_and_send() {
    let dir = work("imap");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || serve_imap(listener));
    let program = native_program(&dir, &email_source("imap"));
    for (action, _) in email_calls() {
        let output = Command::new(&program)
            .args([&action])
            .env("IMAP_URL", format!("127.0.0.1:{}", addr.port()))
            .env("IMAP_USER", "cafe")
            .env("IMAP_PASSWORD", "sample-token")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && !stdout.contains("failed") && !stdout.trim().is_empty(),
            "imap {action}: {stdout} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn serve_smtp(listener: TcpListener) {
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut stream = stream;
            let _ = stream.write_all(b"220 mock\r\n");
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let upper = line.to_ascii_uppercase();
                if upper.starts_with("EHLO") {
                    let _ = stream.write_all(b"250-mock\r\n250 AUTH PLAIN\r\n");
                } else if upper.starts_with("AUTH") {
                    let _ = stream.write_all(b"235 ok\r\n");
                } else if upper.starts_with("MAIL") || upper.starts_with("RCPT") {
                    let _ = stream.write_all(b"250 ok\r\n");
                } else if upper.starts_with("DATA") {
                    let _ = stream.write_all(b"354 go\r\n");
                    loop {
                        line.clear();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 {
                            break;
                        }
                        if line == ".\r\n" {
                            break;
                        }
                    }
                    let _ = stream.write_all(b"250 queued\r\n");
                } else if upper.starts_with("QUIT") {
                    let _ = stream.write_all(b"221 bye\r\n");
                    break;
                } else {
                    let _ = stream.write_all(b"250 ok\r\n");
                }
            }
        });
    }
}

#[test]
fn smtp_sends_replies_forwards_and_attachments() {
    let dir = work("smtp");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || serve_smtp(listener));
    let source = format!(
        "import {{ send, reply, forward }} from \"blasto:smtp\";\n\
         function main(action: string): void {{\n\
         if (action === \"send\") {{ console.log(send({MAIL:?}) ?? \"failed\"); return; }}\n\
         if (action === \"reply\") {{ console.log(reply({MAIL:?}) ?? \"failed\"); return; }}\n\
         console.log(forward({MAIL:?}) ?? \"failed\");\n\
         }}\n"
    );
    let program = native_program(&dir, &source);
    for action in ["send", "reply", "forward"] {
        let output = Command::new(&program)
            .args([action])
            .env("SMTP_URL", format!("127.0.0.1:{}", addr.port()))
            .env("SMTP_USER", "cafe")
            .env("SMTP_PASSWORD", "sample-token")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("OK"),
            "smtp {action}: {stdout} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn workers_reject_imap_and_accept_gmail() {
    let dir = work("worker");
    fs::write(
        dir.join("main.blasto"),
        "import { listMessages } from \"blasto:imap\";\n@GET(\"/inbox\") function inbox(): string { return listMessages(\"\") ?? \"[]\"; }\nfunction main(): void {}\n",
    )
    .unwrap();
    let built = blasto(
        &dir,
        &["build", "main.blasto", "--emit=worker", "-o", "imap-worker"],
    );
    let imap_error = String::from_utf8_lossy(&built.stderr);
    assert!(!built.status.success(), "{imap_error}");
    assert!(
        imap_error.contains("`blasto:imap` does not support Cloudflare Workers"),
        "{imap_error}"
    );

    fs::write(
        dir.join("gmail.blasto"),
        "import { listMessages } from \"blasto:gmail\";\n@GET(\"/inbox\") function inbox(): string { return listMessages(\"\") ?? \"[]\"; }\nfunction main(): void {}\n",
    )
    .unwrap();
    let checked = blasto(&dir, &["check", "gmail.blasto"]);
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let gmail = blasto(
        &dir,
        &[
            "build",
            "gmail.blasto",
            "--emit=worker",
            "-o",
            "gmail-worker",
        ],
    );
    let gmail_error = String::from_utf8_lossy(&gmail.stderr);
    assert!(
        !gmail_error.contains("does not support Cloudflare Workers"),
        "{gmail_error}"
    );
    let wasi = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .ok()
        .is_some_and(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.trim() == "wasm32-wasip1")
        });
    if wasi {
        assert!(gmail.status.success(), "{gmail_error}");
    }
}
