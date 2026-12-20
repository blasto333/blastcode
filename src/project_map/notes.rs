//! Optional, user-written context. File names in the JSON are only lookup keys.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Read;
use std::marker::PhantomData;
use std::path::Path;

const FILE: &str = "blasto.context.json";
const LIMIT: u64 = 64 * 1024;
const MAX_ITEMS: usize = 32;
const READ_ERROR: &str = "cannot read blasto.context.json in the project root";
const INVALID: &str = "invalid blasto.context.json: use unique keys, short single-line strings and only rules, tables, dependencies or classes";

fn short(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 256 && !text.chars().any(char::is_control)
}

// A regular map would silently replace duplicate keys before validation.
#[derive(Serialize)]
struct Object<T>(BTreeMap<String, T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Keys<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Keys<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("an object with unique keys")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
                let mut map = BTreeMap::new();
                while let Some(key) = entries.next_key::<String>()? {
                    if !short(&key) || map.insert(key, entries.next_value()?).is_some() {
                        return Err(A::Error::custom(INVALID));
                    }
                }
                Ok(Object(map))
            }
        }
        deserializer.deserialize_map(Keys(PhantomData))
    }
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum Field {
    List(Vec<String>),
    Tables(Object<Vec<String>>),
}

type Entry = Object<Field>;
type NotesByFile = Object<Object<Entry>>;

fn valid_list(items: &[String]) -> bool {
    items.len() <= MAX_ITEMS && items.iter().all(|s| short(s))
}

fn valid(entry: &Entry) -> bool {
    entry
        .0
        .iter()
        .all(|(key, field)| match (key.as_str(), field) {
            ("rules" | "dependencies" | "classes", Field::List(items)) => valid_list(items),
            ("tables", Field::Tables(tables)) => {
                tables.0.len() <= MAX_ITEMS && tables.0.values().all(|items| valid_list(items))
            }
            _ => false,
        })
}

fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true; // FILE_ATTRIBUTE_REPARSE_POINT, including junctions.
        }
    }
    meta.file_type().is_symlink()
}

fn read(root: &Path) -> Result<Vec<u8>, String> {
    let dir = root.symlink_metadata().map_err(|_| READ_ERROR)?;
    let path = root.join(FILE);
    if !dir.is_dir() || linked(&dir) {
        return Err(READ_ERROR.into());
    }
    let before = path.symlink_metadata().map_err(|_| READ_ERROR)?;
    if !before.is_file() || linked(&before) {
        return Err("blasto.context.json must be a regular file without links".into());
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let input = options.open(path).map_err(|_| READ_ERROR)?;
    let opened = input.metadata().map_err(|_| READ_ERROR)?;
    if !opened.is_file() || linked(&opened) {
        return Err(READ_ERROR.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // Reject a different file substituted between inspection and open.
        if (before.dev(), before.ino()) != (opened.dev(), opened.ino()) {
            return Err(READ_ERROR.into());
        }
    }
    let mut bytes = Vec::new();
    input
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| READ_ERROR)?;
    if bytes.len() as u64 > LIMIT {
        return Err("limit blasto.context.json to 64 KiB".into());
    }
    Ok(bytes)
}

pub(super) fn lookup(root: &Path, file: &str, name: &str) -> Result<Value, String> {
    // Never forward parser diagnostics. Even an error in another entry can
    // contain user-provided names or values.
    let notes: NotesByFile = serde_json::from_slice(&read(root)?).map_err(|_| INVALID)?;
    if !notes
        .0
        .values()
        .all(|functions| functions.0.values().all(valid))
    {
        return Err(INVALID.into());
    }
    match notes
        .0
        .get(file)
        .and_then(|functions| functions.0.get(name))
    {
        Some(entry) => serde_json::to_value(entry).map_err(|_| INVALID.into()),
        None => Ok(serde_json::json!({})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::Scratch;
    use serde_json::json;

    #[test]
    fn select_one_function_without_loading_paths_from_notes() {
        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        let expected = json!({
            "rules": ["Keep empty names blank."], "tables": {"items": ["name", "bought"]},
            "dependencies": ["JSON.stringify"], "classes": ["ShopItem"]
        });
        let notes = json!({"list.blasto": {"grocery": expected, "other": {"classes": []}},
                           "shop/list.blasto": {"grocery": {"rules": ["Separate"]}}});
        fs::write(root.0.join(FILE), notes.to_string()).unwrap();
        assert_eq!(lookup(&root.0, "list.blasto", "grocery").unwrap(), expected);
        assert_eq!(
            lookup(&root.0, "list.blasto", "other").unwrap(),
            json!({"classes":[]})
        );
        assert_eq!(
            lookup(&root.0, "list.blasto", "missing").unwrap(),
            json!({})
        );
        assert_eq!(lookup(&root.0, "missing", "grocery").unwrap(), json!({}));
    }

    #[test]
    fn reject_invalid_or_ambiguous_entries_without_echoing_data() {
        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        for input in [
            r#"{"private":{},"private":{}}"#,
            r#"{"private":{"f":{},"f":{}}}"#,
            r#"{"private":{"f":{"rules":[],"rules":[]}}}"#,
            r#"{"private":{"f":{"tables":{"a":[],"\u0061":[]}}}}"#,
            r#"{"private":{"f":{"tables":[]}}}"#,
            r#"{"private":{"f":{"classes":null}}}"#,
            r#"{"private":{"f":{"rules":["line\nbreak"]}}}"#,
            r#"{"private":{"f":{"unknown":"private"}}}"#,
            r#"{"private":{"f":{"dependencies":[42]}}}"#,
        ] {
            fs::write(root.0.join(FILE), input).unwrap();
            assert_eq!(lookup(&root.0, "other", "f").unwrap_err(), INVALID);
        }
    }

    #[test]
    fn enforce_text_list_and_file_limits() {
        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        let path = root.0.join(FILE);
        for rules in [vec!["a".to_owned(); MAX_ITEMS + 1], vec!["a".repeat(257)]] {
            fs::write(&path, json!({"a":{"f":{"rules":rules}}}).to_string()).unwrap();
            assert!(lookup(&root.0, "a", "f").is_err());
        }
        let mut bytes = b"{}".to_vec();
        bytes.resize(LIMIT as usize, b' ');
        fs::write(&path, &bytes).unwrap();
        assert_eq!(lookup(&root.0, "a", "f").unwrap(), json!({}));
        bytes.push(b' ');
        fs::write(&path, &bytes).unwrap();
        assert!(lookup(&root.0, "a", "f").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn never_follow_a_notes_symlink() {
        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        let other = root.0.join("other");
        fs::write(&other, "{}").unwrap();
        std::os::unix::fs::symlink(other, root.0.join(FILE)).unwrap();
        assert!(lookup(&root.0, "a", "f").is_err());
    }
}
