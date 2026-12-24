//! Compile the SDK modules and run native programs against a mock on 127.0.0.1.
//!
//! `cargo test --offline` can check the programs. The ignored tests build with
//! the real packages, so the first build needs a network connection. No test
//! calls an outside service.
//!
//! cargo test --locked --offline --test stdlib_sdk_mock -- --ignored
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
        std::str::from_utf8(&self.body).unwrap_or("")
    }
}

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

fn reply(status: u16, body: impl Into<Vec<u8>>) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

impl Reply {
    fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

type Answer = dyn Fn(&Request) -> Reply + Send + Sync;

struct Mock {
    url: String,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Mock {
    fn new(answer: impl Fn(&Request) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (log, answer): (_, Arc<Answer>) = (seen.clone(), Arc::new(answer));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (log, answer) = (log.clone(), answer.clone());
                std::thread::spawn(move || serve(stream, &log, &*answer));
            }
        });
        Self { url, seen }
    }

    fn seen(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}

fn serve(stream: TcpStream, log: &Mutex<Vec<Request>>, answer: &Answer) -> Option<()> {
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
    if headers.contains_key("expect") {
        reader
            .get_mut()
            .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")
            .ok()?;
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
    log.lock().unwrap().push(request.clone());
    let reply = answer(&request);
    let mut head = format!(
        "HTTP/1.1 {} Mock\r\nContent-Length: {}\r\nConnection: close\r\n",
        reply.status,
        reply.body.len()
    );
    for (name, value) in &reply.headers {
        head += &format!("{name}: {value}\r\n");
    }
    let stream = reader.get_mut();
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(b"\r\n").ok()?;
    if request.method != "HEAD" {
        stream.write_all(&reply.body).ok()?;
    }
    stream.flush().ok()
}

fn finish(command: &mut Command) {
    let output = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}\n{stderr}");
}

