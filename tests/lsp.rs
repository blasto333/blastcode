//! Exercise the editor protocol over the same pipes an editor uses.
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{channel, Receiver},
    },
    time::Duration,
};

struct Server {
    child: Child,
    messages: Receiver<Value>,
}

impl Server {
    fn start() -> Self {
        Self::start_with(&[])
    }

    fn start_with(env: &[(&str, &std::path::Path)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
        command
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        for (key, value) in env {
            command.env(key, value);
        }
        let mut child = command.spawn().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, messages) = channel();
        std::thread::spawn(move || loop {
            let mut length = None;
            loop {
                let mut line = String::new();
                if stdout.read_line(&mut line).unwrap() == 0 {
                    return;
                }
                if line == "\r\n" {
                    break;
                }
                if let Some(size) = line.strip_prefix("Content-Length:") {
                    length = Some(size.trim().parse::<usize>().unwrap());
                }
            }
            let mut body = vec![0; length.expect("missing Content-Length")];
            stdout.read_exact(&mut body).unwrap();
            sender.send(serde_json::from_slice(&body).unwrap()).unwrap();
        });
        Self { child, messages }
    }

    fn send(&mut self, message: Value) {
        let body = message.to_string();
        let stdin = self.child.stdin.as_mut().unwrap();
        write!(stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        stdin.flush().unwrap();
    }

    fn receive(&self) -> Value {
        let message = self.messages.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(message["jsonrpc"], "2.0");
        message
    }

    fn request(&mut self, id: u32, method: &str, params: Value) -> Value {
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let reply = self.receive();
        assert_eq!(reply["id"], id, "{reply}");
        assert!(reply.get("result").is_some(), "{reply}");
        reply["result"].clone()
    }

    fn diagnostics(&mut self, method: &str, params: Value) -> Value {
        let uri = &params["textDocument"]["uri"];
        self.send(json!({"jsonrpc":"2.0","method":method,"params":params}));
        let message = self.receive();
        assert_eq!(
            message["method"], "textDocument/publishDiagnostics",
            "{message}"
        );
        assert_eq!(message["params"]["uri"], *uri);
        message["params"]["diagnostics"].clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn editor_session_uses_unsaved_buffers() {
    let mut server = Server::start();
    let init = server.request(
        1,
        "initialize",
        json!({"processId":null,"rootUri":null,"capabilities":{}}),
    );
    let caps = &init["capabilities"];
    assert_eq!(caps["hoverProvider"], true);
    assert_eq!(caps["definitionProvider"], true);
    assert!(caps["completionProvider"].is_object());
    let sync = &caps["textDocumentSync"];
    assert_eq!(sync.get("change").unwrap_or(sync), 1);
    server.send(json!({"jsonrpc":"2.0","method":"initialized","params":{}}));

    let uri = "file:///menu.blasto";
    let errors = server.diagnostics(
        "textDocument/didOpen",
        json!({"textDocument":{
            "uri":uri,"languageId":"blasto","version":1,
            "text":"function price(): u32 {\n    return \"tea\";\n}"
        }}),
    );
    assert_eq!(errors[0]["range"]["start"]["line"], 1, "{errors}");
    assert_eq!(errors[0]["severity"], 1);
    let message = errors[0]["message"].as_str().unwrap();
    assert!(
        message.contains("u32") && message.contains("string"),
        "{message}"
    );

    let source = r#"import { basename } from "blasto:path";
function menu(): string {
    return basename("café/menu.txt") ?? "none";
}
function main(): void {
    console.log(menu());
}"#;
    let cleared = server.diagnostics(
        "textDocument/didChange",
        json!({
            "textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":source}]
        }),
    );
    assert_eq!(cleared, json!([]));
    let at = |line: u32, character: u32| json!({"textDocument":{"uri":uri},"position":{ "line":line,"character":character }});
    for (id, character, expected) in [(2, 34, "blasto:path"), (3, 12, "basename")] {
        let completion = server.request(id, "textDocument/completion", at(0, character));
        let items = completion
            .get("items")
            .unwrap_or(&completion)
            .as_array()
            .unwrap();
        if expected == "blasto:path" {
            assert!(items.len() >= 110);
        }
        assert!(
            items.iter().any(|item| item["label"] == expected),
            "missing {expected}"
        );
    }
    let hover = server.request(4, "textDocument/hover", at(2, 14));
    let contents = hover["contents"].to_string();
    assert!(
        contents.contains("basename") && contents.contains("Return the last name in a path."),
        "{contents}"
    );

    let location = server.request(5, "textDocument/definition", at(5, 18));
    let target = location.get(0).unwrap_or(&location);
    assert_eq!(target["uri"], uri, "{location}");
    assert_eq!(target["range"]["start"]["line"], 1);

    let spec = server.diagnostics(
        "textDocument/didOpen",
        json!({"textDocument":{
            "uri":"file:///menu.blastospec","languageId":"blastospec","version":1,
            "text":"{\n  \"name\": }"
        }}),
    );
    assert_eq!(spec[0]["range"]["start"]["line"], 1, "{spec}");
    assert!(!spec[0]["message"].as_str().unwrap().is_empty());
    let update_spec = |version: u32, text: &str| {
        json!({
            "textDocument":{"uri":"file:///menu.blastospec","version":version},
            "contentChanges":[{"text":text}]
        })
    };
    let invalid = server.diagnostics("textDocument/didChange", update_spec(2, "{}"));
    assert_eq!(invalid[0]["source"], "BlastoSpec");
    let valid = server.diagnostics(
        "textDocument/didChange",
        update_spec(3, include_str!("../spec/room.blastospec")),
    );
    assert_eq!(valid, json!([]));
    assert_eq!(server.request(6, "shutdown", Value::Null), Value::Null);
    server.send(json!({"jsonrpc":"2.0","method":"exit"}));
    for _ in 0..500 {
        if let Some(status) = server.child.try_wait().unwrap() {
            assert!(status.success(), "{status}");
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("server did not exit");
}

#[test]
fn editor_handles_local_imports_aliases_and_utf16() {
    let mut server = Server::start();
    server.request(1, "initialize", json!({}));
    let uri = "file:///C:/my%20shop/main.blasto";
    let library = "file:///C:/my%20shop/prices.blasto";
    let open = |uri: &str, text: &str| json!({"textDocument":{"uri":uri,"text":text,"version":1,"languageId":"blasto"}});
    let lib = "/// Price in cents.\nexport function price(): u32 { return 12; }";
    assert_eq!(
        server.diagnostics("textDocument/didOpen", open(library, lib)),
        json!([])
    );
    let text = r#"import { price } from "./prices.blasto";
import { basename as last } from "blasto:path";
/// One order.
interface Order { cents: u32; }
function main(): void {
    console.log("🍎"); console.log(price());
    console.log(last("menu.txt") ?? "none");
}"#;
    assert_eq!(
        server.diagnostics("textDocument/didOpen", open(uri, text)),
        json!([])
    );
    let at = |word: &str| {
        let before = &text[..text.rfind(word).unwrap()];
        json!({"textDocument":{"uri":uri},"position":{"line":before.matches('\n').count(),"character":before.rsplit('\n').next().unwrap().encode_utf16().count()}})
    };
    let location = server.request(2, "textDocument/definition", at("price"));
    assert_eq!(location["uri"], library);
    assert_eq!(location["range"]["start"]["line"], 1);
    for (word, expected) in [
        ("price", "Price in cents."),
        ("Order", "One order."),
        ("last", "basename("),
        ("blasto:path", "Example:"),
    ] {
        let hover = server.request(3, "textDocument/hover", at(word));
        assert!(
            hover["contents"]["value"]
                .as_str()
                .unwrap()
                .contains(expected),
            "{hover}"
        );
    }
    let items = server.request(4, "textDocument/completion", at("last"));
    for label in [
        "last",
        "price",
        "function",
        "Order",
        "Math.max",
        "console.log",
    ] {
        assert!(
            items
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["label"] == label),
            "missing {label}"
        );
    }
    let errors = server.diagnostics(
        "textDocument/didSave",
        json!({"textDocument":{"uri":uri},"text":"function main(): void {\n  const = ;\n}"}),
    );
    assert_eq!(errors[0]["range"]["start"]["line"], 1, "{errors}");
    assert_eq!(
        server.diagnostics("textDocument/didClose", json!({"textDocument":{"uri":uri}})),
        json!([])
    );
}

#[test]
fn editor_resolves_namespaced_helpers() {
    let mut server = Server::start();
    server.request(1, "initialize", json!({}));
    let uri = "file:///cart.blasto";
    let text = concat!(
        "/// Add one.\n",
        "function cart.total(n: u32): u32 { return n + 1; }\n",
        "function cart.tax(n: u32): u32 { return n; }\n",
        "function main(): void { console.log(cart.tax(2)); }\n",
    );
    assert_eq!(
        server.diagnostics(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"text":text,"version":1,"languageId":"blasto"}})
        ),
        json!([])
    );
    let at = |line: u32, word: &str, source_line: &str| json!({"textDocument":{"uri":uri},"position":{"line":line,"character":source_line.find(word).unwrap()}});
    let hover = server.request(
        2,
        "textDocument/hover",
        at(2, "cart", "function cart.tax(n: u32): u32 { return n; }"),
    );
    assert!(
        hover["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("function cart.tax(n: u32): u32"),
        "{hover}"
    );
    let location = server.request(
        3,
        "textDocument/definition",
        at(
            3,
            "tax",
            "function main(): void { console.log(cart.tax(2)); }",
        ),
    );
    assert_eq!(location["range"]["start"]["line"], 2, "{location}");
    let items = server.request(
        4,
        "textDocument/completion",
        at(
            3,
            "tax",
            "function main(): void { console.log(cart.tax(2)); }",
        ),
    );
    for label in ["cart.total", "cart.tax"] {
        assert!(
            items
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["label"] == label),
            "missing {label} in {items}"
        );
    }
}

