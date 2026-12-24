//! Exercise the editor protocol over the same pipes an editor uses.
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{channel, Receiver},
    time::Duration,
};

struct Server {
    child: Child,
    messages: Receiver<Value>,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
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