fn check(name: &str, source: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sdk check {name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.blasto"), source).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
    finish(command.current_dir(&dir).args(["check", "main.blasto"]));
}

fn build(name: &str, source: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sdk mock {name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.blasto"), source).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
    finish(
        command
            .current_dir(&dir)
            .args(["build", "main.blasto", "-o", "main"]),
    );
    dir.join(format!("main{}", std::env::consts::EXE_SUFFIX))
}

fn run(program: &Path, action: &str, url: &str, text: &str, env: &[(&str, String)]) -> String {
    let mut command = Command::new(program);
    for name in ["http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
        command.env_remove(name);
    }
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command.args([action, url, text]).output().unwrap();
    assert!(output.status.success(), "{action} {output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn path_has(seen: &str, part: &str) -> bool {
    seen == part || seen.starts_with(&format!("{part}?")) || seen.contains(part)
}

const GCP: &str = r#"import { storageGet, storagePut, storageDelete, pubsubPublish, getSecret } from "blasto:gcp";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = storageGet("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = storagePut("cafe-menu", "today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = storageDelete("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "publish") { if (const reply = pubsubPublish("orders", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "secret") { if (const reply = getSecret("menu-key")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const AZURE: &str = r#"import { blobGet, blobPut, blobDelete, queueSend, getSecret } from "blasto:azure";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = blobGet("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = blobPut("cafe-menu", "today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = blobDelete("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "queue") { if (const reply = queueSend("orders", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "secret") { if (const reply = getSecret("menu-key")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const DIGITALOCEAN: &str = r#"import { spacesGet, spacesPut, spacesDelete, apiGet } from "blasto:digitalocean";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = spacesGet("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = spacesPut("cafe-menu", "today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = spacesDelete("cafe-menu", "today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "api") { if (const reply = apiGet("/v2/account")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const BUNNY: &str = r#"import { getFile, putFile, listFiles, purgeCache } from "blasto:bunny";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = getFile("menus/today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = putFile("menus/today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "list") { if (const reply = listFiles("menus")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "purge") { if (const reply = purgeCache("https://example.com/menu")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const DROPBOX: &str = r#"import { download, upload, listFolder, deleteFile } from "blasto:dropbox";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = download("/menus/today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = upload("/menus/today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "list") { if (const reply = listFolder("/menus")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = deleteFile("/menus/today.txt")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const GDRIVE: &str = r#"import { download, upload, listFiles, deleteFile } from "blasto:gdrive";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = download("abc123")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = upload("today.txt", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "list") { if (const reply = listFiles("name = 'today.txt'")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = deleteFile("abc123")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

const MEMCACHED: &str = r#"import { get, set, del, incr } from "blasto:memcached";
function main(action: string, url: string, text: string): void {
    if (action === "get") { if (const reply = get("prices")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "put") { if (const reply = set("prices", text)) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "delete") { if (const reply = del("prices")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
    if (action === "incr") { if (const reply = incr("cups")) { console.log(reply); } else (const reason) { console.log("failed " + reason); } }
}
"#;

#[test]
fn every_sdk_module_checks() {
    check("gcp", GCP);
    check("azure", AZURE);
    check("digitalocean", DIGITALOCEAN);
    check("bunny", BUNNY);
    check("dropbox", DROPBOX);
    check("gdrive", GDRIVE);
    check("memcached", MEMCACHED);
}

fn gcp_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        return reply(status, r#"{"error":"no"}"#);
    }
    if request.method == "GET" && request.path.contains("alt=media") {
        return reply(200, "Tea");
    }
    if request.method == "POST" && request.path.contains(":publish") {
        return reply(200, r#"{"messageIds":["msg-1"]}"#);
    }
    if request.method == "GET" && request.path.contains(":access") {
        return reply(200, r#"{"payload":{"data":"VGVh"}}"#);
    }
    reply(200, "{}")
}

#[test]
#[ignore = "downloads packages for the first build"]
fn gcp_reaches_the_mock_server() {
    let program = build("gcp", GCP);
    let mock = Mock::new(|request| gcp_reply(request, 200));
    let env = [
        ("GOOGLE_CLOUD_API_URL", mock.url.clone()),
        ("GOOGLE_CLOUD_PROJECT", "cafe".into()),
    ];
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "OK");
    assert_eq!(run(&program, "delete", "", "", &env), "OK");
    assert_eq!(run(&program, "publish", "", "Tea", &env), "msg-1");
    assert_eq!(run(&program, "secret", "", "", &env), "Tea");
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && path_has(&request.path, "/storage/v1/b/cafe-menu/o/today.txt")
            && request.path.contains("alt=media")
            && request.header("authorization") == "Bearer local-token"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "POST"
            && request.path.contains("/upload/storage/v1/b/cafe-menu/o")
            && request.path.contains("name=today.txt")
            && request.header("authorization") == "Bearer local-token"
            && request.text() == "Tea"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "DELETE"
            && path_has(&request.path, "/storage/v1/b/cafe-menu/o/today.txt")
            && request.header("authorization") == "Bearer local-token"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "POST"
            && request
                .path
                .contains("/v1/projects/cafe/topics/orders:publish")
            && request.header("authorization") == "Bearer local-token"
            && request.text().contains("VGVh")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request
                .path
                .contains("/v1/projects/cafe/secrets/menu-key/versions/latest:access")
            && request.header("authorization") == "Bearer local-token"
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn gcp_rejected_credentials_return_a_reason() {
    let program = build("gcp-401", GCP);
    let mock = Mock::new(|request| gcp_reply(request, 401));
    let env = [
        ("GOOGLE_CLOUD_API_URL", mock.url.clone()),
        ("GOOGLE_CLOUD_PROJECT", "cafe".into()),
    ];
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed Google refused the credentials"
    );
}

fn azure_blob_headers(reply: Reply, size: usize) -> Reply {
    reply
        .with("x-ms-blob-type", "BlockBlob")
        .with("etag", "\"0x1\"")
        .with("last-modified", "Wed, 01 Jan 2020 00:00:00 GMT")
        .with("content-type", "text/plain")
        .with(
            "content-range",
            format!("bytes 0-{}/{}", size.saturating_sub(1), size),
        )
        .with("x-ms-request-id", "req-1")
        .with("x-ms-version", "2020-10-02")
}

fn azure_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        return reply(
            status,
            r#"<?xml version="1.0"?><Error><Code>AuthenticationFailed</Code></Error>"#,
        )
        .with("x-ms-error-code", "AuthenticationFailed");
    }
    if request.path.contains("/secrets/menu-key") {
        return reply(
            200,
            r#"{"value":"Tea","id":"https://cafe.vault.azure.net/secrets/menu-key"}"#,
        )
        .with("content-type", "application/json");
    }
    if request.path.contains("/orders/messages") {
        return reply(
            201,
            r#"<?xml version="1.0" encoding="utf-8"?><QueueMessagesList><QueueMessage><MessageId>msg-1</MessageId><InsertionTime>Wed, 01 Jan 2020 00:00:00 GMT</InsertionTime><ExpirationTime>Wed, 08 Jan 2020 00:00:00 GMT</ExpirationTime><PopReceipt>pop</PopReceipt><TimeNextVisible>Wed, 01 Jan 2020 00:00:00 GMT</TimeNextVisible></QueueMessage></QueueMessagesList>"#,
        )
        .with("content-type", "application/xml");
    }
    if request.method == "GET" && request.path.contains("/cafe-menu/today.txt") {
        return azure_blob_headers(reply(206, "Tea"), 3);
    }
    if request.method == "PUT" {
        return reply(201, "")
            .with("etag", "\"0x1\"")
            .with("last-modified", "Wed, 01 Jan 2020 00:00:00 GMT")
            .with("x-ms-request-id", "req-1")
            .with("x-ms-version", "2020-10-02");
    }
    reply(202, "")
        .with("x-ms-request-id", "req-1")
        .with("x-ms-version", "2020-10-02")
}

fn azure_env(url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("AZURE_STORAGE_BLOB_URL", url.to_owned()),
        ("AZURE_STORAGE_QUEUE_URL", url.to_owned()),
        ("AZURE_KEYVAULT_URL", url.to_owned()),
    ]
}

#[test]
#[ignore = "downloads packages for the first build"]
fn azure_reaches_the_mock_server() {
    let program = build("azure", AZURE);
    let mock = Mock::new(|request| azure_reply(request, 200));
    let env = azure_env(&mock.url);
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "OK");
    assert_eq!(run(&program, "delete", "", "", &env), "OK");
    assert_eq!(run(&program, "queue", "", "One tea", &env), "msg-1");
    assert_eq!(run(&program, "secret", "", "", &env), "Tea");
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.method == "GET" && request.path.contains("/cafe-menu/today.txt")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "PUT"
            && request.path.contains("/cafe-menu/today.txt")
            && request.text() == "Tea"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "DELETE" && request.path.contains("/cafe-menu/today.txt")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "POST"
            && request.path.contains("/orders/messages")
            && request.text().contains("One tea")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path.contains("/secrets/menu-key")
            && request
                .header("authorization")
                .starts_with("Bearer local-token")
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn azure_rejected_credentials_return_a_reason() {
    let program = build("azure-401", AZURE);
    let mock = Mock::new(|request| azure_reply(request, 401));
    let env = azure_env(&mock.url);
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed Azure refused the credentials"
    );
}

fn digitalocean_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        if request.path.starts_with("/v2/") {
            return reply(status, r#"{"id":"unauthorized"}"#);
        }
        return reply(
            status,
            "<?xml version=\"1.0\"?><Error><Code>InvalidAccessKeyId</Code></Error>",
        );
    }
    if request.path.starts_with("/v2/") {
        return reply(200, r#"{"account":{"status":"active"}}"#);
    }
    if request.method == "GET" {
        return reply(200, "Tea");
    }
    reply(200, "")
}

fn digitalocean_env(url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("DO_SPACES_ENDPOINT", url.to_owned()),
        ("DO_API_URL", url.to_owned()),
        ("DO_SPACES_REGION", "nyc3".into()),
        ("DO_SPACES_KEY", "sample".into()),
        ("DO_SPACES_SECRET", "sample-secret".into()),
        ("DIGITALOCEAN_TOKEN", "sample-token".into()),
    ]
}

#[test]
#[ignore = "downloads packages for the first build"]
fn digitalocean_reaches_the_mock_server() {
    let program = build("digitalocean", DIGITALOCEAN);
    let mock = Mock::new(|request| digitalocean_reply(request, 200));
    let env = digitalocean_env(&mock.url);
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "OK");
    assert_eq!(run(&program, "delete", "", "", &env), "OK");
    assert_eq!(
        run(&program, "api", "", "", &env),
        r#"{"account":{"status":"active"}}"#
    );
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path.contains("/cafe-menu/today.txt")
            && request
                .header("authorization")
                .starts_with("AWS4-HMAC-SHA256")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "PUT"
            && request.path.contains("/cafe-menu/today.txt")
            && request
                .header("authorization")
                .starts_with("AWS4-HMAC-SHA256")
            && request.text() == "Tea"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "DELETE"
            && request.path.contains("/cafe-menu/today.txt")
            && request
                .header("authorization")
                .starts_with("AWS4-HMAC-SHA256")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path.starts_with("/v2/account")
            && request.header("authorization") == "Bearer sample-token"
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn digitalocean_rejected_token_returns_a_reason() {
    let program = build("digitalocean-401", DIGITALOCEAN);
    let mock = Mock::new(|request| digitalocean_reply(request, 401));
    let env = digitalocean_env(&mock.url);
    assert_eq!(
        run(&program, "api", "", "", &env),
        "failed DigitalOcean refused the token"
    );
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed DigitalOcean refused the Spaces key"
    );
}

