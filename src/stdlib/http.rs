//! `blasto:http`: checked requests through reqwest or Workers fetch.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const URL: Input = Input::Text("url");
const BODY: Input = Input::Text("body");
const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

pub(super) static MODULE: Module = Module {
    name: "http",
    functions: &[
        Function {
            name: "get",
            rust: "blasto_http_get",
            inputs: &[URL],
        },
        Function {
            name: "post",
            rust: "blasto_http_post",
            inputs: &[URL, BODY],
        },
        Function {
            name: "put",
            rust: "blasto_http_put",
            inputs: &[URL, BODY],
        },
        Function {
            name: "patch",
            rust: "blasto_http_patch",
            inputs: &[URL, BODY],
        },
        Function {
            name: "del",
            rust: "blasto_http_del",
            inputs: &[URL],
        },
        Function {
            name: "request",
            rust: "blasto_http_request",
            inputs: &[Input::Choice("method", METHODS), URL, BODY],
        },
    ],
    options: &[
        OptionField {
            name: "headers",
            rust: "headers",
            kind: OptionKind::Headers,
        },
        OptionField {
            name: "bearerEnv",
            rust: "bearer_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "headersEnv",
            rust: "headers_env",
            kind: OptionKind::HeadersEnv,
        },
    ],
    options_type: "BlastoHttpOptions",
    // JavaScript reserves `delete`, so it cannot be an imported name.
    renamed: &[("delete", "del"), ("fetch", "request")],
    runtime: include_str!("http.rs.template"),
    offline: include_str!("http_offline.rs.template"),
    native: include_str!("http_native.rs.template"),
    crates: include_str!("http.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("http_worker.rs.template"),
        javascript: include_str!("http_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("http.rs.template");
    include!("http_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn send(url: &str, options: BlastoHttpOptions) -> Result<String, String> {
        blasto_http_post(url.into(), "{}".into(), options)
    }

    #[test]
    fn a_secret_travels_by_name_and_defaults_yield_to_headers() {
        let options = BlastoHttpOptions {
            headers: vec![("content-type", "text/plain".into())],
            headers_env: vec![("X-Api-Key", "MENU_KEY")],
            bearer_env: Some("MENU_TOKEN"),
        };
        let message = send("https://example.com/tea?size=2", options).unwrap();
        let data: serde_json::Value = serde_json::from_str(&message).unwrap();
        assert_eq!(data["module"], "http");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["url"], "https://example.com/tea?size=2");
        assert_eq!(data["body"], "{}");
        let headers = r#"[["content-type","text/plain"],["User-Agent","blasto"]]"#;
        assert_eq!(data["headers"].to_string(), headers);
        let secrets = r#"[["X-Api-Key","","MENU_KEY"],["Authorization","Bearer ","MENU_TOKEN"]]"#;
        assert_eq!(data["secrets"].to_string(), secrets);

        let plain = send("https://example.com", BlastoHttpOptions::default()).unwrap();
        assert!(plain.contains(r#"["Content-Type","application/json"]"#));
        let get = blasto_http_get("https://example.com".into(), BlastoHttpOptions::default());
        assert!(!get.unwrap().contains("Content-Type"));
    }

    #[test]
    fn addresses_have_one_reading_and_secrets_need_https() {
        for url in [
            "https://example.com",
            "https://example.com:8443/a?b=c#d",
            "http://example.com/a@b",
            "http://[::1]:3000/",
        ] {
            assert_eq!(blasto_http_check_url(url, false), Ok(()), "{url}");
        }
        for url in [
            "",
            "example.com",
            "ftp://example.com",
            "file:///etc/hosts",
            "HTTPS://example.com",
            "https://",
            "https:///path",
            "https://sam:pass@example.com",
            "https://example.com\\@other.test",
            "https://example.com/two words",
            "https://example.com/\r\nX: y",
            "https://example.com/caf\u{e9}",
        ] {
            assert!(blasto_http_check_url(url, false).is_err(), "{url:?}");
        }
        for (url, allowed) in [
            ("https://example.com", true),
            ("http://localhost:3000/", true),
            ("http://127.0.0.1", true),
            ("http://[::1]:3000/", true),
            ("http://example.com", false),
            ("http://localhost.example.com", false),
        ] {
            assert_eq!(blasto_http_check_url(url, true).is_ok(), allowed, "{url}");
        }
    }

    #[test]
    fn requests_and_replies_have_limits() {
        let none = BlastoHttpOptions::default;
        let url = || "https://example.com".to_owned();
        for method in ["GET", "HEAD"] {
            assert!(blasto_http_request(method, url(), "x".into(), none()).is_err());
            assert!(blasto_http_request(method, url(), String::new(), none()).is_ok());
        }
        let large = "x".repeat(BLASTO_HTTP_LIMIT);
        assert!(blasto_http_put(url(), large.clone(), none()).is_ok());
        assert!(blasto_http_put(url(), large.clone() + "x", none()).is_err());
        let split = BlastoHttpOptions {
            headers: vec![("X-Team", "a\r\nX-Other: b".into())],
            ..none()
        };
        assert!(send(&url(), split).is_err());

        assert_eq!(blasto_http_text("Tea".into()).unwrap(), "Tea");
        assert!(blasto_http_text(large.clone().into()).is_ok());
        assert!(blasto_http_text((large + "x").into()).is_err());
        assert!(blasto_http_text(vec![0xff]).is_err());
        assert!(blasto_http_text(b"a\0b".to_vec()).is_err());
    }
}
