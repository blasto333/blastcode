//! `blasto:sql`: checked statements through sqlx or a Cloudflare D1 binding.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const INPUTS: &[Input] = &[Input::Text("sql"), Input::Optional("params", "[]")];

pub(super) static MODULE: Module = Module {
    name: "sql",
    uses_http: false,
    functions: &[
        Function {
            name: "query",
            rust: "blasto_sql_query",
            inputs: INPUTS,
        },
        Function {
            name: "queryOne",
            rust: "blasto_sql_query_one",
            inputs: INPUTS,
        },
        Function {
            name: "execute",
            rust: "blasto_sql_execute",
            inputs: INPUTS,
        },
        Function {
            name: "transaction",
            rust: "blasto_sql_transaction",
            inputs: &[Input::Text("statements")],
        },
    ],
    options: &[
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "binding",
            rust: "binding",
            kind: OptionKind::Name { dash: false },
        },
    ],
    options_type: "BlastoSqlOptions",
    renamed: &[
        ("exec", "execute"),
        ("run", "execute"),
        ("all", "query"),
        ("first", "queryOne"),
        ("batch", "transaction"),
        ("begin", "transaction"),
        ("commit", "transaction"),
        ("rollback", "transaction"),
    ],
    runtime: include_str!("sql.rs.template"),
    offline: include_str!("sql_offline.rs.template"),
    native: include_str!("sql_native.rs.template"),
    crates: include_str!("sql.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("sql_worker.rs.template"),
        javascript: include_str!("sql_worker.mjs.template"),
    }),
};

