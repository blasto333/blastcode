//! `blasto:mongodb`: checked document calls through the official Rust driver,
//! or a REST gateway on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const COLLECTION: Input = Input::Text("collection");
const FILTER: Input = Input::Text("filter");
const ANY: Input = Input::Optional("filter", "{}");

pub(super) static MODULE: Module = Module {
    name: "mongodb",
    uses_http: false,
    functions: &[
        Function {
            name: "find",
            rust: "blasto_mongodb_find",
            inputs: &[COLLECTION, ANY],
        },
        Function {
            name: "findOne",
            rust: "blasto_mongodb_find_one",
            inputs: &[COLLECTION, ANY],
        },
        Function {
            name: "insertOne",
            rust: "blasto_mongodb_insert_one",
            inputs: &[COLLECTION, Input::Text("document")],
        },
        Function {
            name: "updateOne",
            rust: "blasto_mongodb_update_one",
            inputs: &[COLLECTION, FILTER, Input::Text("update")],
        },
        Function {
            name: "deleteOne",
            rust: "blasto_mongodb_delete_one",
            inputs: &[COLLECTION, FILTER],
        },
    ],
    options: &[
        OptionField {
            name: "uriEnv",
            rust: "uri_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "databaseEnv",
            rust: "database_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "database",
            rust: "database",
            kind: OptionKind::Name { dash: true },
        },
        OptionField {
            name: "restEnv",
            rust: "rest_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoMongodbOptions",
    renamed: &[
        ("insert", "insertOne"),
        ("update", "updateOne"),
        ("remove", "deleteOne"),
    ],
    runtime: include_str!("mongodb.rs.template"),
    offline: include_str!("mongodb_offline.rs.template"),
    native: include_str!("mongodb_native.rs.template"),
    crates: include_str!("mongodb.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("mongodb_worker.rs.template"),
        javascript: include_str!("mongodb_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("mongodb.rs.template");

    // Show what the driver would receive.
    fn blasto_mongodb_transport(request: BlastoMongodbRequest) -> Result<String, String> {
        Ok([
            request.action,
            &request.collection,
            &request.filter,
            &request.document,
            request.uri_env,
            request.database.unwrap_or(request.database_env),
        ]
        .join(" "))
    }

    mod worker {
        use super::*;
        use crate::json::quoted;

        include!("mongodb_worker.rs.template");

        fn blasto_std_host(request: &str) -> Result<String, String> {
            Ok(request.to_owned())
        }

        #[test]
        fn a_worker_call_names_the_rest_gateway() {
            let none = BlastoMongodbOptions::default();
            let request =
                blasto_mongodb_prepare("find", "orders".into(), "{}".into(), "{}".into(), none)
                    .unwrap();
            let data: serde_json::Value =
                serde_json::from_str(&blasto_mongodb_message(&request)).unwrap();
            assert_eq!(data["module"], "mongodb");
            assert_eq!(data["endpoint"], "MONGODB_REST_URL");
            assert_eq!(data["token"], "MONGODB_API_KEY");
            assert_eq!(data["databaseIsEnv"], true);
        }
    }

    #[test]
    fn each_call_sends_its_own_parts() {
        let none = BlastoMongodbOptions::default;
        let name = || "orders".to_owned();
        let (a, b) = (r#"{"a":1}"#, r#"{"b":2}"#);
        for (result, start) in [
            (
                blasto_mongodb_find(name(), a.into(), none()),
                r#"find orders {"a":1} {}"#,
            ),
            (
                blasto_mongodb_find_one(name(), a.into(), none()),
                r#"findOne orders {"a":1} {}"#,
            ),
            (
                blasto_mongodb_insert_one(name(), b.into(), none()),
                r#"insertOne orders {} {"b":2}"#,
            ),
            (
                blasto_mongodb_update_one(name(), a.into(), b.into(), none()),
                r#"updateOne orders {"a":1} {"b":2}"#,
            ),
            (
                blasto_mongodb_delete_one(name(), a.into(), none()),
                r#"deleteOne orders {"a":1} {}"#,
            ),
        ] {
            let expected = format!("{start} MONGODB_URI MONGODB_DATABASE");
            assert_eq!(result.unwrap(), expected);
        }
    }

    #[test]
    fn options_choose_the_variables_or_a_database_name() {
        let find = |options| blasto_mongodb_find("orders".into(), "{}".into(), options);
        let fixed = BlastoMongodbOptions {
            uri_env: Some("CAFE_URI"),
            database: Some("cafe"),
            ..Default::default()
        };
        assert!(find(fixed).unwrap().ends_with("CAFE_URI cafe"));
        let named = BlastoMongodbOptions {
            database_env: Some("CAFE_DATABASE"),
            ..Default::default()
        };
        assert!(find(named).unwrap().ends_with("MONGODB_URI CAFE_DATABASE"));
        let both = BlastoMongodbOptions {
            database_env: Some("CAFE_DATABASE"),
            database: Some("cafe"),
            ..Default::default()
        };
        assert!(find(both).unwrap_err().contains("not both"));
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoMongodbOptions::default;
        for name in ["", "system.users", "a$b", "a\0b", &"x".repeat(201)] {
            assert!(blasto_mongodb_find(name.into(), "{}".into(), none()).is_err());
        }
        for text in ["", "[]", "{", "Tea"] {
            let filter = blasto_mongodb_find("orders".into(), text.into(), none());
            assert!(filter.unwrap_err().contains("filter"), "{text}");
            let document = blasto_mongodb_insert_one("orders".into(), text.into(), none());
            assert!(document.unwrap_err().contains("document"), "{text}");
        }
        let large = "x".repeat(BLASTO_MONGODB_LIMIT);
        let document = format!("{{{large}}}");
        assert!(blasto_mongodb_insert_one("orders".into(), document, none()).is_err());
        assert!(blasto_mongodb_text(large.clone()).is_ok());
        assert!(blasto_mongodb_text(large + "x").is_err());
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_code() {
        for (code, reason) in [
            (18, "user name or password"),
            (11000, "already exists"),
            (2, "with code 2"),
        ] {
            assert!(blasto_mongodb_rejected(code).ends_with(reason), "{code}");
        }
    }
}
