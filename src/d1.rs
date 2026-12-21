//! Local D1 storage for small, immutable JSON documents.
use crate::{testing, Scratch};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::{env, fmt, fs};

const HELP: &str = "\
Save and read JSON with a local Cloudflare D1 database on Linux or macOS.

  blasto d1 migrate <db> --local
  blasto d1 push <db> <key> --local < posts.json
  blasto d1 pull <db> <key> --local > copy.json

Add --persist-to <directory> after --local to change the default .wrangler/state.
Choose a trusted local directory. The database name doubles as its local ID.
Use 1 to 64 letters (A-Z or a-z), digits, - or _ for each name and key.
Start with a letter or digit. Install Wrangler 4 on PATH before running these commands.

Run migrate first. Push accepts one UTF-8 JSON array of flat objects up to 32 KiB,
with each field named once. Repeating the same push is safe. Use a new key for
changed content. No project config, login or remote database is used.";
const LIMIT: usize = 32 * 1024;
const INVALID: &str = "use a UTF-8 JSON array of flat objects up to 32 KiB with unique field names";
const FAILED: &str =
    "local D1 failed. Check Wrangler 4 on PATH, the state directory and whether you ran migrate";
const BAD_REPLY: &str = "unexpected response from local D1";
const TABLE: &str = "blasto_documents(key TEXT PRIMARY KEY NOT NULL, body TEXT NOT NULL)";

#[derive(Debug, PartialEq)]
enum Action<'a> {
    Migrate,
    Push(&'a str),
    Pull(&'a str),
}

fn arguments<'a>(args: &[&'a str]) -> Result<(Action<'a>, &'a str, &'a str), &'static str> {
    let (args, state) = match args {
        [rest @ .., "--local", "--persist-to", dir]
            if !dir.is_empty() && !dir.starts_with('-') && !dir.contains(char::is_control) =>
        {
            (rest, *dir)
        }
        [rest @ .., "--local"] => (rest, ".wrangler/state"),
        _ => return Err(HELP),
    };
    let valid = |s: &str| {
        s.len() <= 64
            && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    };
    let (action, db) = match args {
        ["migrate", db] => (Action::Migrate, db),
        ["push", db, key] if valid(key) => (Action::Push(key), db),
        ["pull", db, key] if valid(key) => (Action::Pull(key), db),
        _ => return Err(HELP),
    };
    if !valid(db) {
        return Err(HELP);
    }
    Ok((action, db, state))
}

// Validate without reserializing. In particular, keep numbers and field order
// unchanged and reject duplicate names before a JSON map can collapse them.
struct FlatObject;

impl<'de> Deserialize<'de> for FlatObject {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_map(FlatObject)
    }
}

impl<'de> Visitor<'de> for FlatObject {
    type Value = FlatObject;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(INVALID)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut keys = HashSet::new();
        while let Some((name, value)) = map.next_entry::<String, Value>()? {
            if !keys.insert(name) || value.is_array() || value.is_object() {
                return Err(A::Error::custom(INVALID));
            }
        }
        Ok(FlatObject)
    }
}

fn document(text: &str) -> Result<&str, &'static str> {
    if text.len() > LIMIT || serde_json::from_str::<Vec<FlatObject>>(text).is_err() {
        return Err(INVALID);
    }
    Ok(text.trim())
}

fn input(reader: impl Read) -> Result<String, &'static str> {
    let mut text = String::new();
    reader
        .take(LIMIT as u64 + 2)
        .read_to_string(&mut text)
        .map_err(|_| INVALID)?;
    // The newline printed by pull does not count against the document limit.
    document(text.strip_suffix('\n').unwrap_or(&text)).map(str::to_owned)
}

fn literal(s: &str) -> String {
    use fmt::Write;
    let mut sql = String::from("CAST(X'");
    for byte in s.bytes() {
        write!(sql, "{byte:02x}").unwrap();
    }
    sql.push_str("' AS TEXT)");
    sql
}

fn query(action: &Action, body: &str) -> String {
    // Only accept our table and no triggers, even if the name already exists.
    let schema = format!(
        "SELECT 1 AS ready FROM sqlite_schema WHERE type='table' AND sql='CREATE TABLE {TABLE}' \
         AND NOT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='trigger' AND tbl_name='blasto_documents' COLLATE NOCASE)"
    );
    let key = match action {
        Action::Migrate => return format!("CREATE TABLE IF NOT EXISTS {TABLE};\n{schema};"),
        Action::Pull(k) | Action::Push(k) => literal(k),
    };
    // Wrangler runs the file as one D1 batch. The 32 KiB document limit
    // keeps the hex-encoded INSERT below the 100 KB statement limit.
    let mut sql = String::new();
    if let Action::Push(_) = action {
        sql = format!(
            "INSERT INTO blasto_documents(key,body) SELECT {key},{} WHERE EXISTS ({schema}) \
             ON CONFLICT(key) DO NOTHING;\n",
            literal(body)
        );
    }
    sql.push_str(&format!(
        "SELECT key,body FROM blasto_documents WHERE key={key} AND EXISTS ({schema}) \
         AND length(CAST(body AS BLOB))<={LIMIT} LIMIT 2;"
    ));
    sql
}