fn bunny_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        return reply(status, "no");
    }
    if request.path.contains("/purge") {
        return reply(200, "");
    }
    if request.method == "GET" && request.path.ends_with('/') {
        return reply(200, r#"[{"ObjectName":"today.txt","IsDirectory":false}]"#);
    }
    if request.method == "GET" {
        return reply(200, "Tea");
    }
    reply(201, "")
}

fn bunny_env(url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("BUNNY_STORAGE_URL", url.to_owned()),
        ("BUNNY_API_URL", url.to_owned()),
        ("BUNNY_STORAGE_ZONE", "cafe".into()),
        ("BUNNY_STORAGE_KEY", "sample-key".into()),
        ("BUNNY_API_KEY", "sample-api".into()),
    ]
}

#[test]
#[ignore = "downloads packages for the first build"]
fn bunny_reaches_the_mock_server() {
    let program = build("bunny", BUNNY);
    let mock = Mock::new(|request| bunny_reply(request, 200));
    let env = bunny_env(&mock.url);
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "OK");
    assert_eq!(
        run(&program, "list", "", "", &env),
        r#"[{"name":"today.txt","type":"file"}]"#
    );
    assert_eq!(run(&program, "purge", "", "", &env), "OK");
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path == "/cafe/menus/today.txt"
            && request.header("accesskey") == "sample-key"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "PUT"
            && request.path == "/cafe/menus/today.txt"
            && request.header("accesskey") == "sample-key"
            && request.text() == "Tea"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path == "/cafe/menus/"
            && request.header("accesskey") == "sample-key"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "POST"
            && request.path.starts_with("/purge?url=")
            && request.header("accesskey") == "sample-api"
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn bunny_rejected_key_returns_a_reason() {
    let program = build("bunny-401", BUNNY);
    let mock = Mock::new(|request| bunny_reply(request, 401));
    let env = bunny_env(&mock.url);
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed bunny.net refused the key. Check the key, the zone and the region"
    );
    assert_eq!(
        run(&program, "purge", "", "", &env),
        "failed bunny.net refused the API key"
    );
}

