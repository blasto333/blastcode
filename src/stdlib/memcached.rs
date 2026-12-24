//! `blasto:memcached`: small text values through the `memcache` client.
use super::{Function, Input, Module, OptionField, OptionKind};

const KEY: &[Input] = &[Input::Text("key")];

pub(super) static MODULE: Module = Module {
    name: "memcached",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_memcached_get",
            inputs: KEY,
        },
        Function {
            name: "set",
            rust: "blasto_memcached_set",
            inputs: &[Input::Text("key"), Input::Text("value")],
        },
        Function {
            name: "del",
            rust: "blasto_memcached_del",
            inputs: KEY,
        },
        Function {
            name: "incr",
            rust: "blasto_memcached_incr",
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
            name: "ttlSeconds",
            rust: "ttl_seconds",
            kind: OptionKind::Seconds { only: "set" },
        },
    ],
    options_type: "BlastoMemcachedOptions",
    renamed: &[("delete", "del"), ("increment", "incr"), ("put", "set")],
    runtime: include_str!("memcached.rs.template"),
    offline: include_str!("memcached_offline.rs.template"),
    native: include_str!("memcached_native.rs.template"),
    crates: include_str!("memcached.crates.template"),
    // The client opens raw TCP sockets from Rust. A Worker cannot run it.
    worker: None,
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("memcached.rs.template");

    // Show what the client would receive.
    fn blasto_memcached_transport(request: BlastoMemcachedRequest) -> Result<String, String> {
        let BlastoMemcachedRequest {
            action,
            key,
            value,
            ttl_seconds,
            url_env,
        } = request;
        Ok(format!("{action} {key} [{value}] {ttl_seconds} {url_env}"))
    }

    #[test]
    fn each_call_sends_its_own_parts() {
        let none = BlastoMemcachedOptions::default;
        let key = || "menu".to_owned();
        for (result, action) in [
            (blasto_memcached_get(key(), none()), "get"),
            (blasto_memcached_del(key(), none()), "del"),
            (blasto_memcached_incr(key(), none()), "incr"),
        ] {
            assert_eq!(result.unwrap(), format!("{action} menu [] 0 MEMCACHED_URL"));
        }
        let options = BlastoMemcachedOptions {
            url_env: Some("CAFE_CACHE"),
            ttl_seconds: Some(60),
        };
        let saved = blasto_memcached_set(key(), "Hot tea".into(), options);
        assert_eq!(saved.unwrap(), "set menu [Hot tea] 60 CAFE_CACHE");
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoMemcachedOptions::default;
        assert!(blasto_memcached_get("x".repeat(250), none()).is_ok());
        let long = "x".repeat(251);
        for key in ["", "a b", "a\r\nflush_all", "a\0b", &long] {
            let reason = blasto_memcached_get(key.into(), none()).unwrap_err();
            assert!(reason.contains("without spaces"), "{key:?}");
        }
        for (seconds, valid) in [(0, false), (2_592_000, true), (2_592_001, false)] {
            let options = BlastoMemcachedOptions {
                ttl_seconds: Some(seconds),
                ..Default::default()
            };
            let saved = blasto_memcached_set("menu".into(), "Tea".into(), options);
            assert_eq!(saved.is_ok(), valid, "{seconds}");
        }
        let large = "x".repeat(BLASTO_MEMCACHED_LIMIT);
        assert!(blasto_memcached_set("menu".into(), large.clone(), none()).is_ok());
        assert!(blasto_memcached_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(blasto_memcached_set("menu".into(), large.clone(), none()).is_err());
        assert!(blasto_memcached_text(large.into_bytes()).is_err());
        assert!(blasto_memcached_text(vec![0xff]).is_err());
    }

    #[test]
    fn an_address_gets_a_port_and_a_time_limit() {
        for (url, expected) in [
            ("memcache://cache.test", "cache.test:11211/?timeout=5"),
            ("memcache://127.0.0.1:9000/", "127.0.0.1:9000/?timeout=5"),
            ("memcache://[::1]", "[::1]:11211/?timeout=5"),
            ("memcache://[::1]:9000", "[::1]:9000/?timeout=5"),
            (
                "memcache://sam:pw@cache.test?protocol=ascii",
                "sam:pw@cache.test:11211/?timeout=5&protocol=ascii",
            ),
        ] {
            let address = blasto_memcached_address(url, 5).unwrap();
            assert_eq!(address, format!("memcache://{expected}"));
        }
        for url in [
            "",
            "cache.test:11211",
            "redis://cache.test",
            "memcache://",
            "memcache://:11211",
            "memcache:///tmp/cache.sock",
            "memcache+tls://cache.test",
            "memcache://cache.test?udp=true",
            "memcache://cache.test?timeout=-1",
            "memcache://cache.test#main",
        ] {
            assert!(blasto_memcached_address(url, 5).is_none(), "{url}");
        }
    }
}
