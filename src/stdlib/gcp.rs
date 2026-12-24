//! `blasto:gcp`: Cloud Storage, Pub/Sub and Secret Manager through the
//! official Google Cloud client libraries.
use super::{Function, Input, Module, OptionField, OptionKind};

const OBJECT: &[Input] = &[Input::Text("bucket"), Input::Text("object")];

pub(super) static MODULE: Module = Module {
    name: "gcp",
    uses_http: false,
    functions: &[
        Function {
            name: "storageGet",
            rust: "blasto_gcp_storage_get",
            inputs: OBJECT,
        },
        Function {
            name: "storagePut",
            rust: "blasto_gcp_storage_put",
            inputs: &[
                Input::Text("bucket"),
                Input::Text("object"),
                Input::Text("body"),
            ],
        },
        Function {
            name: "storageDelete",
            rust: "blasto_gcp_storage_delete",
            inputs: OBJECT,
        },
        Function {
            name: "pubsubPublish",
            rust: "blasto_gcp_pubsub_publish",
            inputs: &[Input::Text("topic"), Input::Text("message")],
        },
        Function {
            name: "getSecret",
            rust: "blasto_gcp_get_secret",
            inputs: &[Input::Text("name")],
        },
    ],
    // No option holds a key. The client libraries find credentials themselves.
    options: &[OptionField {
        name: "projectEnv",
        rust: "project_env",
        kind: OptionKind::Env,
    }],
    options_type: "BlastoGcpOptions",
    renamed: &[
        ("readObject", "storageGet"),
        ("writeObject", "storagePut"),
        ("deleteObject", "storageDelete"),
        ("publish", "pubsubPublish"),
        ("accessSecretVersion", "getSecret"),
    ],
    runtime: include_str!("gcp.rs.template"),
    offline: include_str!("gcp_offline.rs.template"),
    native: include_str!("gcp_native.rs.template"),
    crates: include_str!("gcp.crates.template"),
    // The libraries open their own TLS connections from Rust. A Worker cannot
    // run them.
    worker: None,
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("gcp.rs.template");

    // Show what a client library would receive.
    fn blasto_gcp_transport(request: BlastoGcpRequest) -> Result<String, String> {
        let BlastoGcpRequest {
            action,
            target,
            object,
            body,
            project_env: project,
        } = request;
        Ok(format!("{action} {target} [{object}] [{body}] {project}"))
    }

    #[test]
    fn each_call_sends_its_own_parts() {
        let none = BlastoGcpOptions::default;
        let bucket = || "cafe-menu".to_owned();
        let object = || "today.txt".to_owned();
        for (result, start) in [
            (
                blasto_gcp_storage_get(bucket(), object(), none()),
                "storageGet cafe-menu [today.txt] []",
            ),
            (
                blasto_gcp_storage_put(bucket(), object(), "Tea".into(), none()),
                "storagePut cafe-menu [today.txt] [Tea]",
            ),
            (
                blasto_gcp_storage_delete(bucket(), object(), none()),
                "storageDelete cafe-menu [today.txt] []",
            ),
            (
                blasto_gcp_pubsub_publish("orders".into(), "Tea".into(), none()),
                "pubsubPublish orders [] [Tea]",
            ),
            (
                blasto_gcp_get_secret("menu-key".into(), none()),
                "getSecret menu-key [] []",
            ),
        ] {
            assert_eq!(result.unwrap(), format!("{start} GOOGLE_CLOUD_PROJECT"));
        }
        let options = BlastoGcpOptions {
            project_env: Some("CAFE_PROJECT"),
        };
        let secret = blasto_gcp_get_secret("menu-key".into(), options);
        assert!(secret.unwrap().ends_with("CAFE_PROJECT"));
    }

    #[test]
    fn short_names_and_full_paths_reach_one_resource() {
        for (kind, name, path) in [
            ("topics", "orders", "projects/cafe/topics/orders"),
            (
                "topics",
                "projects/shop/topics/orders",
                "projects/shop/topics/orders",
            ),
            (
                "secrets",
                "menu-key",
                "projects/cafe/secrets/menu-key/versions/latest",
            ),
            (
                "secrets",
                "projects/shop/secrets/menu-key",
                "projects/shop/secrets/menu-key/versions/latest",
            ),
            (
                "secrets",
                "projects/shop/secrets/menu-key/versions/2",
                "projects/shop/secrets/menu-key/versions/2",
            ),
        ] {
            assert!(blasto_gcp_name(kind, name), "{name}");
            assert_eq!(blasto_gcp_path(kind, name, "cafe"), path);
        }
        for name in [
            "",
            "..",
            "%2e%2e",
            "a b",
            "a/b",
            "/orders",
            "projects/cafe/secrets/orders",
            "projects/../topics/orders",
            "projects/cafe/topics/",
            "projects/cafe/topics/orders/versions/1",
        ] {
            assert!(!blasto_gcp_name("topics", name), "{name}");
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoGcpOptions::default;
        let get = |bucket: &str, object: &str| {
            blasto_gcp_storage_get(bucket.into(), object.into(), none())
        };
        assert!(get("cafe-menu", &"x".repeat(1024)).is_ok());
        for bucket in ["", "ab", "a/b", "...", "a b c"] {
            assert!(get(bucket, "today").unwrap_err().contains("bucket name"));
        }
        for object in ["", ".", "..", "a\nb", &"x".repeat(1025)] {
            assert!(get("cafe-menu", object).unwrap_err().contains("one line"));
        }

        let send = |topic: &str, message: &str| {
            blasto_gcp_pubsub_publish(topic.into(), message.into(), none())
        };
        assert!(send("a/b", "Tea").unwrap_err().contains("use a topic"));
        assert!(send("orders", "").unwrap_err().contains("empty"));
        let secret = blasto_gcp_get_secret("a/b".into(), none());
        assert!(secret.unwrap_err().contains("use a secret"));

        let large = "x".repeat(BLASTO_GCP_LIMIT);
        assert!(send("orders", &large).is_ok());
        assert!(blasto_gcp_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(send("orders", &large).is_err());
        assert!(blasto_gcp_text(large.into_bytes()).is_err());
        assert!(blasto_gcp_text(vec![0xff]).is_err());
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_code() {
        for (action, status, code, reason) in [
            ("storageGet", Some(404), "", "in this bucket"),
            ("storageGet", Some(404), "UNKNOWN", "in this bucket"),
            ("pubsubPublish", None, "NOT_FOUND", "topic has this name"),
            ("getSecret", None, "NOT_FOUND", "no secret has this name"),
            ("getSecret", Some(403), "", "may not do that"),
            ("getSecret", None, "UNAUTHENTICATED", "the credentials"),
            ("getSecret", Some(429), "", "Try again later"),
            ("storagePut", Some(412), "UNKNOWN", "with HTTP 412"),
            ("storagePut", None, "UNKNOWN", "rejected the request"),
            ("getSecret", None, "ABORTED", "with code ABORTED"),
        ] {
            let text = blasto_gcp_rejected(action, status, code);
            assert!(text.ends_with(reason), "{text}");
        }
    }
}
