//! `blasto:redis`: small text values through Redis or a Workers KV binding.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const KEY: &[Input] = &[Input::Text("key")];

pub(super) static MODULE: Module = Module {
    name: "redis",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_redis_get",
            inputs: KEY,
        },
        Function {
            name: "set",
            rust: "blasto_redis_set",
            inputs: &[Input::Text("key"), Input::Text("value")],
        },
        Function {
            name: "del",
            rust: "blasto_redis_del",
            inputs: KEY,
        },
        Function {
            name: "exists",
            rust: "blasto_redis_exists",
            inputs: KEY,
        },
        Function {
            name: "incr",
            rust: "blasto_redis_incr",
            inputs: KEY,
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
        OptionField {
            name: "ttlSeconds",
            rust: "ttl_seconds",
            kind: OptionKind::Seconds { only: "set" },
        },
    ],
    options_type: "BlastoRedisOptions",
    renamed: &[
        ("delete", "del"),
        ("increment", "incr"),
        ("put", "set"),
        ("setEx", "set"),
    ],
    runtime: include_str!("redis.rs.template"),
    offline: include_str!("redis_offline.rs.template"),
    native: include_str!("redis_native.rs.template"),
    crates: include_str!("redis.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("redis_worker.rs.template"),
        javascript: include_str!("redis_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("redis.rs.template");
    include!("redis_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    fn lasting(seconds: u32) -> BlastoRedisOptions {
        BlastoRedisOptions {
            ttl_seconds: Some(seconds),
            ..Default::default()
        }
    }

    #[test]
    fn a_worker_gets_the_name_of_a_binding() {
        let none = BlastoRedisOptions::default;
        let key = || "menu \"today\"".to_owned();
        for (result, action) in [
            (blasto_redis_get(key(), none()), "get"),
            (blasto_redis_del(key(), none()), "del"),
            (blasto_redis_exists(key(), none()), "exists"),
        ] {
            let data = message(result);
            assert_eq!(data["module"], "redis");
            assert_eq!(data["action"], action);
            assert_eq!(data["key"], key());
            assert_eq!(data["value"], "");
            assert_eq!(data["ttl"], 0);
            assert_eq!(data["binding"], "CACHE");
        }
        let options = BlastoRedisOptions {
            binding: Some("MENU_KV"),
            ..lasting(60)
        };
        let data = message(blasto_redis_set(key(), "Tea".into(), options));
        assert_eq!(data["action"], "set");
        assert_eq!(data["value"], "Tea");
        assert_eq!(data["ttl"], 60);
        assert_eq!(data["binding"], "MENU_KV");
    }

    #[test]
    fn a_worker_explains_what_kv_cannot_do() {
        let none = BlastoRedisOptions::default;
        let count = blasto_redis_incr("visits".into(), none());
        assert!(count.unwrap_err().contains("Cloudflare Workers"));
        let short = blasto_redis_set("menu".into(), "Tea".into(), lasting(59));
        assert!(short.unwrap_err().contains("60 or more"));
        for key in [".", ".."] {
            assert!(blasto_redis_get(key.into(), none()).is_err());
        }
    }

    #[test]
    fn the_address_comes_from_a_named_variable() {
        let prepare = |options| blasto_redis_prepare("get", "menu".into(), String::new(), options);
        let request = prepare(BlastoRedisOptions::default()).unwrap();
        assert_eq!(request.url_env, "REDIS_URL");
        let named = BlastoRedisOptions {
            url_env: Some("CAFE_REDIS_URL"),
            ..Default::default()
        };
        assert_eq!(prepare(named).unwrap().url_env, "CAFE_REDIS_URL");

        for (url, valid) in [
            ("redis://127.0.0.1:6379", true),
            ("rediss://cache.test/1", true),
            ("https://cache.test", false),
            ("unix:///tmp/redis.sock", false),
            ("127.0.0.1:6379", false),
        ] {
            assert_eq!(blasto_redis_address(url), valid, "{url}");
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let check = |key: &str, value: &str, options| {
            blasto_redis_prepare("set", key.into(), value.into(), options).map(|_| ())
        };
        let none = BlastoRedisOptions::default;
        assert!(check(&"x".repeat(512), "", none()).is_ok());
        for key in ["", "a\0b", &"x".repeat(513)] {
            assert!(check(key, "", none()).unwrap_err().contains("key"));
        }
        assert!(check("menu", "Tea", lasting(1)).is_ok());
        assert!(check("menu", "Tea", lasting(0)).is_err());

        let large = "x".repeat(BLASTO_REDIS_LIMIT);
        assert!(check("menu", &large, none()).is_ok());
        assert!(check("menu", &format!("{large}x"), none()).is_err());
        assert!(blasto_redis_text(large.clone().into_bytes()).is_ok());
        assert!(blasto_redis_text((large + "x").into_bytes()).is_err());
        assert!(blasto_redis_text(vec![0xff]).is_err());
    }

    #[test]
    fn a_rejection_shows_only_a_short_code() {
        for (action, code, reason) in [
            ("incr", "ERR", "too large to count"),
            ("get", "ERR", "with code ERR"),
            ("get", "NOAUTH", "user name or password"),
            ("get", "WRONGPASS", "user name or password"),
            ("get", "WRONGTYPE", "another kind of value"),
            ("set", "OOM", "is full"),
            ("set", "READONLY", "with code READONLY"),
        ] {
            let text = blasto_redis_rejected(action, Some(code));
            assert!(text.ends_with(reason), "{text}");
        }
        for code in [None, Some("sam:pw@cache.test")] {
            let text = blasto_redis_rejected("get", code);
            assert_eq!(text, "the cache rejected the request");
        }
    }
}
