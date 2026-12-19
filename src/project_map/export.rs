//! Portable file for readers without a CLI. Always derive it from local sources.
//! Never use it as an input to the compiler, cache or model.
use super::{discover, linked, read_source, symbols, LIMIT, MAX_FILE, MAX_PROJECT, SCHEMA};
use crate::backend::Scratch;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub(super) const NAME: &str = "blasto-map.json";
const LARGE: &str = "map exceeds 1 MiB or 512 functions in one file, choose a smaller project";
const PROTECTED: &str = "keep the existing blasto-map.json safe. Move it before using --save";
const STALE: &str = "missing or stale blasto-map.json. Run blasto map with --save to refresh it";

// FNV-1a over bytes in a fixed order. Detect ordinary edits across different
// machines and Rust versions. This checksum does not authenticate a file.
struct Checksum(u64);

impl Checksum {
    fn new() -> Self {
        Self(0xcbf29ce484222325)
    }
    fn update(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
        }
    }
    fn hex(self) -> String {
        format!("{:016x}", self.0)
    }
}

fn encode(mut report: Value) -> Vec<u8> {
    let mut checksum = Checksum::new();
    checksum.update(&serde_json::to_vec(&report).unwrap());
    report["checksum"] = Value::String(checksum.hex());
    let mut bytes = serde_json::to_vec_pretty(&report).unwrap();
    bytes.push(b'\n');
    bytes
}

fn generated(bytes: &[u8]) -> bool {
    let Ok(mut report) = serde_json::from_slice::<Value>(bytes) else {
        return false;
    };
    if report["schema"] != SCHEMA || report["generated_by"] != "blasto map --save" {
        return false;
    }
    report.as_object_mut().unwrap().remove("checksum");
    encode(report) == bytes
}

fn current(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Ok(meta) if meta.is_file() && !linked(&meta) => {}
        _ => return Err(PROTECTED.into()),
    }
    read_source(path).map(Some).map_err(|_| PROTECTED.into())
}

fn save(path: &Path, previous: Option<Vec<u8>>, bytes: &[u8]) -> Result<(), String> {
    let Some(old) = previous else {
        return crate::save::publish(path, bytes)
            .map_err(|_| "cannot create blasto-map.json".into());
    };
    if !generated(&old) {
        return Err(PROTECTED.into());
    }
    let scratch = Scratch::new(path.parent().unwrap()).map_err(|_| PROTECTED)?;
    let staged = scratch.0.join(NAME);
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .create_new(true)
        .write(true)
        .open(&staged)
        .map_err(|_| PROTECTED)?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| PROTECTED)?;
    drop(file);
    if current(path)? != Some(old) {
        return Err(PROTECTED.into());
    }
    fs::rename(staged, path).map_err(|_| PROTECTED.into())
}

pub(super) fn run(root: &Path, check: bool) -> Result<Value, String> {
    let path = root.join(NAME);
    let previous = current(&path)?;
    let paths = discover(root)?;
    let mut source = Checksum::new();
    let mut total = 0;
    let mut budget = MAX_FILE as usize;
    let mut matches = Vec::new();
    for (key, path) in &paths {
        let bytes = read_source(path).map_err(|_| format!("cannot read {key}"))?;
        total += bytes.len();
        if total > MAX_PROJECT {
            return Err(LIMIT.into());
        }
        for part in [key.as_bytes(), &bytes] {
            source.update(&(part.len() as u64).to_le_bytes());
            source.update(part);
        }
        let data = std::str::from_utf8(&bytes)
            .map_err(|_| 1usize)
            .and_then(symbols::parse)
            .map_err(|line| format!("cannot export incomplete map. Check {key} at line {line}"))?;
        if data.functions.len() > 512 {
            return Err(LARGE.into());
        }
        let mut add = |item: Value| -> Result<(), String> {
            let size = serde_json::to_vec(&item).unwrap().len();
            budget = budget.checked_sub(size).ok_or(LARGE)?;
            matches.push(item);
            Ok(())
        };
        for record in &data.records {
            let fields: Vec<_> = record
                .fields
                .iter()
                .map(|(k, v)| json!({"name": k, "type": v}))
                .collect();
            add(
                json!({"kind":"record","file":key,"line":record.line,"name":record.name,"fields":fields}),
            )?;
        }
        for f in &data.functions {
            add(
                json!({"kind":"function","file":key,"line":f.line,"name":f.name,
                "signature":f.signature,"related":data.related(&f.name)}),
            )?;
        }
    }
    let mut map = json!({"schema": SCHEMA, "generated_by":"blasto map --save", "ok":true,
        "files":paths.len(), "revision":source.hex(), "skipped":[]});
    map["matches"] = Value::Array(matches);
    let bytes = encode(map);
    if bytes.len() > MAX_FILE as usize {
        return Err(LARGE.into());
    }
    if previous.as_deref() != Some(bytes.as_slice()) {
        if check {
            return Err(STALE.into());
        }
        save(&path, previous, &bytes)?;
    }
    Ok(json!({"schema":SCHEMA,"ok":true, "files":paths.len(), "export":NAME, "checked":check}))
}