fn wrangler(db: &str, state: &str, sql: &str) -> Result<Vec<u8>, &'static str> {
    let state = env::current_dir().map_err(|_| FAILED)?.join(state);
    let scratch = Scratch::new(&env::temp_dir()).map_err(|_| FAILED)?;
    let dir = &scratch.0;
    let config = json!({"d1_databases":[{"binding":"BLASTO","database_name":db,"database_id":db}]});
    fs::write(dir.join("wrangler.json"), config.to_string()).map_err(|_| FAILED)?;
    fs::write(dir.join("query.sql"), sql).map_err(|_| FAILED)?;

    // No project config, inherited credentials, Node hooks or SQL in argv.
    let path = env::var_os("PATH").ok_or(FAILED)?;
    let path =
        env::join_paths(env::split_paths(&path).filter(|p| p.is_absolute())).map_err(|_| FAILED)?;
    let mut cmd = Command::new("wrangler");
    testing::clear_env(&mut cmd);
    let mut child = cmd
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("USERPROFILE", dir)
        .env("TMPDIR", dir)
        .env("WRANGLER_SEND_METRICS", "false")
        .env("WRANGLER_SEND_ERROR_REPORTS", "false")
        .args([
            "d1",
            "execute",
            "BLASTO",
            "--local",
            "--json",
            "--config",
            "wrangler.json",
            "--file",
            "query.sql",
            "--persist-to",
        ])
        .arg(state)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FAILED)?;
    let mut output = Vec::new();
    let max = 8 * LIMIT;
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(max as u64 + 1)
        .read_to_end(&mut output);
    if read.is_err() || output.len() > max {
        let _ = child.kill();
        let _ = child.wait();
        return Err(BAD_REPLY);
    }
    if !child.wait().map_err(|_| FAILED)?.success() {
        return Err(FAILED);
    }
    Ok(output)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Statement {
    #[serde(rename = "meta")]
    _meta: Option<serde::de::IgnoredAny>,
    success: bool,
    results: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Row {
    Schema { ready: u8 },
    Document { key: String, body: String },
}

fn verify(action: &Action, body: &str, output: &[u8]) -> Result<String, &'static str> {
    let statements: Vec<Statement> = serde_json::from_slice(output).map_err(|_| BAD_REPLY)?;
    let (last, changes) = statements.split_last().ok_or(BAD_REPLY)?;
    let count = match action {
        Action::Migrate | Action::Push(_) => 1,
        Action::Pull(_) => 0,
    };
    if changes.len() != count
        || !last.success
        || changes.iter().any(|s| !s.success || !s.results.is_empty())
    {
        return Err(BAD_REPLY);
    }
    let rows = last.results.as_slice();
    let key = match action {
        Action::Migrate if matches!(rows, [Row::Schema { ready: 1 }]) => {
            return Ok("Local D1 is ready.".into())
        }
        Action::Migrate => return Err("check the schema of the local blasto_documents table"),
        Action::Push(k) | Action::Pull(k) => k,
    };
    let stored = match rows {
        [Row::Document {
            key: returned,
            body,
        }] if returned == key => body,
        [] => return Err("document missing or incompatible local D1 schema"),
        _ => return Err(BAD_REPLY),
    };
    if document(stored)? != stored {
        return Err(BAD_REPLY);
    }
    if let Action::Push(_) = action {
        if stored != body {
            return Err("that key already holds different content. Choose a new key");
        }
        return Ok("Saved to local D1.".into());
    }
    Ok(stored.to_owned())
}