const DROPBOX_FILE: &str = r#"{".tag":"file","name":"today.txt","id":"id:abc","client_modified":"2020-01-01T00:00:00Z","server_modified":"2020-01-01T00:00:00Z","rev":"rev1","size":3,"path_display":"/menus/today.txt","is_downloadable":true}"#;

fn dropbox_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        return reply(
            status,
            r#"{"error":{".tag":"invalid_access_token"},"error_summary":"invalid_access_token/"}"#,
        );
    }
    if request.path.contains("/files/download") {
        return reply(200, "Tea").with("Dropbox-API-Result", DROPBOX_FILE);
    }
    if request.path.contains("/files/upload") {
        return reply(200, DROPBOX_FILE);
    }
    if request.path.contains("/files/list_folder") {
        return reply(
            200,
            format!(r#"{{"entries":[{DROPBOX_FILE}],"cursor":"cur","has_more":false}}"#),
        );
    }
    if request.path.contains("/files/delete") {
        return reply(200, format!(r#"{{"metadata":{DROPBOX_FILE}}}"#));
    }
    reply(200, "{}")
}

#[test]
#[ignore = "downloads packages for the first build"]
fn dropbox_reaches_the_mock_server() {
    let program = build("dropbox", DROPBOX);
    let mock = Mock::new(|request| dropbox_reply(request, 200));
    let env = [
        ("DROPBOX_API_URL", mock.url.clone()),
        ("DROPBOX_ACCESS_TOKEN", "sample-token".into()),
    ];
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "OK");
    let listed = run(&program, "list", "", "", &env);
    assert!(listed.contains("today.txt"), "{listed}");
    assert_eq!(run(&program, "delete", "", "", &env), "OK");
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.path.contains("/2/files/download")
            && request.header("authorization") == "Bearer sample-token"
    }));
    assert!(seen.iter().any(|request| {
        request.path.contains("/2/files/upload")
            && request.header("authorization") == "Bearer sample-token"
            && request.text() == "Tea"
    }));
    assert!(seen.iter().any(|request| {
        request.path.contains("/2/files/list_folder")
            && request.header("authorization") == "Bearer sample-token"
    }));
    assert!(seen.iter().any(|request| {
        request.path.contains("/2/files/delete")
            && request.header("authorization") == "Bearer sample-token"
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn dropbox_rejected_token_returns_a_reason() {
    let program = build("dropbox-401", DROPBOX);
    let mock = Mock::new(|request| dropbox_reply(request, 401));
    let env = [
        ("DROPBOX_API_URL", mock.url.clone()),
        ("DROPBOX_ACCESS_TOKEN", "sample-token".into()),
    ];
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed Dropbox refused the token. It may have expired or lack a permission"
    );
}

fn gdrive_reply(request: &Request, status: u16) -> Reply {
    if status != 200 {
        return reply(status, r#"{"error":{"code":401}}"#);
    }
    if request.method == "GET" && request.path.contains("alt=media") {
        return reply(200, "Tea");
    }
    if request.method == "POST" && request.path.contains("/upload/drive/v3/files") {
        return reply(200, r#"{"id":"abc123"}"#);
    }
    if request.method == "GET" && request.path.contains("/drive/v3/files") {
        return reply(
            200,
            r#"{"files":[{"id":"abc123","name":"today.txt","mimeType":"text/plain"}]}"#,
        );
    }
    reply(204, "")
}

#[test]
#[ignore = "downloads packages for the first build"]
fn gdrive_reaches_the_mock_server() {
    let program = build("gdrive", GDRIVE);
    let mock = Mock::new(|request| gdrive_reply(request, 200));
    let env = [
        ("GOOGLE_DRIVE_API_URL", mock.url.clone()),
        ("GOOGLE_DRIVE_ACCESS_TOKEN", "sample-token".into()),
    ];
    assert_eq!(run(&program, "get", "", "", &env), "Tea");
    assert_eq!(run(&program, "put", "", "Tea", &env), "abc123");
    let listed = run(&program, "list", "", "", &env);
    assert!(listed.contains("today.txt"), "{listed}");
    assert_eq!(run(&program, "delete", "", "", &env), "OK");
    let seen = mock.seen();
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path.contains("/drive/v3/files/abc123")
            && request.path.contains("alt=media")
            && request.header("authorization") == "Bearer sample-token"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "POST"
            && request.path.contains("/upload/drive/v3/files")
            && request.header("authorization") == "Bearer sample-token"
            && request.text().contains("today.txt")
            && request.text().contains("Tea")
    }));
    assert!(seen.iter().any(|request| {
        request.method == "GET"
            && request.path.contains("/drive/v3/files?")
            && request.header("authorization") == "Bearer sample-token"
    }));
    assert!(seen.iter().any(|request| {
        request.method == "DELETE"
            && request.path.contains("/drive/v3/files/abc123")
            && request.header("authorization") == "Bearer sample-token"
    }));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn gdrive_rejected_token_returns_a_reason() {
    let program = build("gdrive-401", GDRIVE);
    let mock = Mock::new(|request| gdrive_reply(request, 401));
    let env = [
        ("GOOGLE_DRIVE_API_URL", mock.url.clone()),
        ("GOOGLE_DRIVE_ACCESS_TOKEN", "sample-token".into()),
    ];
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed Google refused the token. It may have expired"
    );
}

struct Cache {
    url: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Cache {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("memcache://127.0.0.1:{port}?protocol=ascii");
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            let store = Arc::new(Mutex::new(HashMap::<String, String>::new()));
            for stream in listener.incoming().flatten() {
                let (log, store) = (log.clone(), store.clone());
                std::thread::spawn(move || cache_serve(stream, &log, &store));
            }
        });
        Self { url, seen }
    }
}

