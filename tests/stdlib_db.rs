//! Exercise `blasto:sql` and `blasto:mongodb` through the CLI without opening
//! a connection or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const SQL: &str = r#"import { execute, query, queryOne, transaction } from "blasto:sql";

@GET("/menu")
function menu(): string {
    return query("SELECT name FROM menu") ?? "[]";
}

function item(name: string): string {
    const sql = "SELECT price FROM menu WHERE name = ?";
    if (const row = queryOne(sql, JSON.stringify([name]), { binding: "MENU_DB" })) {
        return row;
    } else (const reason) {
        return reason;
    }
}

function change(sql: string, values: string): string {
    if (const count: string = execute(sql, values, { urlEnv: "MENU_URL" })) {
        return count;
    } else (const reason) {
        return reason;
    }
}

function sell(statements: string): string {
    if (const counts = transaction(statements, { binding: "MENU_DB" })) {
        return counts;
    } else (const reason) {
        return reason;
    }
}

test(sell("[]") === "the network is off in tests");
test(sell("DELETE FROM menu") === "write the statements as a JSON array of objects with sql and params");
test(menu() === "[]");
test(item("Tea") === "the network is off in tests");
test(change("DELETE FROM menu", "[]") === "the network is off in tests");
test(change(" ", "[]") === "write one SQL statement");
test(change("DELETE FROM menu", "Tea") === "write the values as a JSON array of text, numbers, true, false or null");

function main(): void {
    execute("DELETE FROM menu WHERE price > ?", "[5]");
    console.log(menu());
}
"#;

const MONGODB: &str = r#"import { find, findOne, insertOne, updateOne, deleteOne } from "blasto:mongodb";

@GET("/orders")
function orders(): string {
    return find("orders", { database: "cafe" }) ?? "[]";
}

function order(collection: string, filter: string): string {
    if (const found = findOne(collection, filter, { uriEnv: "CAFE_URI" })) {
        return found;
    } else (const reason) {
        return reason;
    }
}

function change(): string {
    const id = insertOne("orders", "{}") ?? "none";
    const changed = updateOne("orders", "{}", "{}") ?? "none";
    const removed = deleteOne("orders", "{}", { databaseEnv: "CAFE_DATABASE" }) ?? "none";
    return id + changed + removed;
}

test(orders() === "[]");
test(order("orders", "{}") === "the network is off in tests");
test(order("orders", "Tea") === "write the filter as a JSON object");
test(change() === "nonenonenone");

function main(): void {
    console.log(orders());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto db {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("cafe.blasto"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn rust(&self) -> String {
        let build = self.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
        assert!(build.status.success(), "{build:?}");
        fs::read_to_string(self.0.join("cafe.rs")).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn checks_and_tests_work_offline() {
    for (source, count) in [(SQL, 7), (MONGODB, 4)] {
        let work = Work::new(source);
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{check:?}");
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{tests:?}");
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        assert_eq!(report["tests"], count);
        assert!(!work.0.join("target").exists());
    }
}

#[test]
fn generated_sql_code_uses_sqlx_and_reads_the_address_when_it_runs() {
    let rust = Work::new(SQL).rust();
    for part in [
        "sqlx::query::<$db>($sql)",
        "sqlx::postgres::PgPoolOptions",
        "sqlx::mysql::MySqlPoolOptions",
        "sqlx::sqlite::SqlitePoolOptions",
        "pool.begin().await",
        "transaction.rollback().await",
        "transaction.commit().await",
        "query.bind(value)",
        "std::env::var(key)",
        "unwrap_or(\"DATABASE_URL\")",
        "url_env: Some(\"MENU_URL\")",
        "\"postgres://\"",
        "\"mysql://\"",
        "\"sqlite:\"",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_sql_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_mongodb_transport("));
}

#[test]
fn generated_mongodb_code_uses_the_driver_and_reads_the_address_when_it_runs() {
    let rust = Work::new(MONGODB).rust();
    for part in [
        "mongodb::options::ClientOptions::parse(",
        "mongodb::Client::with_options(",
        "std::env::var(key)",
        "unwrap_or(\"MONGODB_URI\")",
        "unwrap_or(\"MONGODB_DATABASE\")",
        "uri_env: Some(\"CAFE_URI\")",
        "database: Some(\"cafe\")",
        ".find_one(filter)",
        ".insert_one(document)",
        ".update_one(filter, document)",
        ".delete_one(filter)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_mongodb_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_sql_transport("));
}

#[test]
fn an_address_in_the_source_is_rejected_without_repeating_it() {
    for (module, call) in [
        (
            "sql",
            "query(\"SELECT 1\", { urlEnv: \"postgres://sam:sample-pw@db.test/menu\" })",
        ),
        (
            "mongodb",
            "query(\"orders\", { uriEnv: \"mongodb://sam:sample-pw@db.test\" })",
        ),
    ] {
        let name = if module == "sql" { "query" } else { "find" };
        let call = call.replace("query(", &format!("{name}("));
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["line"], 3, "{error}");
        let text = error.to_string();
        assert!(text.contains("name of an environment variable"), "{text}");
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn a_wrong_input_type_points_to_the_call() {
    for (module, name) in [("sql", "query"), ("mongodb", "find")] {
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({name}(5));\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false);
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn mongodb_stops_a_worker_build_before_it_needs_any_tools() {
    let work = Work::new(MONGODB);
    let output = work.run(&["build", "cafe.blasto", "--emit=worker", "-o", "worker"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("`blasto:mongodb` does not support Cloudflare Workers"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Use a native program or a native server"),
        "{stderr}"
    );
    assert!(stderr.contains("cafe.blasto:5"), "{stderr}");
    assert!(!work.0.join("worker").exists());
}

#[test]
fn other_unsupported_builds_explain_where_each_module_works() {
    for (source, has_worker) in [(SQL, true), (MONGODB, false)] {
        let work = Work::new(source);
        for (args, place) in [
            (&["--emit=cgi"][..], "CGI builds"),
            (&["--emit=asm"][..], "assembly listings"),
            (&["--target", "wasm32-wasip1"][..], "builds with --target"),
        ] {
            let args = [&["build", "cafe.blasto", "-o", "cafe.out"][..], args].concat();
            let output = work.run(&args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(stderr.contains(place), "{stderr}");
            assert_eq!(stderr.contains("Cloudflare Worker"), has_worker, "{stderr}");
            assert!(!work.0.join("cafe.out").exists());
        }
    }
}
