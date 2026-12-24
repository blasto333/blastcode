//! `blasto:digitalocean`: Spaces through the S3 client and the DigitalOcean
//! API through reqwest.
use super::{Function, Input, Module, OptionField, OptionKind};

const OBJECT: &[Input] = &[Input::Text("bucket"), Input::Text("key")];
const SPACES: &[&str] = &["spacesGet", "spacesPut", "spacesDelete"];
const API: &[&str] = &["apiGet", "apiPost", "apiDelete"];

pub(super) static MODULE: Module = Module {
    name: "digitalocean",
    uses_http: false,
    functions: &[
        Function {
            name: "spacesGet",
            rust: "blasto_digitalocean_spaces_get",
            inputs: OBJECT,
        },
        Function {
            name: "spacesPut",
            rust: "blasto_digitalocean_spaces_put",
            inputs: &[
                Input::Text("bucket"),
                Input::Text("key"),
                Input::Text("body"),
            ],
        },
        Function {
            name: "spacesDelete",
            rust: "blasto_digitalocean_spaces_delete",
            inputs: OBJECT,
        },
        Function {
            name: "apiGet",
            rust: "blasto_digitalocean_api_get",
            inputs: &[Input::Text("path")],
        },
        Function {
            name: "apiPost",
            rust: "blasto_digitalocean_api_post",
            inputs: &[Input::Text("path"), Input::Text("bodyJson")],
        },
        Function {
            name: "apiDelete",
            rust: "blasto_digitalocean_api_delete",
            inputs: &[Input::Text("path")],
        },
    ],
    // No option holds a key. The Spaces key has fixed variable names.
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::EnvFor(API),
        },
        OptionField {
            name: "regionEnv",
            rust: "region_env",
            kind: OptionKind::EnvFor(SPACES),
        },
    ],
    options_type: "BlastoDigitaloceanOptions",
    renamed: &[
        ("getObject", "spacesGet"),
        ("putObject", "spacesPut"),
        ("deleteObject", "spacesDelete"),
        ("s3Get", "spacesGet"),
        ("s3Put", "spacesPut"),
        ("s3Delete", "spacesDelete"),
    ],
    runtime: include_str!("digitalocean.rs.template"),
    offline: include_str!("digitalocean_offline.rs.template"),
    native: include_str!("digitalocean_native.rs.template"),
    crates: include_str!("digitalocean.crates.template"),
    // The S3 client opens its own TLS connections from Rust, so a Worker cannot
    // run Spaces calls. A Worker can reach the API with `blasto:http`.
    worker: None,
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("digitalocean.rs.template");

    // Show what a client would receive.
    fn blasto_digitalocean_transport(sent: BlastoDigitaloceanRequest) -> Result<String, String> {
        let BlastoDigitaloceanRequest {
            action,
            target,
            key,
            body,
            env,
        } = sent;
        Ok(format!("{action} {target} [{key}] [{body}] {env}"))
    }

    #[test]
    fn each_call_sends_its_own_parts() {
        let none = BlastoDigitaloceanOptions::default;
        let bucket = || "cafe-menu".to_owned();
        let key = || "today.txt".to_owned();
        let path = || "/v2/droplets/5".to_owned();
        for (result, expected) in [
            (
                blasto_digitalocean_spaces_get(bucket(), key(), none()),
                "spacesGet cafe-menu [today.txt] [] DO_SPACES_REGION",
            ),
            (
                blasto_digitalocean_spaces_put(bucket(), key(), "Tea".into(), none()),
                "spacesPut cafe-menu [today.txt] [Tea] DO_SPACES_REGION",
            ),
            (
                blasto_digitalocean_spaces_delete(bucket(), key(), none()),
                "spacesDelete cafe-menu [today.txt] [] DO_SPACES_REGION",
            ),
            (
                blasto_digitalocean_api_get(path(), none()),
                "apiGet /v2/droplets/5 [] [] DIGITALOCEAN_TOKEN",
            ),
            (
                blasto_digitalocean_api_post(path(), "{}".into(), none()),
                "apiPost /v2/droplets/5 [] [{}] DIGITALOCEAN_TOKEN",
            ),
            (
                blasto_digitalocean_api_delete(path(), none()),
                "apiDelete /v2/droplets/5 [] [] DIGITALOCEAN_TOKEN",
            ),
        ] {
            assert_eq!(result.unwrap(), expected);
        }
        let options = || BlastoDigitaloceanOptions {
            token_env: Some("CAFE_TOKEN"),
            region_env: Some("CAFE_REGION"),
        };
        let saved = blasto_digitalocean_spaces_get(bucket(), key(), options());
        assert!(saved.unwrap().ends_with("CAFE_REGION"));
        let reply = blasto_digitalocean_api_get(path(), options());
        assert!(reply.unwrap().ends_with("CAFE_TOKEN"));
    }

    #[test]
    fn a_path_stays_inside_the_api() {
        for (path, valid) in [
            ("/v2/droplets", true),
            ("/v2/droplets?page=2&tag_name=a/../b", true),
            ("/v2/domains/example.com/records", true),
            ("", false),
            ("/v2/", false),
            ("/droplets", false),
            ("v2/droplets", false),
            ("https://example.test/v2/droplets", false),
            ("@example.test/v2/droplets", false),
            ("/v2/../oauth", false),
            ("/v2/%2E%2e/oauth", false),
            ("/v2/a\\b", false),
            ("/v2/droplets#5", false),
            ("/v2/two words", false),
            ("/v2/a\r\nX: y", false),
        ] {
            assert_eq!(blasto_digitalocean_path(path), valid, "{path:?}");
        }
        for (region, valid) in [
            ("nyc3", true),
            ("", false),
            ("NYC3", false),
            ("nyc3.example.test/", false),
        ] {
            assert_eq!(blasto_digitalocean_label(region), valid, "{region}");
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoDigitaloceanOptions::default;
        let put = |bucket: &str, key: &str, body: &str| {
            blasto_digitalocean_spaces_put(bucket.into(), key.into(), body.into(), none())
        };
        assert!(put(&"x".repeat(63), &"x".repeat(1024), "").is_ok());
        let long = "x".repeat(64);
        for bucket in ["", "ab", "Cafe", "a/b", "a.b", "-menu", "menu-", &long] {
            let reason = put(bucket, "today.txt", "").unwrap_err();
            assert!(reason.contains("bucket name"), "{bucket}");
        }
        let long = "x".repeat(1025);
        for key in ["", "a\0b", &long] {
            let reason = put("cafe-menu", key, "").unwrap_err();
            assert!(reason.contains("1024 bytes"));
        }

        let post =
            |path: &str, body: &str| blasto_digitalocean_api_post(path.into(), body.into(), none());
        assert!(post("/v2/droplets", " [1]").is_ok());
        for body in ["", "name=menu"] {
            let reason = post("/v2/droplets", body).unwrap_err();
            assert!(reason.contains("as JSON"));
        }
        assert!(post("/droplets", "{}").unwrap_err().contains("/v2/"));

        let large = "x".repeat(BLASTO_DIGITALOCEAN_LIMIT);
        assert!(put("cafe-menu", "today.txt", &large).is_ok());
        assert!(blasto_digitalocean_text(large.clone().into_bytes()).is_ok());
        assert!(post("/v2/droplets", &format!("[{large}")).is_err());
        let large = large + "x";
        assert!(put("cafe-menu", "today.txt", &large).is_err());
        assert!(blasto_digitalocean_text(large.into_bytes()).is_err());
        assert!(blasto_digitalocean_text(vec![0xff]).is_err());
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_short_code() {
        for (status, reason) in [
            (401, "refused the token"),
            (403, "may not do that"),
            (404, "at this path"),
            (422, "in this request"),
            (429, "Try again later"),
            (302, "with HTTP 302"),
        ] {
            let text = blasto_digitalocean_status(status);
            assert!(text.ends_with(reason), "{text}");
        }
        for (code, reason) in [
            ("NoSuchKey", "under this key"),
            ("NoSuchBucket", "in this region"),
            ("AccessDenied", "may not do that"),
            ("SignatureDoesNotMatch", "refused the Spaces key"),
            ("SlowDown", "with code SlowDown"),
        ] {
            let text = blasto_digitalocean_code(Some(code));
            assert!(text.ends_with(reason), "{text}");
        }
        for code in [None, Some(""), Some("sample Key")] {
            let text = blasto_digitalocean_code(code);
            assert_eq!(text, "DigitalOcean rejected the request");
        }
    }
}
