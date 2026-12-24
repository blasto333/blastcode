//! Common data rules for specs, proposals and measurements.
use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Read;

pub(super) type Result<T> = std::result::Result<T, String>;

pub(super) const LIMIT: u64 = 64 * 1024;
const FILE_ERROR: &str =
    "Use a regular UTF-8 JSON file up to 64 KiB with unique keys and unsigned integers.";

pub(super) fn require(test: bool, msg: impl Into<String>) -> Result<()> {
    if test {
        Ok(())
    } else {
        Err(msg.into())
    }
}

// Visit every object before conversion to Value can discard duplicate keys.
// serde_json sends negative integers to visit_i64 and decimals, exponents
// and -0 to visit_f64. Leaving both unimplemented rejects those spellings.
pub(super) struct Input(pub(super) Value);
struct InputVisitor;

impl<'de> Deserialize<'de> for Input {
    fn deserialize<D: Deserializer<'de>>(de: D) -> std::result::Result<Self, D::Error> {
        de.deserialize_any(InputVisitor)
    }
}

impl<'de> Visitor<'de> for InputVisitor {
    type Value = Input;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(FILE_ERROR)
    }

    fn visit_unit<E>(self) -> std::result::Result<Input, E> {
        Ok(Input(Value::Null))
    }

    fn visit_bool<E>(self, value: bool) -> std::result::Result<Input, E> {
        Ok(Input(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> std::result::Result<Input, E> {
        Ok(Input(value.into()))
    }

    fn visit_str<E>(self, value: &str) -> std::result::Result<Input, E> {
        Ok(Input(value.into()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> std::result::Result<Input, A::Error> {
        let mut values = Vec::new();
        while let Some(Input(value)) = seq.next_element()? {
            values.push(value);
        }
        Ok(Input(Value::Array(values)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Input, A::Error> {
        let mut fields = Map::new();
        while let Some((name, Input(value))) = map.next_entry()? {
            if fields.insert(name, value).is_some() {
                return Err(A::Error::custom(FILE_ERROR));
            }
        }
        Ok(Input(Value::Object(fields)))
    }
}

#[cfg(unix)]
pub(super) type Identity = (u64, u64);
#[cfg(not(any(unix, windows)))]
pub(super) type Identity = std::path::PathBuf;
#[cfg(windows)]
pub(super) type Identity = fs::File;

fn regular(info: &fs::Metadata) -> bool {
    info.is_file() && !crate::modules::linked(info) && info.len() <= LIMIT
}

pub(super) fn read_spec(path: &str, candidate: Option<&Identity>) -> Result<(Value, Identity)> {
    let before = fs::symlink_metadata(path).map_err(|_| FILE_ERROR)?;
    require(regular(&before), FILE_ERROR)?;
    let mut options = fs::OpenOptions::new();
    options.read(true);
    // Also guard against a link or FIFO substituted between inspection and open.
    #[cfg(unix)]
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    #[cfg(all(target_os = "linux", any(target_arch = "x86", target_arch = "x86_64")))]
    options.custom_flags(0x20000 | 0x800); // O_NOFOLLOW | O_NONBLOCK
    #[cfg(all(target_os = "linux", any(target_arch = "arm", target_arch = "aarch64")))]
    options.custom_flags(0x8000 | 0x800);
    #[cfg(target_os = "macos")]
    options.custom_flags(0x100 | 0x4);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
                                          // Stable Rust 1.88 has no Windows file ID API. Keep the original
                                          // candidate handle open and deny read sharing on the baseline.
                                          // This also catches hard links without reopening either path.
        if candidate.is_some() {
            options.share_mode(0);
        }
    }
    let file = options.open(path).map_err(|_| {
        if cfg!(windows) && candidate.is_some() {
            "Use a separate, readable baseline file and close any other readers."
        } else {
            FILE_ERROR
        }
    })?;
    let opened = file.metadata().map_err(|_| FILE_ERROR)?;
    require(regular(&opened), FILE_ERROR)?;
    #[cfg(unix)]
    let identity = {
        let key = (opened.dev(), opened.ino());
        require(key == (before.dev(), before.ino()), FILE_ERROR)?;
        key
    };
    #[cfg(not(any(unix, windows)))]
    let identity = fs::canonicalize(path).map_err(|_| FILE_ERROR)?;
    #[cfg(not(windows))]
    require(
        candidate != Some(&identity),
        "Read the baseline from an independent file.",
    )?;

    let mut bytes = Vec::new();
    (&file)
        .take(opened.len() + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| FILE_ERROR)?;
    require(bytes.len() as u64 == opened.len(), FILE_ERROR)?;
    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let Input(value) = serde_json::from_slice(json).map_err(|_| FILE_ERROR)?;
    #[cfg(windows)]
    let identity = file;
    Ok((value, identity))
}

pub(super) fn read_json(path: &str) -> Result<Value> {
    read_spec(path, None).map(|(value, _)| value)
}

pub(super) fn exact(value: &Value, keys: &[&str], label: &str) -> Result<()> {
    require(
        value.as_object().is_some_and(|fields| {
            fields.len() == keys.len() && keys.iter().all(|key| fields.contains_key(*key))
        }),
        format!("Check fields in {label}."),
    )
}

// Rust strings exclude surrogate code points. Reject Unicode controls (Cc),
// format characters (Cf) and both Unicode line and paragraph separators.
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c as u32,
            0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x890..=0x891 | 0x8e2
            | 0x180e | 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x2064
            | 0x2066..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0x110bd | 0x110cd
            | 0x13430..=0x1343f | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a
            | 0xe0001 | 0xe0020..=0xe007f)
}

pub(super) fn line(value: &Value) -> bool {
    value.as_str().is_some_and(|text| {
        !text.trim().is_empty() && text.encode_utf16().count() <= 240 && !text.chars().any(hidden)
    })
}

fn identifier(s: &str, operation: bool) -> bool {
    s.len() <= if operation { 64 } else { 48 }
        && s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && s.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'-' | b'_')
                || (operation && b == b'.')
        })
}

pub(super) fn id(s: &str) -> bool {
    identifier(s, false)
}

fn whole(value: &Value, min: u64, max: u64, label: &str) -> Result<u64> {
    value
        .as_u64()
        .filter(|v| (min..=max).contains(v))
        .ok_or_else(|| format!("{label} needs a whole number from {min} to {max}."))
}

pub(super) fn number(value: &Value, bound: &Value, label: &str) -> Result<()> {
    let (Some(min), Some(max)) = (bound["min"].as_u64(), bound["max"].as_u64()) else {
        return Err("Check fields in range.".into());
    };
    whole(value, min, max, label)?;
    Ok(())
}

pub(super) fn bound(range: &Value, version: u64, output: bool) -> Result<()> {
    let keys: &[&str] = match (version, output) {
        (1, _) => &["min", "max"],
        (3, true) => &["min", "max", "unit", "allowMissing"],
        _ => &["min", "max", "unit"],
    };
    exact(range, keys, "range")?;
    if version >= 2 {
        require(range["unit"].as_str().is_some_and(id), "Check unit ID.")?;
    }
    if output && version == 3 {
        require(
            range["allowMissing"].is_boolean(),
            "Set allowMissing to true or false.",
        )?;
    }
    let min = whole(&range["min"], 0, u32::MAX.into(), "Minimum")?;
    whole(&range["max"], min, u32::MAX.into(), "Maximum")?;
    Ok(())
}

pub(super) fn header(value: &Value, versions: &[u64]) -> Result<()> {
    require(
        value["version"]
            .as_u64()
            .is_some_and(|v| versions.contains(&v))
            && value["operation"]
                .as_str()
                .is_some_and(|s| identifier(s, true)),
        "Check spec version and operation ID.",
    )?;
    whole(&value["revision"], 1, u32::MAX.into(), "Revision")?;
    Ok(())
}

// Call after validation has checked every example and ruled out duplicate IDs.
pub(super) fn cases(spec: &Value) -> BTreeMap<&str, &Value> {
    spec["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_str().unwrap(), row))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::Scratch;
    use serde_json::json;

    #[test]
    fn reject_duplicate_keys_and_alternate_integer_spellings_before_validation() {
        for raw in [
            r#"[{"id":1,"\u0069d":1}]"#,
            r#"{"row":{"n":1,"n":2}}"#,
            r#"{"amount":-0}"#,
            "-1",
            "2e0",
            "2.0",
            "400.00000000000001",
        ] {
            assert!(serde_json::from_str::<Input>(raw).is_err(), "{raw}");
        }
        let raw = r#"[{"n":0},{"n":4294967295},{"text":"-0, \"n\": 2e0"}]"#;
        assert!(serde_json::from_str::<Input>(raw).is_ok());
    }

    #[test]
    fn read_only_bounded_utf8_regular_files() {
        let dir = Scratch::new(&std::env::temp_dir()).unwrap();
        let file = dir.0.join("spec.json");
        let name = file.to_str().unwrap();
        assert!(read_json(dir.0.to_str().unwrap()).is_err());
        let mut bytes = b"\xef\xbb\xbf{}".to_vec();
        bytes.resize(LIMIT as usize, b' ');
        fs::write(name, &bytes).unwrap();
        assert_eq!(read_json(name).unwrap(), json!({}));
        bytes.push(b' ');
        fs::write(name, bytes).unwrap();
        assert_eq!(read_json(name).unwrap_err(), FILE_ERROR);
        fs::write(name, b"\"\xff\"").unwrap();
        assert_eq!(read_json(name).unwrap_err(), FILE_ERROR);
    }

    #[cfg(unix)]
    #[test]
    fn baseline_must_be_a_different_file_even_with_another_name() {
        let dir = Scratch::new(&std::env::temp_dir()).unwrap();
        let file = dir.0.join("spec.json");
        let link = dir.0.join("link.json");
        let alias = dir.0.join("alias.json");
        let copy = dir.0.join("copy.json");
        fs::write(&file, "{}").unwrap();
        fs::write(&copy, "{}").unwrap();
        fs::hard_link(&file, &alias).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(read_json(link.to_str().unwrap()).is_err());
        let (_, key) = read_spec(file.to_str().unwrap(), None).unwrap();
        assert!(read_spec(alias.to_str().unwrap(), Some(&key)).is_err());
        assert!(read_spec(copy.to_str().unwrap(), Some(&key)).is_ok());
    }

    #[test]
    fn short_lines_count_utf16_units_and_exclude_formatting_controls() {
        assert!(line(&json!("🍊".repeat(120))));
        assert!(!line(&json!("🍊".repeat(121))));
        for text in ["  ", "a\u{85}", "a\u{2029}", "a\u{202e}", "a\u{e0020}"] {
            assert!(!line(&json!(text)));
        }
    }

    #[test]
    fn check_header_and_versioned_limits() {
        let spec = json!({"version":3, "operation":"store.price", "revision":1});
        assert!(header(&spec, &[1, 2, 3]).is_ok());
        assert!(header(&spec, &[4]).is_err());
        assert!(!id("store.price"));
        assert!(!id(&"a".repeat(49)));
        let output = json!({"min":0, "max":u32::MAX, "unit":"cents", "allowMissing":true});
        assert!(bound(&output, 3, true).is_ok());
        assert!(bound(&output, 3, false).is_err());
        assert!(bound(&output, 4, true).is_err());
        assert!(bound(&json!({"min":1,"max":0}), 1, false).is_err());
        assert!(bound(&json!({"min":0,"max":4294967296_u64}), 1, false).is_err());
        assert!(number(&json!(true), &output, "price").is_err());
    }
}