fn cache_serve(
    stream: TcpStream,
    log: &Mutex<Vec<String>>,
    store: &Mutex<HashMap<String, String>>,
) -> Option<()> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .ok()?;
    let mut reader = BufReader::new(stream);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return Some(());
        }
        let line = line.trim_end_matches(['\r', '\n']).to_owned();
        if line.is_empty() {
            continue;
        }
        log.lock().unwrap().push(line.clone());
        let mut parts = line.split_whitespace();
        let command = parts.next().unwrap_or("");
        let reply = match command {
            "version" => "VERSION 1.6.0\r\n".to_owned(),
            "get" | "gets" => {
                let key = parts.next().unwrap_or("");
                match store.lock().unwrap().get(key) {
                    Some(value) => format!("VALUE {key} 0 {}\r\n{value}\r\nEND\r\n", value.len()),
                    None => "END\r\n".to_owned(),
                }
            }
            "set" | "add" => {
                let key = parts.next().unwrap_or("").to_owned();
                let _flags = parts.next();
                let _exptime = parts.next();
                let bytes: usize = parts.next().unwrap_or("0").parse().unwrap_or(0);
                let mut value = vec![0; bytes];
                reader.read_exact(&mut value).ok()?;
                let mut end = [0; 2];
                reader.read_exact(&mut end).ok()?;
                let value = String::from_utf8(value).unwrap_or_default();
                let mut store = store.lock().unwrap();
                if command == "add" && store.contains_key(&key) {
                    "NOT_STORED\r\n".to_owned()
                } else {
                    store.insert(key, value);
                    "STORED\r\n".to_owned()
                }
            }
            "delete" => {
                let key = parts.next().unwrap_or("");
                if store.lock().unwrap().remove(key).is_some() {
                    "DELETED\r\n".to_owned()
                } else {
                    "NOT_FOUND\r\n".to_owned()
                }
            }
            "incr" => {
                let key = parts.next().unwrap_or("").to_owned();
                let by: u64 = parts.next().unwrap_or("1").parse().unwrap_or(1);
                let mut store = store.lock().unwrap();
                match store.get(&key) {
                    Some(value) => {
                        let next = value.parse::<u64>().unwrap_or(0) + by;
                        store.insert(key, next.to_string());
                        format!("{next}\r\n")
                    }
                    None => "NOT_FOUND\r\n".to_owned(),
                }
            }
            _ => "ERROR\r\n".to_owned(),
        };
        reader.get_mut().write_all(reply.as_bytes()).ok()?;
        reader.get_mut().flush().ok()?;
    }
}