#[test]
fn editor_resolves_an_enum_name_in_a_variant() {
    let mut server = Server::start();
    server.request(1, "initialize", json!({}));
    let uri = "file:///light.blasto";
    let text = concat!(
        "/// Traffic light.\n",
        "enum Light { Red, Green }\n",
        "function main(): void { console.log(Light.Red); }\n",
    );
    assert_eq!(
        server.diagnostics(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"text":text,"version":1,"languageId":"blasto"}})
        ),
        json!([])
    );
    let at = json!({"textDocument":{"uri":uri},"position":{"line":2,"character":text.lines().nth(2).unwrap().find("Light").unwrap()}});
    let hover = server.request(2, "textDocument/hover", at.clone());
    assert!(
        hover["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("enum Light { Red, Green }"),
        "{hover}"
    );
    let location = server.request(3, "textDocument/definition", at);
    assert_eq!(location["range"]["start"]["line"], 1, "{location}");
}

#[test]
fn editor_resolves_an_imported_enum_name_in_a_variant() {
    let root = std::env::temp_dir().join(format!(
        "blasto-lsp-enum-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let lights = root.join("lights.blasto");
    let main = root.join("main.blasto");
    let library = "/// Traffic light.\nexport enum Light { Red, Green }\n";
    let text = concat!(
        "import { Light } from \"./lights.blasto\";\n",
        "function main(): void { console.log(Light.Red); }\n",
    );
    fs::write(&lights, library).unwrap();
    fs::write(&main, text).unwrap();
    let mut server = Server::start();
    server.request(1, "initialize", json!({}));
    let open = |path: &Path, source: &str| json!({"textDocument":{"uri":file_uri(path),"text":source,"version":1,"languageId":"blasto"}});
    assert_eq!(
        server.diagnostics("textDocument/didOpen", open(&lights, library)),
        json!([])
    );
    assert_eq!(
        server.diagnostics("textDocument/didOpen", open(&main, text)),
        json!([])
    );
    let at = json!({"textDocument":{"uri":file_uri(&main)},"position":{"line":1,"character":text.lines().nth(1).unwrap().find("Light").unwrap()}});
    let hover = server.request(2, "textDocument/hover", at.clone());
    assert!(
        hover["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("enum Light { Red, Green }"),
        "{hover}"
    );
    let location = server.request(3, "textDocument/definition", at);
    assert!(
        location["uri"]
            .as_str()
            .unwrap()
            .ends_with("/lights.blasto"),
        "{location}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn editor_keeps_later_names_after_an_incomplete_declaration() {
    let mut server = Server::start();
    server.request(1, "initialize", json!({}));
    let uri = "file:///shop.blasto";
    let text = concat!(
        "function (\n",
        "/// Price in cents.\n",
        "function price(): u32 { return 12; }\n",
        "function main(): void { console.log(price()); }\n",
    );
    server.diagnostics(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"text":text,"version":1,"languageId":"blasto"}}),
    );
    let items = server.request(
        2,
        "textDocument/completion",
        json!({"textDocument":{"uri":uri},"position":{"line":0,"character":0}}),
    );
    for label in ["price", "main"] {
        assert!(
            items
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["label"] == label),
            "missing {label} in {items}"
        );
    }
    let at = json!({"textDocument":{"uri":uri},"position":{"line":3,"character":text.lines().nth(3).unwrap().find("price").unwrap()}});
    let hover = server.request(3, "textDocument/hover", at.clone());
    assert!(
        hover["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("Price in cents."),
        "{hover}"
    );
    let location = server.request(4, "textDocument/definition", at);
    assert_eq!(location["range"]["start"]["line"], 2, "{location}");
}

fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    if !path.to_string_lossy().starts_with('/') {
        uri.push('/');
    }
    for c in path.to_string_lossy().bytes() {
        match c {
            b'\\' => uri.push('/'),
            b'/' | b'-' | b'.' | b'_' | b'~' | b':' => uri.push(c as char),
            _ if c.is_ascii_alphanumeric() => uri.push(c as char),
            _ => uri.push_str(&format!("%{c:02X}")),
        }
    }
    uri
}

