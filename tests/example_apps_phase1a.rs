//! Run the generated hosts as well as checking the Blasto source.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct App(PathBuf);

impl Drop for App {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn check_and_test(app: &str) -> String {
    let source = format!("examples/apps/{app}/src/main.blasto");
    let cli = || Command::new(env!("CARGO_BIN_EXE_blasto"));
    for command in ["check", "test"] {
        run(cli().args([command, &source]));
    }
    source
}

fn build(app: &str, target: &str, name: &str) -> App {
    let source = check_and_test(app);
    let dir = std::env::temp_dir().join(format!("blasto-{app}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let work = App(dir);
    let cli = || Command::new(env!("CARGO_BIN_EXE_blasto"));
    run(cli()
        .args(["build", &source, &format!("--emit={target}"), "-o"])
        .arg(work.0.join(name)));
    work
}

#[test]
fn worker_serves_labels_with_the_wasi_host() {
    let source = check_and_test("cloudflare-worker-api");
    let dir = std::env::temp_dir().join(format!("blasto-worker-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let app = App(dir);
    let cli = || Command::new(env!("CARGO_BIN_EXE_blasto"));

    // Always verify Rust codegen even when wasm32-wasip1 is not installed on the host.
    run(cli()
        .args(["build", &source, "--emit=rust", "-o"])
        .arg(app.0.join("worker.rs")));

    let doctor = cli()
        .args(["doctor", "--target=cloudflare-workers", &source])
        .output()
        .unwrap();
    if !doctor.status.success() {
        let stderr = String::from_utf8_lossy(&doctor.stderr);
        if stderr.contains("wasm32-wasip1") {
            return;
        }
        panic!(
            "worker doctor failed unexpectedly:\n{}\n{stderr}",
            String::from_utf8_lossy(&doctor.stdout)
        );
    }

    run(cli()
        .args(["build", &source, "--emit=worker", "-o"])
        .arg(app.0.join("bundle")));

    // Node needs an explicit WebAssembly.Module in place of Wrangler's import.
    run(Command::new("node")
        .current_dir(app.0.join("bundle"))
        .args([
            "--input-type=module",
            "-e",
            r#"
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
globalThis.program = new WebAssembly.Module(readFileSync('program.wasm'))
const js = readFileSync('worker.mjs', 'utf8').replace("import program from './program.wasm'", '')
const { handle } = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'))
const get = path => handle(new Request('https://example.org' + path), { CAFE_NAME: 'Maple' })
assert.deepEqual(await (await get('/cafe')).json(), { name: 'Maple' })
const reply = await get('/label?order=7')
assert.equal(reply.status, 200)
const label = JSON.parse(Buffer.from((await reply.json()).code, 'base64url'))
assert.equal(label.cafe, 'Maple')
assert.equal(label.order, 7)
assert.match(label.day, /^\d{4}-\d\d-\d\d$/)
assert.equal((await get('/label?order=0')).status, 400)
"#,
        ]));
}

#[test]
fn guestbook_persists_only_valid_forms_and_escapes_on_display() {
    let app = build("cgi-guestbook", "cgi", "book.cgi");
    let file = app.0.join("entries");
    fs::write(&file, "").unwrap();
    let request = |method: &str, query: &str, body: &str, size: usize| {
        let mut child = Command::new(app.0.join("book.cgi"))
            .env("GUESTBOOK_FILE", &file)
            .env("REQUEST_METHOD", method)
            .env("HTTP_COOKIE", "visited=yes")
            .env("QUERY_STRING", query)
            .env("CONTENT_TYPE", "application/x-www-form-urlencoded")
            .env("CONTENT_LENGTH", size.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // The program may already have rejected the query before reading stdin.
        if let Err(err) = child.stdin.take().unwrap().write_all(body.as_bytes()) {
            assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe);
        }
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        let text = String::from_utf8(result.stdout).unwrap();
        let (headers, html) = text.split_once("\r\n\r\n").unwrap();
        assert!(headers.contains("Content-Type: text/html"));
        assert!(headers.contains("Set-Cookie: visited=yes"));
        html.to_owned()
    };
    assert!(request("GET", "", "", 0).contains("Be the first"));
    let body = "name=Jo&message=Tea+%26+%3Ccake%3E";
    assert!(request("POST", "", body, body.len()).contains("Thanks for signing"));
    let page = request("GET", "", "", 0);
    assert!(page.contains("Welcome back!"));
    assert!(page.contains("<li>Jo: Tea &amp; &lt;cake&gt;</li>"));
    for invalid in [
        "name=+&message=x",
        "name=A&message=%00",
        "name=A&message=%GG",
        "name=A&message=%FF",
        "name=A&message=%",
        "name=A&message=a%0Ab",
        "name=A&%6Eame=B&message=x",
    ] {
        request("POST", "", invalid, invalid.len());
    }
    request("POST", "extra=1", body, body.len());
    request("POST", "", body, body.len() + 1);
    request("POST", "", "", 8193);
    assert_eq!(fs::read_to_string(file).unwrap(), "Jo: Tea & <cake>\n");
}