// Compile the same statement checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("sql.rs.template");
    include!("sql_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn values_travel_beside_the_statement() {
        let sql = "SELECT * FROM menu WHERE name = ?";
        let values = r#"["Tea'; DROP TABLE menu; --"]"#;
        let none = BlastoSqlOptions::default();
        let data = message(blasto_sql_query(sql.into(), values.into(), none));
        assert_eq!(data["module"], "sql");
        assert_eq!(data["action"], "query");
        assert_eq!(data["sql"], sql);
        assert_eq!(data["values"], values);
        assert_eq!(data["binding"], "DB");

        let options = BlastoSqlOptions {
            binding: Some("MENU_DB"),
            ..Default::default()
        };
        let data = message(blasto_sql_query_one(sql.into(), "[]".into(), options));
        assert_eq!(data["action"], "queryOne");
        assert_eq!(data["binding"], "MENU_DB");
        let none = BlastoSqlOptions::default();
        let data = message(blasto_sql_execute(sql.into(), " [1] ".into(), none));
        assert_eq!(data["action"], "execute");
    }

    #[test]
    fn a_transaction_travels_as_one_call() {
        let none = BlastoSqlOptions::default;
        let list = r#"[{"sql":"DELETE FROM menu"},{"sql":"SELECT ?","params":[1]}]"#;
        let data = message(blasto_sql_transaction(list.into(), none()));
        assert_eq!(data["action"], "transaction");
        assert_eq!(data["values"], list);
        assert_eq!(data["binding"], "DB");
        let error = blasto_sql_transaction("DELETE FROM menu".into(), none());
        assert_eq!(error.unwrap_err(), BLASTO_SQL_STATEMENTS);
        let large = format!("[{}]", " ".repeat(BLASTO_SQL_LIMIT));
        assert!(blasto_sql_transaction(large, none()).is_err());
    }

    #[test]
    fn a_list_cannot_end_its_own_transaction() {
        for (sql, control) in [
            ("COMMIT", true),
            (" begin;", true),
            ("-- note\n/* a */ Rollback", true),
            ("START TRANSACTION", true),
            ("END", true),
            ("savepoint a", true),
            ("INSERT INTO menu VALUES ('COMMIT')", false),
            ("endless", false),
            ("-- COMMIT", false),
            ("/* COMMIT", false),
            ("", false),
        ] {
            assert_eq!(blasto_sql_control(sql), control, "{sql:?}");
        }
    }

    #[test]
    fn exact_numbers_and_ids_keep_every_digit() {
        let numeric = |weight: i16, sign: u16, scale: u16, digits: &[u16]| {
            let head = [digits.len() as u16, weight as u16, sign, scale];
            let parts = head.iter().chain(digits);
            let bytes: Vec<u8> = parts.flat_map(|part| part.to_be_bytes()).collect();
            blasto_sql_numeric(&bytes)
        };
        for (weight, sign, scale, digits, text) in [
            (0, 0, 2, &[12, 5000][..], "12.50"),
            (0, 0x4000, 2, &[3], "-3.00"),
            (0, 0, 0, &[], "0"),
            (-1, 0, 4, &[5], "0.0005"),
            (-2, 0, 6, &[1200], "0.000012"),
            (1, 0, 0, &[1], "10000"),
            (2, 0, 1, &[1, 2, 3, 4000], "100020003.4"),
            (0, 0xC000, 0, &[], "NaN"),
            (0, 0xD000, 0, &[], "Infinity"),
            (0, 0xF000, 0, &[], "-Infinity"),
        ] {
            assert_eq!(numeric(weight, sign, scale, digits).as_deref(), Some(text));
        }
        assert_eq!(numeric(0, 1, 0, &[]), None);
        assert_eq!(blasto_sql_numeric(&[0, 1, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(blasto_sql_numeric(&[]), None);
        let id: Vec<u8> = (0..16).collect();
        let text = "00010203-0405-0607-0809-0a0b0c0d0e0f";
        assert_eq!(blasto_sql_uuid(&id).as_deref(), Some(text));
        assert_eq!(blasto_sql_uuid(&id[1..]), None);
    }

    #[test]
    fn the_address_comes_from_a_named_variable() {
        let prepare =
            |options| blasto_sql_prepare("query", "SELECT 1".into(), "[]".into(), options);
        let request = prepare(BlastoSqlOptions::default()).unwrap();
        assert_eq!(request.url_env, "DATABASE_URL");
        let request = prepare(BlastoSqlOptions {
            url_env: Some("MENU_URL"),
            binding: None,
        });
        assert_eq!(request.unwrap().url_env, "MENU_URL");

        for (url, connections) in [
            ("postgres://localhost/menu", Some(5)),
            ("postgresql://localhost/menu", Some(5)),
            ("mysql://localhost/menu", Some(5)),
            ("sqlite://menu.db?mode=rwc", Some(1)),
            ("sqlite::memory:", Some(1)),
            ("https://example.com", None),
            ("menu.db", None),
        ] {
            assert_eq!(blasto_sql_connections(url), connections, "{url}");
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let check = |sql: &str, values: &str| {
            let none = BlastoSqlOptions::default();
            blasto_sql_prepare("query", sql.into(), values.into(), none).map(|_| ())
        };
        assert!(check("SELECT 1", "[]").is_ok());
        for (sql, values) in [
            (" ", "[]"),
            ("SELECT\0", "[]"),
            ("SELECT 1", ""),
            ("SELECT 1", "[1"),
            ("SELECT 1", r#"{"id":1}"#),
        ] {
            assert!(check(sql, values).is_err(), "{sql:?} {values:?}");
        }
        let large = "x".repeat(BLASTO_SQL_LIMIT);
        assert!(check(&large[2..], "[]").is_ok());
        assert!(check(&large, "[]").is_err());
        assert!(blasto_sql_text(large.clone()).is_ok());
        assert!(blasto_sql_text(large + "x").is_err());
    }

    #[test]
    fn a_rejection_shows_only_a_short_code() {
        for (code, reason) in [
            (Some("42P01"), "with code 42P01"),
            (Some("1"), "with code 1"),
            (Some("14"), "could not open the SQLite file"),
            (Some("28P01"), "user name or password"),
            (Some("28000"), "user name or password"),
        ] {
            assert!(blasto_sql_rejected(code).ends_with(reason), "{code:?}");
        }
        for code in [None, Some("sam:pw@example")] {
            let reason = blasto_sql_rejected(code);
            assert_eq!(reason, "the database rejected the statement");
        }
    }
}