#[test]
#[ignore = "downloads packages for the first build"]
fn memcached_reaches_the_mock_server() {
    let program = build("memcached", MEMCACHED);
    let cache = Cache::new();
    let env = [("MEMCACHED_URL", cache.url.clone())];
    assert_eq!(run(&program, "put", "", "Tea 3", &env), "OK");
    assert_eq!(run(&program, "get", "", "", &env), "Tea 3");
    assert_eq!(run(&program, "incr", "", "", &env), "1");
    assert_eq!(run(&program, "delete", "", "", &env), "1");
    let seen = cache.seen.lock().unwrap().clone();
    assert!(seen.iter().any(|line| line.starts_with("set prices ")));
    assert!(seen.iter().any(|line| line.starts_with("get prices")));
    assert!(seen.iter().any(|line| line.starts_with("incr cups ")));
    assert!(seen.iter().any(|line| line.starts_with("delete prices")));
}

#[test]
#[ignore = "downloads packages for the first build"]
fn memcached_missing_key_returns_a_reason() {
    let program = build("memcached-miss", MEMCACHED);
    let cache = Cache::new();
    let env = [("MEMCACHED_URL", cache.url.clone())];
    assert_eq!(
        run(&program, "get", "", "", &env),
        "failed no value is saved for this key"
    );
}
