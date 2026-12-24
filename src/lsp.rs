//! A synchronous stdio server. Only the framing writer owns stdout.
mod symbols;

use crate::{frontend, modules, spec};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn read_frame(reader: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut length = None;
    let mut header = String::new();
    loop {
        header.clear();
        if reader.read_line(&mut header)? == 0 {
            return Ok(None);
        }
        if header == "\r\n" || header == "\n" {
            break;
        }
        if let Some((key, value)) = header.split_once(':') {
            if key.eq_ignore_ascii_case("Content-Length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let size = length
        .filter(|n| *n <= 32 * 1024 * 1024)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid Content-Length"))?;
    let mut body = vec![0; size];
    reader.read_exact(&mut body)?;
    Ok(Some(body))
}

fn send(out: &mut impl Write, message: Value) -> io::Result<()> {
    let body = message.to_string();
    write!(out, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    out.flush()
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn file_path(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file://")?;
    let raw = raw
        .strip_prefix("localhost/")
        .or_else(|| raw.strip_prefix('/'))?;
    let mut bytes = Vec::new();
    #[cfg(not(windows))]
    bytes.push(b'/');
    let mut chars = raw.bytes();
    while let Some(c) = chars.next() {
        bytes.push(if c == b'%' {
            let hex = [chars.next()?, chars.next()?];
            u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?
        } else {
            c
        });
    }
    let path = PathBuf::from(String::from_utf8(bytes).ok()?);
    path.is_absolute().then_some(path)
}

fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    #[cfg(windows)]
    uri.push('/');
    for c in path.to_string_lossy().bytes() {
        match c {
            #[cfg(windows)]
            b'\\' => uri.push('/'),
            b'/' | b'-' | b'.' | b'_' | b'~' | b':' => uri.push(c as char),
            _ if c.is_ascii_alphanumeric() => uri.push(c as char),
            _ => uri.push_str(&format!("%{c:02X}")),
        }
    }
    uri
}

fn same_open_path(left: &Path, right: &Path) -> bool {
    let mut left = left.iter();
    let mut right = right.iter();
    loop {
        match (left.next(), right.next()) {
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => {}
            (None, None) => return true,
            _ => return false,
        }
    }
}

fn open_document<'a>(
    documents: &'a HashMap<String, String>,
    candidate: &Path,
) -> Option<&'a String> {
    if let Some(text) = documents.get(&file_uri(candidate)) {
        return Some(text);
    }
    documents.iter().find_map(|(uri, text)| {
        let path = file_path(uri)?;
        same_open_path(&path, candidate).then_some(text)
    })
}

fn line_at(source: &str, line: usize) -> Option<(usize, &str)> {
    let start = if line == 0 {
        0
    } else {
        source.match_indices('\n').nth(line - 1)?.0 + 1
    };
    Some((start, source[start..].split(['\r', '\n']).next()?))
}

fn offset(source: &str, pos: &Value) -> Option<usize> {
    let (start, line) = line_at(source, pos["line"].as_u64()? as usize)?;
    let mut units = pos["character"].as_u64()? as usize;
    for (i, c) in line.char_indices() {
        if units < c.len_utf16() {
            return Some(start + i);
        }
        units -= c.len_utf16();
    }
    Some(start + line.len())
}

fn range(source: &str, start: usize, end: usize) -> Value {
    let position = |i| {
        let prefix = &source[..i];
        let line = prefix.bytes().filter(|b| *b == b'\n').count();
        let character = prefix.rsplit('\n').next().unwrap().encode_utf16().count();
        json!({"line":line,"character":character})
    };
    json!({"start":position(start),"end":position(end)})
}

fn diagnostics(uri: &str, source: &str, documents: &HashMap<String, String>) -> Vec<Value> {
    let is_spec = uri.ends_with(".blastospec");
    let (line, col, message) = if is_spec {
        match spec::check_buffer(source) {
            Ok(()) => return vec![],
            Err(e) => e,
        }
    } else {
        let path = file_path(uri).unwrap_or_default();
        let root = path.parent().unwrap_or(Path::new(""));
        let project = modules::Project::load_open(&path, source.to_owned(), |candidate| {
            if let Some(text) = open_document(documents, candidate) {
                return Ok(text.clone());
            }
            let relative = candidate
                .strip_prefix(root)
                .map_err(|_| crate::backend::Failure::io("invalid module path"))?;
            // read_module requires a canonical root. Windows canonicalize adds a
            // \\?\ prefix, so the URI path cannot be passed through unchanged.
            let disk_root = root.canonicalize().unwrap_or_else(|_| root.to_owned());
            modules::read_module(&disk_root, relative).map_err(|e| {
                crate::backend::Failure::new(
                    "import",
                    format!("cannot load {}: {e}", relative.display()),
                )
            })
        });
        match project {
            Err(e) => (
                e.line().unwrap_or(1),
                e.column().unwrap_or(1),
                e.message().to_owned(),
            ),
            Ok(project) => {
                // Map mode checks both entry points and standalone exported libraries.
                let error = frontend::translate_map(&project).err();
                if error
                    .as_ref()
                    .is_none_or(|e| matches!(e.hint, crate::error_help::Hint::Main))
                {
                    if let Some(diagnostic) = symbols::literal_mismatch(source) {
                        return vec![diagnostic];
                    }
                }
                let Some(e) = error else { return vec![] };
                let unit = project
                    .files
                    .iter()
                    .rev()
                    .find(|u| u.line <= e.line)
                    .unwrap();
                if unit.path != path {
                    (
                        1,
                        1,
                        format!(
                            "{}:{}: {}",
                            unit.path.display(),
                            e.line - unit.line + 1,
                            e.message
                        ),
                    )
                } else {
                    (e.line, e.column, e.message)
                }
            }
        }
    };
    let (base, text) = line_at(source, line.saturating_sub(1)).unwrap_or((source.len(), ""));
    let index = col.saturating_sub(1);
    // serde_json counts bytes. The frontend counts Unicode scalars.
    let i = if is_spec {
        let mut i = index.min(text.len());
        while !text.is_char_boundary(i) {
            i -= 1;
        }
        i
    } else {
        text.char_indices().nth(index).map_or(text.len(), |p| p.0)
    };
    let end = i + text[i..].chars().next().map_or(0, char::len_utf8);
    vec![json!({"range":range(source,base+i,base+end),"severity":1,
        "source":if is_spec {"BlastoSpec"} else {"Blasto"},"message":message})]
}

#[derive(Default)]
struct Server {
    documents: HashMap<String, String>,
    initialized: bool,
    shutdown: bool,
}

impl Server {
    fn sync(&mut self, method: &str, params: &Value) -> Option<Value> {
        let doc = &params["textDocument"];
        let uri = doc["uri"].as_str()?;
        match method {
            "textDocument/didOpen" => {
                self.documents
                    .insert(uri.into(), doc["text"].as_str()?.into());
            }
            "textDocument/didChange" => {
                let change = params["contentChanges"].as_array()?.last()?;
                *self.documents.get_mut(uri)? = change["text"].as_str()?.into();
            }
            "textDocument/didSave" => {
                if let Some(text) = params["text"].as_str() {
                    self.documents.insert(uri.into(), text.into());
                }
            }
            "textDocument/didClose" => {
                self.documents.remove(uri);
            }
            _ => return None,
        }
        let items = self
            .documents
            .get(uri)
            .map(|s| diagnostics(uri, s, &self.documents))
            .unwrap_or_default();
        Some(
            json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":items}}),
        )
    }

    fn handle(&mut self, msg: Value) -> Option<Value> {
        let id = &msg["id"];
        let params = &msg["params"];
        let method = msg["method"].as_str().unwrap_or_default();
        if msg["jsonrpc"] != "2.0" || method.is_empty() {
            return Some(error(id, -32600, "Invalid request"));
        }
        if msg.get("id").is_none() {
            if !self.initialized || self.shutdown || method == "initialized" {
                return None;
            }
            return self.sync(method, params);
        }
        let result = match method {
            "initialize" if !self.initialized => {
                self.initialized = true;
                json!({"capabilities":{
                    "textDocumentSync":{"openClose":true,"change":1,"save":{"includeText":true}},
                    "hoverProvider":true,"definitionProvider":true,
                    "completionProvider":{"triggerCharacters":[":","\"","{",","]}
                }})
            }
            _ if !self.initialized => return Some(error(id, -32002, "Server not initialized")),
            _ if self.shutdown || method == "initialize" => {
                return Some(error(id, -32600, "Invalid request"))
            }
            "shutdown" => {
                self.shutdown = true;
                Value::Null
            }
            "textDocument/completion" | "textDocument/hover" | "textDocument/definition" => {
                let Some(uri) = params["textDocument"]["uri"].as_str() else {
                    return Some(error(id, -32602, "Missing document URI"));
                };
                let Some(text) = self.documents.get(uri) else {
                    return Some(error(id, -32602, "Document is not open"));
                };
                let Some(at) = offset(text, &params["position"]) else {
                    return Some(error(id, -32602, "Invalid position"));
                };
                if uri.ends_with(".blastospec") {
                    Value::Null
                } else {
                    symbols::request(method, uri, text, at, &self.documents)
                }
            }
            _ => return Some(error(id, -32601, "Method not found")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}

pub(crate) fn run() -> io::Result<ExitCode> {
    let mut server = Server::default();
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    while let Some(body) = read_frame(&mut input)? {
        let Ok(msg) = serde_json::from_slice::<Value>(&body) else {
            send(&mut out, error(&Value::Null, -32700, "Parse error"))?;
            continue;
        };
        if msg["method"] == "exit" {
            return Ok(if server.shutdown {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        if let Some(reply) = server.handle(msg) {
            send(&mut out, reply)?;
        }
    }
    Ok(ExitCode::FAILURE)
}