struct PackageApp {
    root: PathBuf,
}

impl PackageApp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto-lsp-pkg-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("app")).unwrap();
        fs::create_dir_all(root.join("cache")).unwrap();
        fs::create_dir_all(root.join("mirror")).unwrap();
        let src = root.join("src");
        fs::create_dir_all(src.join("src")).unwrap();
        fs::write(
            src.join("src/lib.blasto"),
            "export function price(): u32 { return 6; }\n",
        )
        .unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .current_dir(&src)
                .args(args)
                .env("GIT_AUTHOR_NAME", "Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.test")
                .env("GIT_COMMITTER_NAME", "Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.test")
                .output()
                .unwrap();
            assert!(output.status.success(), "{args:?}: {output:?}");
        };
        git(&["init"]);
        git(&["add", "."]);
        git(&["commit", "-m", "package"]);
        git(&["tag", "v1"]);
        let bare = root.join("mirror/acme/prices.git");
        fs::create_dir_all(bare.parent().unwrap()).unwrap();
        let cloned = Command::new("git")
            .args(["clone", "--bare", "--"])
            .arg(&src)
            .arg(&bare)
            .output()
            .unwrap();
        assert!(cloned.status.success(), "{cloned:?}");
        Self { root }
    }

    fn server(&self) -> Server {
        Server::start_with(&[
            ("BLASTO_PKG_CACHE", &self.root.join("cache")),
            ("BLASTO_PKG_MIRROR", &self.root.join("mirror")),
        ])
    }
}