pub(crate) fn execute(args: &[String]) -> Result<(), String> {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    if matches!(args.as_slice(), ["--help" | "-h" | "help"]) {
        println!("{HELP}");
        return Ok(());
    }
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Err("the local D1 preview requires Linux or macOS".into());
    }
    let (action, db, state) = arguments(&args)?;
    let body = if matches!(action, Action::Push(_)) {
        input(io::stdin().lock())?
    } else {
        String::new()
    };
    let output = wrangler(db, state, &query(&action, &body))?;
    let result = verify(&action, &body, &output)?;
    writeln!(io::stdout().lock(), "{result}").map_err(|_| "could not write D1 result".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_explicit_local_operations_and_names() {
        assert_eq!(
            arguments(&["migrate", "cafe", "--local"]),
            Ok((Action::Migrate, "cafe", ".wrangler/state"))
        );
        assert_eq!(
            arguments(&[
                "push",
                "db_1",
                "menu-1",
                "--local",
                "--persist-to",
                "my test"
            ]),
            Ok((Action::Push("menu-1"), "db_1", "my test"))
        );
        for args in [
            "migrate cafe",
            "migrate cafe --remote",
            "migrate cafe --local --remote",
            "migrate cafe --local --local",
            "migrate cafe --local --persist-to --remote",
            "migrate --config --local",
            "migrate ../cafe --local",
            "push cafe --local",
            "pull cafe k' --local",
            "pull cafe --remote --local",
            "drop cafe menu-1 --local",
        ] {
            assert!(arguments(&args.split_whitespace().collect::<Vec<_>>()).is_err());
        }
        for bad in ["", "-key", "two words", &"x".repeat(65)] {
            assert!(arguments(&["pull", "cafe", bad, "--local"]).is_err());
        }
    }

    #[test]
    fn keeps_json_spelling_and_limits_bytes_before_wrapping_in_sql() {
        let data = r#"[{"z":-4.2e3, "a":null, "b":true, "c":"🍵"}]"#;
        assert_eq!(input(format!("  {data}\r\n").as_bytes()).unwrap(), data);
        for bad in [
            "",
            "{}",
            "[1]",
            "[[]]",
            "[null]",
            "[{}] []",
            "[{}]x",
            r#"[{"a":{"b":1}}]"#,
            r#"[{"a":[]}]"#,
            r#"[{"a":1,"\u0061":2}]"#,
        ] {
            assert_eq!(input(bad.as_bytes()), Err(INVALID));
        }
        assert_eq!(input(&b"[\xff]"[..]), Err(INVALID));
        let full = format!(r#"[{{"c":"{}"}}]"#, "é".repeat((LIMIT - 10) / 2));
        assert_eq!(full.len(), LIMIT);
        assert_eq!(input(format!("{full}\n").as_bytes()).unwrap(), full);
        assert_eq!(input(format!("{full} ").as_bytes()), Err(INVALID));
        assert!(query(&Action::Push("menu-1"), &full).len() < 100_000);
    }

    #[test]
    fn sql_contains_only_hex_for_data_and_never_overwrites() {
        let data = r#"[{"title":"O'Brien'; DROP TABLE cafe; -- 🫖"}]"#;
        let sql = query(&Action::Push("menu-1"), data);
        assert!(sql.contains("ON CONFLICT(key) DO NOTHING"));
        assert_eq!(sql.matches(';').count(), 2);
        assert!(sql.contains(&literal(data)));
        assert_eq!(literal("é'"), "CAST(X'c3a927' AS TEXT)");
        for word in ["menu-1", "Brien", "DROP", "UPDATE", "REPLACE", "DELETE"] {
            assert!(!sql.contains(word));
        }
        let migrate = query(&Action::Migrate, "");
        assert!(migrate.starts_with("CREATE TABLE IF NOT EXISTS blasto_documents("));
        assert!(migrate.contains("type='trigger'"));
    }

    #[test]
    fn checks_success_and_exact_read_back_for_each_operation() {
        let change = json!({"success":true, "results":[], "meta":{"duration":0}});
        let ready = json!({"success":true, "results":[{"ready":1}]});
        let data = r#"[{"name":"Tea","cents":200}]"#;
        let read = json!({"success":true, "results":[{"key":"menu-1","body":data}]});
        let migration = json!([change, ready]).to_string();
        let pushed = json!([change, read]).to_string();
        assert!(verify(&Action::Migrate, "", migration.as_bytes()).is_ok());
        assert!(verify(&Action::Push("menu-1"), data, pushed.as_bytes()).is_ok());
        let error = verify(&Action::Push("menu-1"), "[]", pushed.as_bytes()).unwrap_err();
        assert!(error.contains("new key") && !error.contains("Tea"));
        let pull = Action::Pull("menu-1");
        assert_eq!(
            verify(&pull, "", json!([read]).to_string().as_bytes()).unwrap(),
            data
        );
        for reply in [
            json!([change]),
            json!([read, read]),
            json!([ready]),
            json!([{"success":false, "results":read["results"]}]),
            json!([{"success":true, "results":read["results"],"error":"oops"}]),
            json!([{"success":true, "results":[read["results"][0],read["results"][0]]}]),
            json!([{"success":true, "results":[{"key":"other","body":"[]"}]}]),
            json!([{"success":true, "results":[{"key":"menu-1","body":"[1]"}]}]),
            json!([{"success":true, "results":[{"key":"menu-1","body":"[]","more":1}]}]),
        ] {
            assert!(verify(&pull, "", reply.to_string().as_bytes()).is_err());
        }
        assert!(verify(&pull, "", b"not JSON").is_err());
    }
}
