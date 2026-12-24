//! Native builds need the Cargo packages used by the apps. All runtime traffic
//! stays on loopback. Use CARGO_NET_OFFLINE=true with a populated Cargo cache.
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct App(PathBuf);

impl App {
    fn build(name: &str, entry: &str) -> Self {
        let app = Self(std::env::temp_dir().join(format!("blasto-{name}-{}", std::process::id())));
        fs::create_dir(&app.0).unwrap();
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("examples/apps")
            .join(name)
            .join(entry);
        for action in ["check", "test", "build"] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
            command.current_dir(&app.0).arg(action).arg(&source);
            if action == "build" {
                command.arg("--emit=bin").arg("-o").arg(app.binary());
            }
            let result = command.output().unwrap();
            assert!(result.status.success(), "{name} {action}: {result:?}");
        }
        app
    }

    fn binary(&self) -> PathBuf {
        self.0.join(format!("app{}", std::env::consts::EXE_SUFFIX))
    }

    fn command(&self) -> Command {
        let mut command = Command::new(self.binary());
        command
            .current_dir(&self.0)
            .env("PORT", "0")
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .env("NO_PROXY", "");
        command
    }

    fn serve(&self, args: &[&str]) -> Server {
        let child = self
            .command()
            .args(args)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut server = Server(child, String::new());
        let mut line = String::new();
        BufReader::new(server.0.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        server.1 = line
            .trim()
            .strip_prefix("Listening on http://127.0.0.1:")
            .expect(&line)
            .to_owned();
        server
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Server(Child, String);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Server {
    fn request(&self, path: &str, body: Value) -> String {
        let mut socket = TcpStream::connect(format!("127.0.0.1:{}", self.1)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let (method, body) = if body.is_null() {
            ("GET", String::new())
        } else {
            ("POST", body.to_string())
        };
        write!(socket, "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", self.1, body.len()).unwrap();
        let mut result = String::new();
        socket.read_to_string(&mut result).unwrap();
        let (headers, text) = result.split_once("\r\n\r\n").unwrap();
        assert!(headers.contains(" 200 "), "{headers}");
        let mime = if path == "/" {
            "text/html"
        } else {
            "application/json"
        };
        assert!(headers.contains(mime), "{headers}");
        text.into()
    }

    fn json(&self, path: &str, body: Value) -> Value {
        serde_json::from_str(&self.request(path, body)).unwrap()
    }
}

#[test]
fn chat_keeps_rooms_separate_and_only_history_survives_restart() {
    let app = App::build("realtime-chat", "src/main.blasto");
    let server = app.serve(&[]);
    assert!(server.request("/", Value::Null).contains("/feed?room="));
    assert_eq!(server.json("/health", Value::Null), json!({"ok":true}));
    let session = server.json("/join", json!({"name":"Ada"}));
    assert!(session["token"].as_str().is_some_and(|s| !s.is_empty()));
    let post = json!({"room":"music","token":session["token"],"text":"<Tea> & 🎸"});
    assert_eq!(server.json("/send", post.clone()), json!({"ok":true}));
    assert_eq!(server.json("/feed?room=lobby", Value::Null), json!([]));
    let rows = server.json("/feed?room=music", Value::Null);
    assert_eq!(rows[0]["text"], post["text"]);
    assert_eq!(rows[0]["name"], "Ada");
    assert!(rows[0]["sent"].as_str().unwrap().ends_with('Z'));
    drop(server);
    let server = app.serve(&[]);
    assert_eq!(server.json("/feed?room=music", Value::Null), rows);
    assert!(server.json("/send", post)["error"].is_string());
}

#[test]
fn weather_formats_sample_and_reads_a_fresh_cache_from_disk() {
    let app = App::build("weather-app", "main.blasto");
    let output = app
        .command()
        .args(["--sample", "--units", "f"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().contains("68°F"));
    let server = app.serve(&["--sample", "--web", "--port", "0"]);
    assert!(server.request("/", Value::Null).contains("Sample"));
    let mut reading = server.json("/api/weather?city=Lisbon", Value::Null);
    assert_eq!(reading["city"], "Lisbon, Portugal");
    assert_eq!(reading["celsius"].as_f64(), Some(20.0));
    assert_eq!(reading["humidity"].as_f64(), Some(62.0));
    reading["city"] = json!("Cache Town");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let cache = json!({"query":"Cache Town","saved":now,"reading":reading});
    fs::write(app.0.join(".weather-cache.json"), cache.to_string()).unwrap();
    let output = app
        .command()
        .args(["Cache Town", "--units", "c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("Cache Town 20°C"));
}