impl Drop for PackageApp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn editor_loads_a_package_imported_by_a_local_dependency() {
    let app = PackageApp::new();
    let main = app.root.join("app/main.blasto");
    let prices = app.root.join("app/prices.blasto");
    fs::write(
        &prices,
        "import { price } from \"pkg:acme/prices@v1\";\nexport function total(): u32 { return price(); }\n",
    )
    .unwrap();
    let text = "import { total } from \"./prices.blasto\";\nfunction main(): void { console.log(total()); }\n";
    fs::write(&main, text).unwrap();
    let mut server = app.server();
    server.request(1, "initialize", json!({}));
    let open = |path: &Path, text: &str| json!({"textDocument":{"uri":file_uri(path),"text":text,"version":1,"languageId":"blasto"}});
    assert_eq!(
        server.diagnostics(
            "textDocument/didOpen",
            open(&prices, &fs::read_to_string(&prices).unwrap())
        ),
        json!([])
    );
    let errors = server.diagnostics("textDocument/didOpen", open(&main, text));
    assert_eq!(errors, json!([]), "{errors}");
}

#[test]
fn editor_keeps_an_unsaved_local_dependency_beside_a_package() {
    let app = PackageApp::new();
    let main = app.root.join("app/main.blasto");
    let prices = app.root.join("app/prices.blasto");
    fs::write(
        &prices,
        "export function total(): u32 { return \"old\"; }\n",
    )
    .unwrap();
    let main_text = "import { price } from \"pkg:acme/prices@v1\";\nimport { total } from \"./prices.blasto\";\nfunction main(): void { console.log(price() + total()); }\n";
    fs::write(&main, main_text).unwrap();
    let mut server = app.server();
    server.request(1, "initialize", json!({}));
    let unsaved = "export function total(): u32 { return 1; }\n";
    assert_eq!(
        server.diagnostics(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":file_uri(&prices),"text":unsaved,"version":1,"languageId":"blasto"}})
        ),
        json!([])
    );
    let errors = server.diagnostics(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":file_uri(&main),"text":main_text,"version":1,"languageId":"blasto"}}),
    );
    assert_eq!(errors, json!([]), "{errors}");
}

#[test]
fn editor_follows_a_package_import() {
    let app = PackageApp::new();
    let main = app.root.join("app/main.blasto");
    let text = "import { price } from \"pkg:acme/prices@v1\";\nfunction main(): void { console.log(price()); }\n";
    fs::write(&main, text).unwrap();
    let mut server = app.server();
    server.request(1, "initialize", json!({}));
    assert_eq!(
        server.diagnostics(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":file_uri(&main),"text":text,"version":1,"languageId":"blasto"}})
        ),
        json!([])
    );
    let at = |line: u32, word: &str| {
        let source = text.lines().nth(line as usize).unwrap();
        json!({"textDocument":{"uri":file_uri(&main)},"position":{"line":line,"character":source.rfind(word).unwrap()}})
    };
    let hover = server.request(2, "textDocument/hover", at(1, "price"));
    assert!(
        hover["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("function price(): u32"),
        "{hover}"
    );
    let location = server.request(3, "textDocument/definition", at(1, "price"));
    assert_eq!(location["range"]["start"]["line"], 0, "{location}");
    assert!(
        location["uri"]
            .as_str()
            .unwrap()
            .ends_with("/src/lib.blasto"),
        "{location}"
    );
    let items = server.request(
        4,
        "textDocument/completion",
        json!({"textDocument":{"uri":file_uri(&main)},"position":{"line":0,"character":9}}),
    );
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["label"] == "price"),
        "{items}"
    );
}
