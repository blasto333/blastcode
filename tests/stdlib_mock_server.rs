//! Compile real Blasto programs and run them against servers on 127.0.0.1.
//!
//! `cargo test --offline` cannot download packages. The tests that always run
//! compile the generated Rust, unchanged, with the small `reqwest` stand-in in
//! `tests/support`. The ignored tests build with the real packages, so the
//! first build needs a network connection. No test calls an outside service.
//!
//! cargo test --locked --offline --test stdlib_mock_server -- --ignored
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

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

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
    wait: Duration,
}

fn reply(status: u16, body: impl Into<Vec<u8>>) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.into(),
        wait: Duration::ZERO,
    }
}

impl Reply {
    fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

type Answer = dyn Fn(&Request, usize) -> Option<Reply> + Send + Sync;

/// Answers each request with a function and keeps what arrived. The function
/// also gets the number of earlier requests. With no reply, the server closes
/// the connection.
struct Mock {
    url: String,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Mock {
    fn new(answer: impl Fn(&Request, usize) -> Option<Reply> + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (log, answer): (_, Arc<Answer>) = (seen.clone(), Arc::new(answer));
        // The thread ends with the test process.
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (log, answer) = (log.clone(), answer.clone());
                std::thread::spawn(move || serve(stream, &log, &*answer));
            }
        });
        Self { url, seen }
    }

    fn always(status: u16, body: &'static str) -> Self {
        Self::new(move |_, _| Some(reply(status, body)))
    }

    fn at(&self, path: &str) -> String {
        format!("{}{path}", self.url)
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
        let old = headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
        assert!(old.is_none(), "{name} arrived twice");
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
    let number = {
        let mut log = log.lock().unwrap();
        log.push(request.clone());
        log.len() - 1
    };
    let reply = answer(&request, number)?;
    std::thread::sleep(reply.wait);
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

/// Each name picks one call. The program prints its result, or `failed` and the
/// reason. It never joins text to a result, since that would limit it to 1 MiB.
const HTTP: &[(&str, &str)] = &[
    ("get", "get(url)"),
    ("post", "post(url, text)"),
    ("put", "put(url, text)"),
    ("patch", "patch(url, text)"),
    ("del", "del(url)"),
    ("head", r#"requestFull("HEAD", url, "")"#),
    ("getFull", "getFull(url)"),
    ("postFull", r#"postFull(url, text, { headers: { "Content-Type": "text/plain" } })"#),
    ("getBytes", "getBytes(url)"),
    ("postBytes", r#"postBytes(url, text, { headers: { "Content-Type": "image/png" } })"#),
    ("requestBytes", r#"requestBytes("PUT", url, text)"#),
    ("postJson", "postJson(url, text)"),
    ("requestJson", r#"requestJson("GET", url, text)"#),
    ("postForm", "postForm(url, text)"),
    ("postMultipart", "postMultipart(url, text)"),
    ("follow", "getFull(url, { followRedirects: true })"),
    ("followOnce", "get(url, { maxRedirects: 1 })"),
    ("followPost", "postFull(url, text, { followRedirects: true })"),
    (
        "followSecret",
        r#"get(url, { followRedirects: true, bearerEnv: "CAFE_TOKEN", headersEnv: { "X-Api-Key": "CAFE_KEY" }, headers: { "X-Note": text } })"#,
    ),
    ("secret", r#"get(url, { bearerEnv: "CAFE_TOKEN", headersEnv: { "X-Api-Key": "CAFE_KEY" } })"#),
    ("retry", "get(url, { maxRetries: 2, retryDelayMs: 1 })"),
    ("retrySlow", "get(url, { maxRetries: 2, retryDelayMs: 30000 })"),
    (
        "retryPost",
        "postFull(url, text, { maxRetries: 2, retryDelayMs: 1, idempotencyKey: \"order-\" + text })",
    ),
    ("timeout", "get(url, { timeoutMs: 300 })"),
];

const SQL: &[(&str, &str)] = &[
    ("execute", "execute(url, text)"),
    ("query", "query(url, text)"),
    ("queryOne", "queryOne(url, text)"),
    ("transaction", "transaction(text)"),
];

const AWS: &[(&str, &str)] = &[
    ("s3Put", r#"s3Put("cafe-menu", url, text)"#),
    ("s3Get", r#"s3Get("cafe-menu", url)"#),
    ("s3Delete", r#"s3Delete("cafe-menu", url)"#),
    ("sqsSend", "sqsSend(url, text)"),
    ("getSecret", "getSecret(url)"),
];

fn source(module: &str, calls: &[(&str, &str)]) -> String {
    let mut names: Vec<_> = calls
        .iter()
        .map(|(_, call)| call.split('(').next().unwrap())
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut source = format!(
        "import {{ {} }} from \"blasto:{module}\";\n",
        names.join(", ")
    );
    source += &format!(
        "export function {module}(action: string, url: string, text: string): string {{\n"
    );
    for (name, call) in calls {
        source += &format!(
            "if (action === \"{name}\") {{ if (const reply = {call}) {{ return reply; }} \
             else (const reason) {{ return \"failed \" + reason; }} }}\n"
        );
    }
    source + "return \"unknown\";\n}\n"
}

/// Write one file for each module and a `main` that calls the first match.
fn project(name: &str, modules: &[(&str, &[(&str, &str)])]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mock server {name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let mut main = String::new();
    let mut choose = String::new();
    for (module, calls) in modules {
        fs::write(dir.join(format!("{module}.blasto")), source(module, calls)).unwrap();
        main += &format!("import {{ {module} }} from \"./{module}.blasto\";\n");
        choose += &format!(
            "if (module === \"{module}\") {{ console.log({module}(action, url, text)); }}\n"
        );
    }
    main += &format!(
        "function main(module: string, action: string, url: string, text: string): void {{\n{choose}}}\n"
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

/// Build the generated Rust with the stand-in. This needs no packages.
fn offline() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let dir = project("offline", &[("http", HTTP)]);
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

/// Build with the real packages from crates.io.
fn packages() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let dir = project("packages", &[("http", HTTP), ("sql", SQL)]);
        blasto(&dir, &["build", "main.blasto", "-o", "main"]);
        dir.join("main")
    })
}

struct Program<'a> {
    path: &'a Path,
    module: &'static str,
    env: Vec<(&'static str, String)>,
}

impl Program<'_> {
    fn call(&self, action: &str, url: &str, text: &str) -> Result<String, String> {
        let mut command = Command::new(self.path);
        for name in ["http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
            command.env_remove(name);
        }
        for (name, value) in &self.env {
            command.env(name, value);
        }
        let output = command.args([self.module, action, url, text]).output();
        let output = output.unwrap();
        assert!(output.status.success(), "{action}: {output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let text = text.trim_end_matches(['\r', '\n']);
        assert_ne!(text, "unknown", "{action}");
        match text.strip_prefix("failed ") {
            Some(reason) => Err(reason.into()),
            None => Ok(text.into()),
        }
    }

    fn json(&self, action: &str, url: &str, text: &str) -> Value {
        let reply = self.call(action, url, text).unwrap();
        serde_json::from_str(&reply).unwrap()
    }
}

fn http(path: &Path) -> Program<'_> {
    Program {
        path,
        module: "http",
        env: vec![
            ("CAFE_TOKEN", "sample-token".into()),
            ("CAFE_KEY", "sample-key".into()),
        ],
    }
}

fn methods_and_bodies_arrive(program: &Program) {
    for (action, method, sent) in [
        ("get", "GET", ""),
        ("post", "POST", "{\"item\":\"Tea\"}"),
        ("put", "PUT", "{}"),
        ("patch", "PATCH", "{}"),
        ("del", "DELETE", ""),
    ] {
        let mock = Mock::always(200, "caf\u{e9}");
        let reply = program.call(action, &mock.at("/menu?size=2"), sent);
        assert_eq!(reply.unwrap(), "caf\u{e9}", "{action}");
        let seen = mock.only();
        assert_eq!((seen.method.as_str(), seen.text()), (method, sent));
        assert_eq!(seen.path, "/menu?size=2");
        assert_eq!(seen.header("user-agent"), "blasto");
        let kind = if sent.is_empty() {
            ""
        } else {
            "application/json"
        };
        assert_eq!(seen.header("content-type"), kind, "{action}");
    }
}

fn a_full_reply_has_the_status_and_headers(program: &Program) {
    let mock = Mock::new(|_, _| {
        let missing = reply(404, "no tea \"today\"");
        Some(missing.with("X-Shop", "a").with("X-Shop", "b"))
    });
    let url = mock.at("/menu");
    assert_eq!(program.call("get", &url, "").unwrap_err(), "HTTP 404");
    for action in ["getFull", "postFull"] {
        let full = program.json(action, &url, "milk");
        assert_eq!(full["status"], 404);
        assert_eq!(full["headers"]["x-shop"], "a, b");
        assert_eq!(full["body"], "no tea \"today\"");
        assert_eq!(full["bodyBase64"], "");
        assert_eq!(full["url"], url);
    }
    let sent = &mock.seen()[2];
    assert_eq!(
        (sent.text(), sent.header("content-type")),
        ("milk", "text/plain")
    );
    let head = program.json("head", &url, "");
    assert_eq!((&head["status"], &head["body"]), (&json!(404), &json!("")));
}

fn bytes_travel_as_base64(program: &Program) {
    // 0xff can never start UTF-8 text.
    let mock = Mock::new(|_, _| Some(reply(200, [0xff, 0x00, 0x10])));
    let url = mock.at("/tea.png");
    assert_eq!(program.call("getBytes", &url, "").unwrap(), "/wAQ");
    let error = program.call("get", &url, "").unwrap_err();
    assert_eq!(error, "the reply is not UTF-8 text");
    let full = program.json("getFull", &url, "");
    assert_eq!(
        (&full["body"], &full["bodyBase64"]),
        (&json!(""), &json!("/wAQ"))
    );

    let mock = Mock::always(200, "saved");
    assert_eq!(
        program.call("postBytes", &mock.at("/"), "/wAQ").unwrap(),
        "saved"
    );
    let full = program.json("requestBytes", &mock.at("/"), "/wAQ");
    assert_eq!(full["bodyBase64"], "c2F2ZWQ=");
    let seen = mock.seen();
    for (seen, method, kind) in [
        (&seen[0], "POST", "image/png"),
        (&seen[1], "PUT", "application/octet-stream"),
    ] {
        assert_eq!(seen.body, [0xff, 0x00, 0x10]);
        assert_eq!(
            (seen.method.as_str(), seen.header("content-type")),
            (method, kind)
        );
    }
    let error = program
        .call("postBytes", &mock.at("/"), "Tea!")
        .unwrap_err();
    assert_eq!(error, "write the body as base64 text");
    assert_eq!(mock.seen().len(), 2);
}

fn files_can_be_larger_than_text(program: &Program) {
    for (size, bytes) in [(3 << 20, Ok(4 << 20)), ((16 << 20) + 1, Err("16 MiB"))] {
        let mock = Mock::new(move |_, _| Some(reply(200, vec![b'x'; size])));
        let error = program.call("get", &mock.at("/"), "").unwrap_err();
        assert_eq!(error, "the reply exceeds 1 MiB");
        let file = program.call("getBytes", &mock.at("/"), "");
        let file = file.map(|text| text.len());
        assert_eq!(
            file,
            bytes.map_err(|limit| format!("the reply exceeds {limit}"))
        );
    }
}

fn json_is_checked_in_both_directions(program: &Program) {
    let mock = Mock::always(200, "{\"id\":7}");
    let url = mock.at("/orders");
    assert_eq!(
        program
            .call("postJson", &url, "{\"item\":\"Tea\"}")
            .unwrap(),
        "{\"id\":7}"
    );
    assert_eq!(program.call("requestJson", &url, "").unwrap(), "{\"id\":7}");
    let error = program.call("postJson", &url, "{item}").unwrap_err();
    assert_eq!(error, "write the body as JSON text");
    let seen = mock.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].header("content-type"), "application/json");
    assert_eq!(seen[1].method, "GET");
    assert!(seen
        .iter()
        .all(|seen| seen.header("accept") == "application/json"));
    let page = Mock::always(200, "<html>");
    let error = program.call("postJson", &page.at("/"), "{}").unwrap_err();
    assert_eq!(error, "the reply is not JSON");
}

fn forms_arrive_encoded(program: &Program) {
    let mock = Mock::always(200, "ok");
    let fields = r#"{"item":"Mint tea & milk","count":2,"hot":true}"#;
    program.call("postForm", &mock.at("/"), fields).unwrap();
    let seen = mock.only();
    assert_eq!(seen.text(), "item=Mint+tea+%26+milk&count=2&hot=true");
    let kind = "application/x-www-form-urlencoded";
    assert_eq!(seen.header("content-type"), kind);
}

fn multipart_files_arrive_whole(program: &Program) {
    let mock = Mock::always(200, "ok");
    let parts = r#"[{"name":"note","value":"Two cups"},
        {"name":"photo","filename":"tea.png","contentType":"image/png","base64":"/wAQ"}]"#;
    program.call("postMultipart", &mock.at("/"), parts).unwrap();
    let seen = mock.only();
    let kind = seen.header("content-type");
    let line = kind.strip_prefix("multipart/form-data; boundary=").unwrap();
    let mut expected = format!(
        "--{line}\r\nContent-Disposition: form-data; name=\"note\"\r\n\r\nTwo cups\r\n\
         --{line}\r\nContent-Disposition: form-data; name=\"photo\"; filename=\"tea.png\"\r\n\
         Content-Type: image/png\r\n\r\n"
    )
    .into_bytes();
    expected.extend([0xff, 0x00, 0x10]);
    expected.extend(format!("\r\n--{line}--\r\n").as_bytes());
    assert_eq!(seen.body, expected);
}

fn redirects_wait_for_permission(program: &Program) {
    let mock = Mock::new(|request, _| {
        Some(match request.path.as_str() {
            "/old" => reply(302, "").with("Location", "/newer?a=1"),
            "/newer?a=1" => reply(307, "").with("Location", "final"),
            "/keep" => reply(308, "").with("Location", "/final"),
            "/loop" => reply(302, "").with("Location", "/loop"),
            "/file" => reply(302, "").with("Location", "file:///etc/hosts"),
            _ => reply(200, "here"),
        })
    });
    let url = mock.at("/old");
    assert_eq!(program.call("get", &url, "").unwrap_err(), "HTTP 302");
    let stopped = program.json("getFull", &url, "");
    assert_eq!(stopped["status"], 302);
    assert_eq!(stopped["headers"]["location"], "/newer?a=1");
    assert_eq!(mock.seen().len(), 2);

    let full = program.json("follow", &url, "");
    assert_eq!(
        (&full["status"], &full["body"]),
        (&json!(200), &json!("here"))
    );
    assert_eq!(full["url"], mock.at("/final"));
    for (action, path) in [("followOnce", "/old"), ("follow", "/loop")] {
        let error = program.call(action, &mock.at(path), "").unwrap_err();
        assert_eq!(error, "too many redirects");
    }
    let error = program.call("follow", &mock.at("/file"), "").unwrap_err();
    assert_eq!(
        error,
        "a redirect leads to an address that is not safe to open"
    );

    // A 302 turns a POST into a GET. A 308 repeats it.
    let count = mock.seen().len();
    program.json("followPost", &url, "Tea");
    program.json("followPost", &mock.at("/keep"), "Tea");
    let sent: Vec<_> = mock.seen()[count..]
        .iter()
        .map(|seen| {
            let typed = !seen.header("content-type").is_empty();
            (seen.method.clone(), seen.text().to_owned(), typed)
        })
        .collect();
    let post = || ("POST".to_owned(), "Tea".to_owned(), true);
    let get = || ("GET".to_owned(), String::new(), false);
    assert_eq!(sent, [post(), get(), get(), post(), post()]);
}

fn secrets_stay_on_their_own_site(program: &Program) {
    let mock = Mock::always(200, "ok");
    program.call("secret", &mock.at("/"), "").unwrap();
    let seen = mock.only();
    assert_eq!(seen.header("authorization"), "Bearer sample-token");
    assert_eq!(seen.header("x-api-key"), "sample-key");

    // The other site sends the call back. The secret must not return either.
    let home = Arc::new(OnceLock::<String>::new());
    let back = home.clone();
    let other = Mock::new(move |_, _| {
        Some(reply(302, "").with("Location", format!("{}/end", back.get()?)))
    });
    let away = other.at("/away");
    let first = Mock::new(move |request, _| {
        Some(match request.path.as_str() {
            "/start" => reply(302, "").with("Location", "/same"),
            "/same" => reply(302, "").with("Location", away.clone()),
            _ => reply(200, "done"),
        })
    });
    home.set(first.url.clone()).unwrap();
    let done = program.call("followSecret", &first.at("/start"), "hi");
    assert_eq!(done.unwrap(), "done");
    let seen = first.seen();
    let secrets = |seen: &Request| {
        assert_eq!(seen.header("x-note"), "hi");
        let token = seen.header("authorization") == "Bearer sample-token";
        assert_eq!(token, seen.header("x-api-key") == "sample-key");
        assert!(token || seen.header("authorization").is_empty());
        token
    };
    let kept: Vec<_> = seen.iter().map(secrets).collect();
    assert_eq!(kept, [true, true, false]);
    assert!(!secrets(&other.only()));
}

fn a_missing_secret_sends_nothing(program: &Program) {
    let mock = Mock::always(200, "ok");
    let empty = Program {
        env: vec![("CAFE_TOKEN", String::new())],
        ..http(program.path)
    };
    let error = empty.call("secret", &mock.at("/"), "").unwrap_err();
    assert!(error.starts_with("missing environment variable CAFE_"));
    assert!(mock.seen().is_empty());
}

fn retries_are_counted_and_optional(program: &Program) {
    let busy = |status: u16| {
        Mock::new(move |_, number| {
            Some(if number < 2 {
                reply(status, "busy")
            } else {
                reply(200, "ready")
            })
        })
    };
    for status in [429, 500, 503] {
        let mock = busy(status);
        assert_eq!(program.call("retry", &mock.at("/"), "").unwrap(), "ready");
        assert_eq!(mock.seen().len(), 3);
    }
    let mock = busy(503);
    assert_eq!(
        program.call("get", &mock.at("/"), "").unwrap_err(),
        "HTTP 503"
    );
    assert_eq!(mock.seen().len(), 1);
    let mock = Mock::always(503, "busy");
    assert_eq!(
        program.call("retry", &mock.at("/"), "").unwrap_err(),
        "HTTP 503"
    );
    assert_eq!(mock.seen().len(), 3);
    let mock = Mock::always(404, "");
    assert_eq!(
        program.call("retry", &mock.at("/"), "").unwrap_err(),
        "HTTP 404"
    );
    assert_eq!(mock.seen().len(), 1);

    // A connection that breaks counts as a passing problem.
    let mock = Mock::new(|_, number| (number == 1).then(|| reply(200, "back")));
    assert_eq!(program.call("retry", &mock.at("/"), "").unwrap(), "back");
    assert_eq!(mock.seen().len(), 2);
}

fn retry_after_replaces_the_usual_wait(program: &Program) {
    // The usual wait here is 30 seconds, so only the header can explain a
    // quick answer. A date in the past means now.
    for value in ["0", "Wed, 21 Oct 2015 07:28:00 GMT"] {
        let mock = Mock::new(move |_, number| {
            Some(match number {
                0 => reply(429, "").with("Retry-After", value),
                _ => reply(200, "ready"),
            })
        });
        let start = Instant::now();
        assert_eq!(
            program.call("retrySlow", &mock.at("/"), "").unwrap(),
            "ready"
        );
        assert!(start.elapsed() < Duration::from_secs(20));
    }
    let mock = Mock::new(|_, number| {
        Some(match number {
            0 => reply(503, "").with("Retry-After", "1"),
            _ => reply(200, "ready"),
        })
    });
    let start = Instant::now();
    assert_eq!(program.call("retry", &mock.at("/"), "").unwrap(), "ready");
    assert!(start.elapsed() >= Duration::from_secs(1));
    // A wait past the time limit ends the call at once.
    let mock = Mock::new(|_, _| Some(reply(503, "").with("Retry-After", "3600")));
    assert_eq!(
        program.call("retry", &mock.at("/"), "").unwrap_err(),
        "HTTP 503"
    );
    assert_eq!(mock.seen().len(), 1);
}

fn every_try_has_the_same_idempotency_key(program: &Program) {
    let mock = Mock::new(|_, number| Some(reply(if number == 0 { 500 } else { 201 }, "ok")));
    let full = program.json("retryPost", &mock.at("/"), "7");
    assert_eq!(full["status"], 201);
    let seen = mock.seen();
    assert_eq!(seen.len(), 2);
    for seen in &seen {
        assert_eq!(
            (seen.header("idempotency-key"), seen.text()),
            ("order-7", "7")
        );
    }
    // With no tries left, a full reply still shows what the service said.
    let mock = Mock::always(503, "closed");
    let full = program.json("retryPost", &mock.at("/"), "7");
    assert_eq!(
        (&full["status"], &full["body"]),
        (&json!(503), &json!("closed"))
    );
    assert_eq!(mock.seen().len(), 3);
}

fn slow_and_closed_services_give_a_reason(program: &Program) {
    let mock = Mock::new(|_, _| {
        Some(Reply {
            wait: Duration::from_secs(5),
            ..reply(200, "late")
        })
    });
    let start = Instant::now();
    let error = program.call("timeout", &mock.at("/"), "").unwrap_err();
    assert_eq!(error, "request timed out");
    assert!(start.elapsed() < Duration::from_secs(4));

    // Nothing listens on this port once the listener is gone.
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", port.local_addr().unwrap());
    drop(port);
    assert_eq!(
        program.call("get", &url, "").unwrap_err(),
        "could not connect"
    );
}

/// Run each check with the stand-in, and all of them with real `reqwest`.
macro_rules! http_tests {
    ($($name:ident),* $(,)?) => {
        mod http_offline {
            $(#[test] fn $name() { super::$name(&super::http(super::offline())); })*
        }

        #[test]
        #[ignore = "downloads packages for the first build"]
        fn the_same_calls_work_through_reqwest() {
            let program = http(packages());
            $($name(&program);)*
        }
    };
}

http_tests!(
    methods_and_bodies_arrive,
    a_full_reply_has_the_status_and_headers,
    bytes_travel_as_base64,
    files_can_be_larger_than_text,
    json_is_checked_in_both_directions,
    forms_arrive_encoded,
    multipart_files_arrive_whole,
    redirects_wait_for_permission,
    secrets_stay_on_their_own_site,
    a_missing_secret_sends_nothing,
    retries_are_counted_and_optional,
    retry_after_replaces_the_usual_wait,
    every_try_has_the_same_idempotency_key,
    slow_and_closed_services_give_a_reason,
);

/// Open a new database file for one test.
fn database(name: &str) -> Program<'static> {
    let path = packages();
    let file = path.with_file_name(format!("{name}.db"));
    let _ = fs::remove_file(&file);
    Program {
        path,
        module: "sql",
        env: vec![(
            "DATABASE_URL",
            format!("sqlite://{}?mode=rwc", file.display()),
        )],
    }
}

#[test]
#[ignore = "downloads packages for the first build"]
fn sqlite_saves_and_reads_rows() {
    let cafe = database("rows");
    let create = "CREATE TABLE menu (name TEXT UNIQUE, price INTEGER)";
    assert_eq!(cafe.call("execute", create, "[]").unwrap(), "0");
    let insert = "INSERT INTO menu VALUES (?, ?)";
    for values in [r#"["Tea", 3]"#, r#"["Mint'; DROP TABLE menu; --", 4]"#] {
        assert_eq!(cafe.call("execute", insert, values).unwrap(), "1");
    }
    let rows = cafe.json("query", "SELECT * FROM menu WHERE price < ?", "[4]");
    assert_eq!(rows, json!([{"name": "Tea", "price": 3}]));
    let count = cafe.json("queryOne", "SELECT COUNT(*) AS n FROM menu", "[]");
    assert_eq!(count, json!({"n": 2}));
    let none = "SELECT * FROM menu WHERE price > 9";
    assert_eq!(cafe.json("query", none, "[]"), json!([]));
    assert_eq!(
        cafe.call("queryOne", none, "[]").unwrap_err(),
        "no row matched"
    );
    let twice = cafe.call("execute", insert, r#"["Tea", 5]"#).unwrap_err();
    assert_eq!(twice, "the change breaks a rule of the table");
    let error = cafe.call("query", "SELECT missing FROM menu", "[]");
    assert_eq!(
        error.unwrap_err(),
        "the database rejected the statement with code 1"
    );
}

#[test]
#[ignore = "downloads packages for the first build"]
fn a_sqlite_transaction_saves_everything_or_nothing() {
    let cafe = database("transaction");
    let create = "CREATE TABLE stock (name TEXT PRIMARY KEY, cups INTEGER CHECK (cups >= 0))";
    cafe.call("execute", create, "[]").unwrap();
    let sell = json!([
        {"sql": "INSERT INTO stock VALUES (?, ?), (?, ?)", "params": ["Tea", 5, "Milk", 1]},
        {"sql": "UPDATE stock SET cups = cups - ? WHERE name = ?", "params": [2, "Tea"]},
        {"sql": "DELETE FROM stock WHERE name = 'Cocoa'"},
    ]);
    let counts = cafe.call("transaction", "", &sell.to_string());
    assert_eq!(counts.unwrap(), "[2,1,0]");
    let stock = || cafe.json("query", "SELECT cups FROM stock ORDER BY name DESC", "[]");
    assert_eq!(stock(), json!([{"cups": 3}, {"cups": 1}]));

    let take = |name: &str, cups: i64| json!({"sql": "UPDATE stock SET cups = cups - ? WHERE name = ?", "params": [cups, name]});
    let columns = "write the statements as a JSON array of objects with sql and params";
    let control = "leave out BEGIN, COMMIT and ROLLBACK. transaction adds them for you";
    let values = "write the values as a JSON array of text, numbers, true, false or null";
    for (last, problem) in [
        (
            take("Milk", 2),
            "statement 2: the change breaks a rule of the table",
        ),
        (
            json!({"sql": "UPDATE missing SET a = 1"}),
            "statement 2: the database rejected the statement with code 1",
        ),
        (json!({"sql": " commit"}), control),
        (json!({"sql": "SELECT 1", "values": []}), columns),
        (json!({"params": []}), columns),
        (json!("SELECT 1"), columns),
        (json!({"sql": "SELECT ?", "params": [[1]]}), values),
    ] {
        let list = json!([take("Tea", 1), last]).to_string();
        let error = cafe.call("transaction", "", &list).unwrap_err();
        assert_eq!(error, problem);
        assert_eq!(stock(), json!([{"cups": 3}, {"cups": 1}]), "{list}");
    }
    assert_eq!(cafe.call("transaction", "", "[]").unwrap_err(), columns);
}

#[test]
#[ignore = "downloads packages for the first build"]
fn sqlite_columns_become_json() {
    let cafe = database("columns");
    let create = "CREATE TABLE kinds (absent TEXT, small TINYINT, big BIGINT, price REAL, \
        cost DECIMAL(10, 2), ready BOOLEAN, note VARCHAR(20), photo BLOB, day DATE, saved TIMESTAMP)";
    cafe.call("execute", create, "[]").unwrap();
    let insert = "INSERT INTO kinds VALUES (?, ?, ?, ?, ?, ?, ?, x'ff0010', ?, ?)";
    let values = r#"[null, -7, 9223372036854775807, 2.5, 3.25, true, "caf\u00e9", "2026-12-23", "2026-12-23 09:30:00"]"#;
    assert_eq!(cafe.call("execute", insert, values).unwrap(), "1");
    let row = cafe.json("queryOne", "SELECT * FROM kinds", "[]");
    let expected = json!({
        "absent": null, "small": -7, "big": i64::MAX, "price": 2.5, "cost": 3.25,
        "ready": true, "note": "caf\u{e9}", "photo": "/wAQ", "day": "2026-12-23",
        "saved": "2026-12-23 09:30:00",
    });
    assert_eq!(row, expected);
    // A result without a column still says what it holds.
    let sums = "SELECT 1 + 1 AS two, 1 / 2.0 AS half, x'' AS empty, NULL AS absent";
    let sums = cafe.json("queryOne", sums, "[]");
    assert_eq!(
        sums,
        json!({"two": 2, "half": 0.5, "empty": "", "absent": null})
    );
}

/// The other modules only call fixed public addresses. The AWS SDK accepts a
/// local one in `AWS_ENDPOINT_URL`.
#[test]
#[ignore = "downloads packages for the first build"]
fn aws_calls_reach_a_local_endpoint() {
    let dir = project("aws", &[("aws", AWS)]);
    blasto(&dir, &["build", "main.blasto", "-o", "main"]);
    let mock = Mock::new(|request, _| {
        let target = request.header("x-amz-target");
        Some(match (request.method.as_str(), target) {
            ("PUT", _) | ("DELETE", _) => reply(200, ""),
            ("GET", _) if request.path.contains("missing") => {
                reply(404, "<Error><Code>NoSuchKey</Code></Error>")
            }
            ("GET", _) => reply(200, "Tea"),
            (_, "AmazonSQS.SendMessage") => reply(200, r#"{"MessageId":"message-1"}"#),
            (_, "secretsmanager.GetSecretValue") => reply(200, r#"{"SecretString":"sample"}"#),
            _ => reply(400, "{}"),
        })
    });
    let absent = dir.join("no-such-file").display().to_string();
    let cafe = Program {
        path: &dir.join("main"),
        module: "aws",
        env: vec![
            ("AWS_ENDPOINT_URL", mock.url.clone()),
            ("AWS_REGION", "us-east-1".into()),
            ("AWS_ACCESS_KEY_ID", "sample".into()),
            ("AWS_SECRET_ACCESS_KEY", "sample".into()),
            ("AWS_EC2_METADATA_DISABLED", "true".into()),
            ("AWS_CONFIG_FILE", absent.clone()),
            ("AWS_SHARED_CREDENTIALS_FILE", absent),
        ],
    };
    assert_eq!(cafe.call("s3Put", "today.txt", "Tea").unwrap(), "OK");
    assert_eq!(cafe.call("s3Get", "today.txt", "").unwrap(), "Tea");
    assert!(cafe.call("s3Get", "missing.txt", "").is_err());
    assert_eq!(cafe.call("s3Delete", "today.txt", "").unwrap(), "OK");
    let queue = mock.at("/123456789012/orders");
    assert_eq!(cafe.call("sqsSend", &queue, "Tea").unwrap(), "message-1");
    assert_eq!(cafe.call("getSecret", "cafe/key", "").unwrap(), "sample");
    let seen = mock.seen();
    let start = "/cafe-menu/today.txt";
    assert!(seen[0].path.starts_with(start), "{}", seen[0].path);
    assert!(String::from_utf8_lossy(&seen[0].body).contains("Tea"));
    let sent = seen
        .iter()
        .find(|seen| seen.header("x-amz-target") == "AmazonSQS.SendMessage");
    let sent: Value = serde_json::from_slice(&sent.unwrap().body).unwrap();
    assert_eq!(
        (&sent["QueueUrl"], &sent["MessageBody"]),
        (&json!(queue), &json!("Tea"))
    );
}

const SUPABASE: &[(&str, &str)] = &[
    ("select", r#"select(url, text)"#),
    ("insert", r#"insert(url, text)"#),
    ("update", r#"update(url, "id=eq.1", text)"#),
    ("remove", r#"remove(url, text)"#),
];

const FIREBASE: &[(&str, &str)] = &[
    ("get", "get(url)"),
    ("set", "set(url, text)"),
    ("remove", "remove(url)"),
];

const AUTH0: &[(&str, &str)] = &[
    ("getUser", "getUser(url)"),
    ("createUser", "createUser(text)"),
    ("listUsers", "listUsers(url)"),
];

const CLERK: &[(&str, &str)] = &[
    ("getUser", "getUser(url)"),
    ("listUsers", "listUsers(url)"),
    ("createUser", "createUser(text)"),
];

const DATADOG: &[(&str, &str)] = &[
    ("metric", "metric(url, text)"),
    ("log", "log(text)"),
    ("event", "event(url, text)"),
];

const SENTRY: &[(&str, &str)] = &[("capture", "capture(text)"), ("event", "event(text)")];

const PAGERDUTY: &[(&str, &str)] = &[
    ("trigger", "trigger(text)"),
    ("resolve", "resolve(url)"),
    ("acknowledge", "acknowledge(url)"),
];

const POSTGRES: &[(&str, &str)] = &[
    ("query", "query(url, text)"),
    ("queryOne", "queryOne(url, text)"),
    ("execute", "execute(url, text)"),
];

const MYSQL: &[(&str, &str)] = POSTGRES;

const KAFKA: &[(&str, &str)] = &[
    ("produce", "produce(url, text)"),
    ("consume", "consume(url)"),
];

const RABBITMQ: &[(&str, &str)] = &[("publish", "publish(url, text)"), ("get", "get(url)")];

const S3: &[(&str, &str)] = &[
    ("get", r#"get("cafe-menu", url)"#),
    ("put", r#"put("cafe-menu", url, text)"#),
    ("delete", r#"delete("cafe-menu", url)"#),
];

const R2: &[(&str, &str)] = &[
    ("get", "get(url)"),
    ("put", "put(url, text)"),
    ("delete", "delete(url)"),
];

const SQS: &[(&str, &str)] = &[
    ("send", "send(url, text)"),
    ("receive", "receive(url)"),
    ("delete", "delete(url, text)"),
];

const MONGODB: &[(&str, &str)] = &[
    ("find", r#"find(url, text)"#),
    ("findOne", r#"findOne(url, text)"#),
    ("insertOne", r#"insertOne(url, text)"#),
    ("updateOne", r#"updateOne(url, "{}", text)"#),
    ("deleteOne", r#"deleteOne(url, text)"#),
];

const REST: &[(&str, &[(&str, &str)])] = &[
    ("supabase", SUPABASE),
    ("firebase", FIREBASE),
    ("auth0", AUTH0),
    ("clerk", CLERK),
    ("datadog", DATADOG),
    ("sentry", SENTRY),
    ("pagerduty", PAGERDUTY),
];

const HYBRID: &[(&str, &[(&str, &str)])] = &[
    ("postgres", POSTGRES),
    ("mysql", MYSQL),
    ("kafka", KAFKA),
    ("rabbitmq", RABBITMQ),
    ("s3", S3),
    ("r2", R2),
    ("sqs", SQS),
    ("mongodb", MONGODB),
];

fn rest_env(url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("SUPABASE_URL", url.into()),
        ("SUPABASE_KEY", "sample-key".into()),
        ("FIREBASE_URL", url.into()),
        ("FIREBASE_TOKEN", "sample-token".into()),
        ("AUTH0_DOMAIN", url.into()),
        ("AUTH0_TOKEN", "sample-token".into()),
        ("CLERK_API_URL", url.into()),
        ("CLERK_SECRET_KEY", "sample-key".into()),
        ("DATADOG_URL", url.into()),
        ("DATADOG_API_KEY", "sample-key".into()),
        ("DATADOG_APP_KEY", "sample-app".into()),
        ("SENTRY_URL", url.into()),
        ("SENTRY_TOKEN", "sample-token".into()),
        ("PAGERDUTY_URL", url.into()),
        ("PAGERDUTY_TOKEN", "sample-token".into()),
        ("PAGERDUTY_ROUTING_KEY", "sample-route".into()),
        ("POSTGRES_REST_URL", url.into()),
        ("MYSQL_REST_URL", url.into()),
        ("KAFKA_REST_URL", url.into()),
        ("RABBITMQ_REST_URL", url.into()),
        ("S3_ENDPOINT_URL", url.into()),
        ("R2_ENDPOINT_URL", url.into()),
        ("SQS_ENDPOINT_URL", url.into()),
        ("MONGODB_REST_URL", url.into()),
        ("MONGODB_API_KEY", "sample-key".into()),
        ("MONGODB_DATABASE", "cafe".into()),
    ]
}

fn compile_standin(dir: &Path) {
    blasto(
        dir,
        &["build", "main.blasto", "--emit=rust", "-o", "main.rs"],
    );
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/reqwest.rs");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut command = Command::new(&rustc);
    command
        .current_dir(dir)
        .args(["--edition=2021", "--crate-type=rlib"]);
    finish(
        command
            .args(["--cap-lints=allow", "--crate-name=reqwest"])
            .arg(library),
    );
    let program = format!("main{}", std::env::consts::EXE_SUFFIX);
    let mut command = Command::new(&rustc);
    command
        .current_dir(dir)
        .args(["--edition=2021", "main.rs", "-o"]);
    finish(
        command
            .arg(&program)
            .args(["--extern", "reqwest=libreqwest.rlib"]),
    );
}

fn rest_offline() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let dir = project("phase2 rest", REST);
        compile_standin(&dir);
        dir.join(format!("main{}", std::env::consts::EXE_SUFFIX))
    })
}

fn hybrid_packages() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| {
        let dir = project("phase2 hybrid", HYBRID);
        blasto(&dir, &["build", "main.blasto", "-o", "main"]);
        dir.join("main")
    })
}

fn phase2(path: &Path, module: &'static str, url: &str) -> Program<'static> {
    Program {
        path: Box::leak(path.to_path_buf().into_boxed_path()),
        module,
        env: rest_env(url),
    }
}

fn rest_calls_reach_the_local_server(path: &Path) {
    let mock = Mock::new(|request, _| {
        Some(match (request.method.as_str(), request.path.as_str()) {
            ("GET", path) if path.starts_with("/rest/v1/menu") => reply(200, r#"[{"name":"Tea"}]"#),
            ("POST", path) if path.starts_with("/rest/v1/menu") => reply(201, r#"{"name":"Tea"}"#),
            ("PATCH", path) if path.starts_with("/rest/v1/menu") => {
                reply(200, r#"{"name":"Mint"}"#)
            }
            ("DELETE", path) if path.starts_with("/rest/v1/menu") => reply(200, ""),
            ("GET", path) if path.starts_with("/menus/today.json") => {
                reply(200, r#"{"item":"Tea"}"#)
            }
            ("PUT", path) if path.starts_with("/menus/today.json") => {
                reply(200, r#"{"item":"Tea"}"#)
            }
            ("DELETE", path) if path.starts_with("/menus/today.json") => reply(200, "null"),
            ("GET", path) if path.starts_with("/api/v2/users/") => {
                reply(200, r#"{"user_id":"auth0|1"}"#)
            }
            ("POST", "/api/v2/users") => reply(201, r#"{"user_id":"auth0|2"}"#),
            ("GET", path) if path.starts_with("/api/v2/users?") => reply(200, "[]"),
            ("GET", path) if path.starts_with("/v1/users/") => reply(200, r#"{"id":"user_1"}"#),
            ("GET", path) if path.starts_with("/v1/users?") => reply(200, "[]"),
            ("POST", "/v1/users") => reply(200, r#"{"id":"user_2"}"#),
            ("POST", "/api/v2/series") => reply(202, r#"{"status":"ok"}"#),
            ("POST", "/api/v2/logs") => reply(202, ""),
            ("POST", "/api/v1/events") => reply(202, r#"{"status":"ok"}"#),
            ("POST", "/api/0/envelope/") => reply(200, r#"{"id":"evt-1"}"#),
            ("POST", "/api/0/store/") => reply(200, r#"{"id":"evt-2"}"#),
            ("POST", "/v2/enqueue") => reply(202, r#"{"status":"success"}"#),
            _ => reply(404, "missing"),
        })
    });
    let url = mock.url.clone();

    let supabase = phase2(path, "supabase", &url);
    assert_eq!(
        supabase.call("select", "menu", "select=name").unwrap(),
        r#"[{"name":"Tea"}]"#
    );
    assert_eq!(
        supabase
            .call("insert", "menu", r#"{"name":"Tea"}"#)
            .unwrap(),
        r#"{"name":"Tea"}"#
    );
    assert_eq!(
        supabase
            .call("update", "menu", r#"{"name":"Mint"}"#)
            .unwrap(),
        r#"{"name":"Mint"}"#
    );
    assert_eq!(supabase.call("remove", "menu", "id=eq.1").unwrap(), "OK");

    let firebase = phase2(path, "firebase", &url);
    assert_eq!(
        firebase.call("get", "menus/today", "").unwrap(),
        r#"{"item":"Tea"}"#
    );
    assert_eq!(
        firebase
            .call("set", "menus/today", r#"{"item":"Tea"}"#)
            .unwrap(),
        r#"{"item":"Tea"}"#
    );
    assert_eq!(firebase.call("remove", "menus/today", "").unwrap(), "null");

    let auth0 = phase2(path, "auth0", &url);
    assert_eq!(
        auth0.call("getUser", "auth0|1", "").unwrap(),
        r#"{"user_id":"auth0|1"}"#
    );
    assert_eq!(
        auth0
            .call("createUser", "", r#"{"email":"sam@example.com"}"#)
            .unwrap(),
        r#"{"user_id":"auth0|2"}"#
    );
    assert_eq!(auth0.call("listUsers", "q=sam", "").unwrap(), "[]");

    let clerk = phase2(path, "clerk", &url);
    assert_eq!(
        clerk.call("getUser", "user_1", "").unwrap(),
        r#"{"id":"user_1"}"#
    );
    assert_eq!(clerk.call("listUsers", "limit=1", "").unwrap(), "[]");
    assert_eq!(
        clerk
            .call("createUser", "", r#"{"email_address":["sam@example.com"]}"#)
            .unwrap(),
        r#"{"id":"user_2"}"#
    );

    let datadog = phase2(path, "datadog", &url);
    assert_eq!(
        datadog.call("metric", "cafe.cups", "3").unwrap(),
        r#"{"status":"ok"}"#
    );
    assert_eq!(datadog.call("log", "", "oven ready").unwrap(), "OK");
    assert_eq!(
        datadog.call("event", "Menu saved", "Tea is ready").unwrap(),
        r#"{"status":"ok"}"#
    );

    let sentry = phase2(path, "sentry", &url);
    assert_eq!(
        sentry.call("capture", "", "menu missing").unwrap(),
        r#"{"id":"evt-1"}"#
    );
    assert_eq!(
        sentry
            .call("event", "", r#"{"message":"menu missing"}"#)
            .unwrap(),
        r#"{"id":"evt-2"}"#
    );

    let pagerduty = phase2(path, "pagerduty", &url);
    assert_eq!(
        pagerduty.call("trigger", "", "oven down").unwrap(),
        r#"{"status":"success"}"#
    );
    assert_eq!(
        pagerduty.call("resolve", "oven-1", "").unwrap(),
        r#"{"status":"success"}"#
    );
    assert_eq!(
        pagerduty.call("acknowledge", "oven-1", "").unwrap(),
        r#"{"status":"success"}"#
    );

    let seen = mock.seen();
    assert!(seen
        .iter()
        .any(|item| item.header("apikey") == "sample-key"));
    assert!(seen
        .iter()
        .any(|item| item.header("authorization") == "Bearer sample-token"));
    assert!(seen
        .iter()
        .any(|item| item.header("dd-api-key") == "sample-key"));
    let trigger = seen
        .iter()
        .find(|item| item.text().contains("\"event_action\":\"trigger\""))
        .unwrap();
    assert!(trigger.text().contains("\"routing_key\":\"sample-route\""));
}

fn a_missing_rest_key_sends_nothing(path: &Path) {
    let mock = Mock::always(200, "[]");
    let cafe = Program {
        path: Box::leak(path.to_path_buf().into_boxed_path()),
        module: "supabase",
        env: vec![("SUPABASE_URL", mock.url.clone())],
    };
    assert_eq!(
        cafe.call("select", "menu", "select=name").unwrap_err(),
        "missing environment variable SUPABASE_KEY"
    );
    assert!(mock.seen().is_empty());
}

fn hybrid_rest_calls_reach_the_local_server(path: &Path) {
    let mock = Mock::new(|request, _| {
        Some(match (request.method.as_str(), request.path.as_str()) {
            ("POST", "/sql") if request.text().contains("queryOne") => {
                reply(200, r#"{"name":"Tea"}"#)
            }
            ("POST", "/sql") if request.text().contains("execute") => reply(200, "1"),
            ("POST", "/sql") => reply(200, r#"[{"name":"Tea"}]"#),
            ("POST", "/produce") => reply(200, "OK"),
            ("POST", "/consume") => reply(200, r#"["Tea"]"#),
            ("POST", path) if path.starts_with("/queues/orders/publish") => reply(200, "OK"),
            ("GET", path) if path.starts_with("/queues/orders/get") => reply(200, "Tea"),
            ("PUT", "/cafe-menu/today.txt") => reply(200, ""),
            ("GET", "/cafe-menu/today.txt") => reply(200, "Tea"),
            ("DELETE", "/cafe-menu/today.txt") => reply(200, ""),
            ("PUT", "/today.txt") => reply(200, ""),
            ("GET", "/today.txt") => reply(200, "Tea"),
            ("DELETE", "/today.txt") => reply(200, ""),
            ("POST", "/") if request.text().contains("MessageBody") => {
                reply(200, r#"{"MessageId":"message-1"}"#)
            }
            ("POST", "/") if request.text().contains("ReceiptHandle") => reply(200, "OK"),
            ("POST", "/") => reply(200, r#"{"body":"Tea","receipt":"r1"}"#),
            ("POST", path) if path.starts_with("/action/findOne") => {
                reply(200, r#"{"item":"Tea"}"#)
            }
            ("POST", path) if path.starts_with("/action/insertOne") => reply(200, "order-1"),
            ("POST", path) if path.starts_with("/action/updateOne") => reply(200, "1"),
            ("POST", path) if path.starts_with("/action/deleteOne") => reply(200, "1"),
            ("POST", path) if path.starts_with("/action/find") => reply(200, r#"[{"item":"Tea"}]"#),
            _ => reply(404, "missing"),
        })
    });
    let url = mock.url.clone();

    let postgres = phase2(path, "postgres", &url);
    assert_eq!(
        postgres
            .call("query", "SELECT name FROM menu", "[]")
            .unwrap(),
        r#"[{"name":"Tea"}]"#
    );
    assert_eq!(
        postgres
            .call("queryOne", "SELECT name FROM menu", "[]")
            .unwrap(),
        r#"{"name":"Tea"}"#
    );
    assert_eq!(
        postgres
            .call("execute", "INSERT INTO menu VALUES ('Tea')", "[]")
            .unwrap(),
        "1"
    );

    let mysql = phase2(path, "mysql", &url);
    assert_eq!(
        mysql.call("query", "SELECT name FROM menu", "[]").unwrap(),
        r#"[{"name":"Tea"}]"#
    );

    let kafka = phase2(path, "kafka", &url);
    assert_eq!(kafka.call("produce", "orders", "Tea").unwrap(), "OK");
    assert_eq!(kafka.call("consume", "orders", "").unwrap(), r#"["Tea"]"#);

    let rabbitmq = phase2(path, "rabbitmq", &url);
    assert_eq!(rabbitmq.call("publish", "orders", "Tea").unwrap(), "OK");
    assert_eq!(rabbitmq.call("get", "orders", "").unwrap(), "Tea");

    let s3 = phase2(path, "s3", &url);
    assert_eq!(s3.call("put", "today.txt", "Tea").unwrap(), "OK");
    assert_eq!(s3.call("get", "today.txt", "").unwrap(), "Tea");
    assert_eq!(s3.call("delete", "today.txt", "").unwrap(), "OK");

    let r2 = phase2(path, "r2", &url);
    assert_eq!(r2.call("put", "today.txt", "Tea").unwrap(), "OK");
    assert_eq!(r2.call("get", "today.txt", "").unwrap(), "Tea");
    assert_eq!(r2.call("delete", "today.txt", "").unwrap(), "OK");

    let sqs = phase2(path, "sqs", &url);
    let queue = mock.at("/123/orders");
    assert_eq!(
        sqs.call("send", &queue, "Tea").unwrap(),
        r#"{"MessageId":"message-1"}"#
    );
    assert_eq!(
        sqs.call("receive", &queue, "").unwrap(),
        r#"{"body":"Tea","receipt":"r1"}"#
    );
    assert_eq!(sqs.call("delete", &queue, "r1").unwrap(), "OK");

    let mongodb = phase2(path, "mongodb", &url);
    assert_eq!(
        mongodb.call("find", "orders", r#"{"item":"Tea"}"#).unwrap(),
        r#"[{"item":"Tea"}]"#
    );
    assert_eq!(
        mongodb
            .call("findOne", "orders", r#"{"item":"Tea"}"#)
            .unwrap(),
        r#"{"item":"Tea"}"#
    );
    assert_eq!(
        mongodb
            .call("insertOne", "orders", r#"{"_id":"order-1","item":"Tea"}"#)
            .unwrap(),
        "order-1"
    );
    assert_eq!(
        mongodb
            .call("updateOne", "orders", r#"{"$set":{"count":3}}"#)
            .unwrap(),
        "1"
    );
    assert_eq!(
        mongodb
            .call("deleteOne", "orders", r#"{"_id":"order-1"}"#)
            .unwrap(),
        "1"
    );

    let sql = mock
        .seen()
        .into_iter()
        .find(|item| item.path == "/sql")
        .unwrap();
    assert!(sql.text().contains("\"query\":\"SELECT name FROM menu\""));
}

#[test]
fn phase2_rest_calls_work_with_the_stand_in() {
    rest_calls_reach_the_local_server(rest_offline());
    a_missing_rest_key_sends_nothing(rest_offline());
}

#[test]
#[ignore = "downloads packages for the first build"]
fn phase2_hybrid_rest_calls_work_with_the_real_packages() {
    hybrid_rest_calls_reach_the_local_server(hybrid_packages());
}
