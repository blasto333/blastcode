//! `blasto:cloudflare`: R2, Workers KV and the Cloudflare API. A Worker uses
//! bindings and `fetch`. Native programs use the S3 client and reqwest.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const KEY: &[Input] = &[Input::Text("key")];
const R2: &[&str] = &["r2Get", "r2Put", "r2Delete"];
const KV: &[&str] = &["kvGet", "kvPut", "kvDelete"];
const STORES: &[&str] = &["r2Get", "r2Put", "r2Delete", "kvGet", "kvPut", "kvDelete"];
const TOKEN: &[&str] = &["kvGet", "kvPut", "kvDelete", "apiGet", "apiPost"];

pub(super) static MODULE: Module = Module {
    name: "cloudflare",
    uses_http: false,
    functions: &[
        Function {
            name: "r2Get",
            rust: "blasto_cloudflare_r2_get",
            inputs: KEY,
        },
        Function {
            name: "r2Put",
            rust: "blasto_cloudflare_r2_put",
            inputs: &[Input::Text("key"), Input::Text("body")],
        },
        Function {
            name: "r2Delete",
            rust: "blasto_cloudflare_r2_delete",
            inputs: KEY,
        },
        Function {
            name: "kvGet",
            rust: "blasto_cloudflare_kv_get",
            inputs: KEY,
        },
        Function {
            name: "kvPut",
            rust: "blasto_cloudflare_kv_put",
            inputs: &[Input::Text("key"), Input::Text("value")],
        },
        Function {
            name: "kvDelete",
            rust: "blasto_cloudflare_kv_delete",
            inputs: KEY,
        },
        Function {
            name: "apiGet",
            rust: "blasto_cloudflare_api_get",
            inputs: &[Input::Text("path")],
        },
        Function {
            name: "apiPost",
            rust: "blasto_cloudflare_api_post",
            inputs: &[Input::Text("path"), Input::Text("bodyJson")],
        },
    ],
    // No option holds a key. The R2 key has fixed variable names.
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::EnvFor(TOKEN),
        },
        OptionField {
            name: "accountIdEnv",
            rust: "account_id_env",
            kind: OptionKind::EnvFor(STORES),
        },
        OptionField {
            name: "bucketEnv",
            rust: "bucket_env",
            kind: OptionKind::EnvFor(R2),
        },
        OptionField {
            name: "namespaceEnv",
            rust: "namespace_env",
            kind: OptionKind::EnvFor(KV),
        },
        OptionField {
            name: "binding",
            rust: "binding",
            kind: OptionKind::BindingFor(STORES),
        },
    ],
    options_type: "BlastoCloudflareOptions",
    renamed: &[
        ("get", "kvGet"),
        ("put", "kvPut"),
        ("kvSet", "kvPut"),
        ("kvDel", "kvDelete"),
        ("r2Del", "r2Delete"),
    ],
    runtime: include_str!("cloudflare.rs.template"),
    offline: include_str!("cloudflare_offline.rs.template"),
    native: include_str!("cloudflare_native.rs.template"),
    crates: include_str!("cloudflare.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("cloudflare_worker.rs.template"),
        javascript: include_str!("cloudflare_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("cloudflare.rs.template");
    include!("cloudflare_worker.rs.template");

    // Stand in for the Worker. Show the message, or act as a failed API call.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("/missing") {
            return Err("HTTP 404".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_the_name_of_a_binding() {
        let none = BlastoCloudflareOptions::default;
        let key = || "menu \"today\"".to_owned();
        let tea = || "Tea".to_owned();
        for (result, action, body, binding) in [
            (
                blasto_cloudflare_r2_get(key(), none()),
                "r2Get",
                "",
                "BUCKET",
            ),
            (
                blasto_cloudflare_r2_put(key(), tea(), none()),
                "r2Put",
                "Tea",
                "BUCKET",
            ),
            (
                blasto_cloudflare_r2_delete(key(), none()),
                "r2Delete",
                "",
                "BUCKET",
            ),
            (blasto_cloudflare_kv_get(key(), none()), "kvGet", "", "KV"),
            (
                blasto_cloudflare_kv_put(key(), tea(), none()),
                "kvPut",
                "Tea",
                "KV",
            ),
            (
                blasto_cloudflare_kv_delete(key(), none()),
                "kvDelete",
                "",
                "KV",
            ),
        ] {
            let data = message(result);
            assert_eq!(data["module"], "cloudflare");
            assert_eq!(data["action"], action);
            assert_eq!(data["target"], key());
            assert_eq!(data["body"], body);
            assert_eq!(data["binding"], binding);
            assert_eq!(data["token"], "");
        }
        let options = BlastoCloudflareOptions {
            binding: Some("MENU_KV"),
            ..none()
        };
        let data = message(blasto_cloudflare_kv_get(key(), options));
        assert_eq!(data["binding"], "MENU_KV");
    }

    #[test]
    fn a_worker_gets_the_name_of_a_token_for_the_api() {
        let none = BlastoCloudflareOptions::default;
        let zones = || "/zones?per_page=5".to_owned();
        let data = message(blasto_cloudflare_api_get(zones(), none()));
        assert_eq!(data["action"], "apiGet");
        assert_eq!(data["target"], zones());
        assert_eq!(data["binding"], "");
        assert_eq!(data["token"], "CLOUDFLARE_API_TOKEN");
        let options = BlastoCloudflareOptions {
            token_env: Some("CAFE_TOKEN"),
            ..none()
        };
        let data = message(blasto_cloudflare_api_post(zones(), "{}".into(), options));
        assert_eq!(data["action"], "apiPost");
        assert_eq!(data["body"], "{}");
        assert_eq!(data["token"], "CAFE_TOKEN");

        let missing = blasto_cloudflare_api_get("/missing".into(), none());
        assert_eq!(missing.unwrap_err(), "nothing was found at this path");
    }

    #[test]
    fn a_native_program_reads_its_own_variables() {
        let none = BlastoCloudflareOptions::default;
        assert_eq!(none().bucket_env, None);
        for (path, valid) in [
            ("/zones", true),
            ("/zones?name=example.com", true),
            ("", false),
            ("/", false),
            ("zones", false),
            ("//example.test/zones", false),
            ("https://example.test/zones", false),
            (".example.test/zones", false),
            ("/client/v4/zones", false),
            ("/zones/../user", false),
            ("/zones/.%2E/user", false),
            ("/zones#a", false),
            ("/two words", false),
        ] {
            assert_eq!(blasto_cloudflare_path(path), valid, "{path:?}");
        }
        let id = "0123456789abcdef0123456789abcdef";
        for (id, valid) in [
            (id, true),
            (&id[1..], false),
            ("", false),
            ("example.test/0123456789abcdef012", false),
        ] {
            assert_eq!(blasto_cloudflare_id(id), valid, "{id}");
        }
        for (bucket, valid) in [
            ("cafe-menu", true),
            ("ab", false),
            ("Cafe", false),
            ("a/b", false),
            ("-menu", false),
        ] {
            assert_eq!(blasto_cloudflare_bucket(bucket), valid, "{bucket}");
        }
        for (key, text) in [
            ("today.txt", "today.txt"),
            ("a/b c?d#e%", "a%2Fb%20c%3Fd%23e%25"),
            ("caf\u{e9}", "caf%C3%A9"),
        ] {
            assert_eq!(blasto_cloudflare_escape(key), text);
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoCloudflareOptions::default;
        let kv = |key: &str| blasto_cloudflare_kv_get(key.into(), none());
        let r2 = |key: &str| blasto_cloudflare_r2_get(key.into(), none());
        assert!(kv(&"x".repeat(512)).is_ok());
        assert!(kv(&"x".repeat(513)).unwrap_err().contains("512 bytes"));
        assert!(r2(&"x".repeat(1024)).is_ok());
        assert!(r2(&"x".repeat(1025)).unwrap_err().contains("1024 bytes"));
        for key in ["", "a\0b"] {
            assert!(kv(key).is_err());
            assert!(r2(key).is_err());
        }
        for key in [".", ".."] {
            assert!(kv(key).unwrap_err().contains("as a key"));
        }
        let post =
            |path: &str, body: &str| blasto_cloudflare_api_post(path.into(), body.into(), none());
        assert!(post("/zones", "").unwrap_err().contains("as JSON"));
        assert!(post("zones", "{}").unwrap_err().contains("such as /zones"));

        let put = |value: String| blasto_cloudflare_kv_put("menu".into(), value, none());
        let large = "x".repeat(BLASTO_CLOUDFLARE_LIMIT);
        assert!(put(large.clone()).is_ok());
        assert!(blasto_cloudflare_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(put(large.clone()).is_err());
        assert!(blasto_cloudflare_text(large.into_bytes()).is_err());
        assert!(blasto_cloudflare_text(vec![0xff]).is_err());
        assert!(blasto_cloudflare_text(b"a\0b".to_vec()).is_err());
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_short_code() {
        for (action, status, reason) in [
            ("kvGet", 404, "for this key"),
            ("apiGet", 404, "at this path"),
            ("apiGet", 401, "refused the token"),
            ("kvPut", 403, "may not do that"),
            ("kvPut", 429, "Try again later"),
            ("apiPost", 400, "with HTTP 400"),
        ] {
            let text = blasto_cloudflare_status(action, status);
            assert!(text.ends_with(reason), "{text}");
        }
        for (code, reason) in [
            ("NoSuchKey", "under this key"),
            ("NoSuchBucket", "in this account"),
            ("AccessDenied", "may not do that"),
            ("Unauthorized", "refused the R2 key"),
            ("SlowDown", "with code SlowDown"),
        ] {
            let text = blasto_cloudflare_code(Some(code));
            assert!(text.ends_with(reason), "{text}");
        }
        for code in [None, Some(""), Some("sample Key")] {
            let text = blasto_cloudflare_code(code);
            assert_eq!(text, "Cloudflare rejected the request");
        }
    }
}
