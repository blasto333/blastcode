//! Native application tests. Cargo uses its local crate cache, HTTP stays on loopback.
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

struct App(PathBuf);

impl Drop for App {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn success(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{command:?}\n{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

impl App {
    fn build(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("blasto-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let app = App(dir);
        let source = format!("examples/apps/{name}/main.blasto");
        for action in ["check", "test", "build"] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_blasto"));
            cmd.env("CARGO_NET_OFFLINE", "true").args([action, &source]);
            if action == "build" {
                cmd.arg("-o").arg(app.binary());
            }
            success(&mut cmd);
        }
        app
    }

    fn binary(&self) -> PathBuf {
        self.0.join(format!("app{}", std::env::consts::EXE_SUFFIX))
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(self.binary());
        cmd.current_dir(&self.0).env("BLASTOKIT_DIR", &self.0);
        cmd
    }
}

#[test]
fn blastokit() {
    let app = App::build("devtools-cli");
    let run = |args: &[&str]| success(app.command().args(args));
    let help = run(&["--help"]);
    assert!(help.contains("blastokit"));
    assert_eq!(help, run(&["help"]));
    assert_eq!(
        app.command().arg("hash").output().unwrap().status.code(),
        Some(2)
    );
    fs::write(app.0.join("sample.bin"), [0, 255]).unwrap();
    let digest = "06eb7d6a69ee19e5fbdf749018d3d2abfa04bcbd1365db312eb86dc7169389b8";
    assert_eq!(
        run(&["hash", "sample.bin"]),
        format!("SHA-256  {digest}\nBase64   AP8=\nBytes    2\n")
    );
    fs::write(app.0.join("large.bin"), vec![0; 1024 * 1024 + 1]).unwrap();
    let large = app.command().args(["hash", "large.bin"]).output().unwrap();
    assert_eq!(large.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&large.stdout).contains("1 MiB"));
    fs::write(app.0.join("menu.csv"), "drink,price\r\nTea,2\r\nMilk,3\r\n").unwrap();
    assert_eq!(run(&["search", "^T.*[0-9]$", "menu.csv"]), "2: Tea,2\n");
    assert_eq!(run(&["search", "Cake", "menu.csv"]), "");
    let invalid = app
        .command()
        .args(["search", "[", "menu.csv"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
    let menu = run(&["convert", "json", "menu.csv"]);
    assert_eq!(
        serde_json::from_str::<Value>(&menu).unwrap()[0],
        json!({"drink":"Tea","price":"2"})
    );
    fs::write(app.0.join("menu.json"), menu).unwrap();
    assert!(run(&["convert", "csv", "menu.json"]).contains("Tea,2"));
    fs::write(app.0.join("price.yaml"), "tea: 2").unwrap();
    let toml = run(&["convert", "toml", "price.yaml"]);
    assert_eq!(toml.trim(), "tea = 2");
    fs::write(app.0.join("price.toml"), toml).unwrap();
    assert_eq!(run(&["convert", "yaml", "price.toml"]), "tea: 2\n");
    fs::write(app.0.join("packed"), run(&["gzip", "price.yaml"])).unwrap();
    assert_eq!(run(&["gunzip", "packed"]), "tea: 2\n");
    run(&["bookmark", "add", "https://example.org/tea"]);
    assert!(run(&["bookmark", "list"]).contains("https://example.org/tea"));
    run(&["bookmark", "clear"]);
    assert_eq!(run(&["bookmark", "list"]), "No bookmarks.\n");
}

struct Server(Child, u16);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Server {
    fn start(app: &App) -> Self {
        let mut child = app
            .command()
            .args(["--no-open", "--port", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
            let _ = tx.send(result);
        });
        let line = rx
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("desktop app did not print its address"))
            .unwrap();
        let port = line
            .trim()
            .strip_prefix("Open http://127.0.0.1:")
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|port| port.parse().ok())
            .unwrap_or_else(|| panic!("{line}"));
        Server(child, port)
    }

    fn request(&self, route: &str, body: &str, status: u16) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", self.1)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "{route} HTTP/1.0\r\nHost: 127.0.0.1:{}\r\n\
            Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.1,
            body.len()
        )
        .unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).unwrap();
        let (header, data) = raw.split_once("\r\n\r\n").unwrap();
        assert!(header.starts_with(&format!("HTTP/1.0 {status} ")), "{raw}");
        data.into()
    }
    fn get(&self, route: &str) -> Value {
        serde_json::from_str(&self.request(route, "", 200)).unwrap()
    }
}

#[test]
fn desktop() {
    let app = App::build("desktop-app");
    let server = Server::start(&app);
    let page = server.request("GET /", "", 200);
    assert!(page.contains("Quick notes") && page.contains("/api/metrics"));
    let stats = server.get("GET /api/metrics");
    assert_eq!(stats["os"], std::env::consts::OS);
    assert!(stats["hostname"].is_string() && stats["time"].is_number());
    assert_eq!(stats["notes"], 0);
    fs::create_dir(app.0.join("folder")).unwrap();
    fs::write(app.0.join("tea.txt"), "tea").unwrap();
    assert_eq!(
        server.get("GET /api/metrics")["files"],
        stats["files"].as_u64().unwrap() + 1
    );
    server.request("POST /api/notes", r#"{"text":" "}"#, 400);
    let note: Value =
        serde_json::from_str(&server.request("POST /api/notes", r#"{"text":"Tea <&> 🍵"}"#, 201))
            .unwrap();
    assert_eq!(note["text"], "Tea <&> 🍵");
    drop(server);
    let server = Server::start(&app);
    assert_eq!(server.get("GET /api/notes"), json!([note]));
    assert_eq!(server.get("GET /api/metrics")["notes"], 1);
    let route = format!("DELETE /api/notes/{}", note["id"].as_str().unwrap());
    server.request(&route, "", 200);
    server.request(&route, "", 404);
    assert_eq!(server.get("GET /api/notes"), json!([]));
    let file = app.0.join(".blasto-notes.json");
    fs::write(&file, "broken").unwrap();
    server.request("POST /api/notes", r#"{"text":"Tea"}"#, 500);
    assert_eq!(fs::read_to_string(file).unwrap(), "broken");
}
