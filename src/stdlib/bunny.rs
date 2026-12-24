//! `blasto:bunny`: files in a Bunny Storage zone and the bunny.net CDN cache.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "bunny",
    uses_http: false,
    functions: &[
        Function {
            name: "getFile",
            rust: "blasto_bunny_get_file",
            inputs: &[Input::Text("path")],
        },
        Function {
            name: "putFile",
            rust: "blasto_bunny_put_file",
            inputs: &[Input::Text("path"), Input::Text("body")],
        },
        Function {
            name: "deleteFile",
            rust: "blasto_bunny_delete_file",
            inputs: &[Input::Text("path")],
        },
        Function {
            name: "listFiles",
            rust: "blasto_bunny_list_files",
            inputs: &[Input::Text("folderPath")],
        },
        Function {
            name: "purgeCache",
            rust: "blasto_bunny_purge_cache",
            inputs: &[Input::Text("url")],
        },
    ],
    // Every option names a variable. No option holds a key.
    options: &[
        OptionField {
            name: "accessKeyEnv",
            rust: "access_key_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "apiKeyEnv",
            rust: "api_key_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "zoneEnv",
            rust: "zone_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "regionEnv",
            rust: "region_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoBunnyOptions",
    renamed: &[
        ("download", "getFile"),
        ("upload", "putFile"),
        ("delete", "deleteFile"),
        ("list", "listFiles"),
        ("purge", "purgeCache"),
    ],
    runtime: include_str!("bunny.rs.template"),
    offline: include_str!("bunny_offline.rs.template"),
    native: include_str!("bunny_native.rs.template"),
    crates: include_str!("bunny.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("bunny_worker.rs.template"),
        javascript: include_str!("bunny_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("bunny.rs.template");
    include!("bunny_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("missing.txt") {
            return Err("HTTP 404".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn each_call_sends_its_own_parts_and_only_names_of_variables() {
        let none = BlastoBunnyOptions::default;
        let path = || "menus/today.txt".to_owned();
        for (result, action, method, sent, body) in [
            (
                blasto_bunny_get_file(path(), none()),
                "getFile",
                "GET",
                "menus/today.txt",
                "",
            ),
            (
                blasto_bunny_put_file(path(), "Tea \"3\"".into(), none()),
                "putFile",
                "PUT",
                "menus/today.txt",
                "Tea \"3\"",
            ),
            (
                blasto_bunny_delete_file(path(), none()),
                "deleteFile",
                "DELETE",
                "menus/today.txt",
                "",
            ),
            (
                blasto_bunny_list_files("menus".into(), none()),
                "listFiles",
                "GET",
                "menus/",
                "",
            ),
        ] {
            let data = message(result);
            assert_eq!(data["module"], "bunny");
            assert_eq!(data["action"], action);
            assert_eq!(data["method"], method);
            assert_eq!(data["path"], sent);
            assert_eq!(data["body"], body);
            assert_eq!(data["key"], "BUNNY_STORAGE_KEY");
            assert_eq!(data["zone"], "BUNNY_STORAGE_ZONE");
            assert_eq!(data["region"], "BUNNY_STORAGE_REGION");
            assert_eq!(data["regionRequired"], false);
        }
        let options = BlastoBunnyOptions {
            access_key_env: Some("CAFE_KEY"),
            api_key_env: Some("CAFE_API_KEY"),
            zone_env: Some("CAFE_ZONE"),
            region_env: Some("CAFE_REGION"),
        };
        let data = message(blasto_bunny_get_file(path(), options));
        assert_eq!(data["key"], "CAFE_KEY");
        assert_eq!(data["zone"], "CAFE_ZONE");
        assert_eq!(data["region"], "CAFE_REGION");
        assert_eq!(data["regionRequired"], true);
    }

    #[test]
    fn a_purge_uses_the_account_key_and_encodes_the_address() {
        let purge = |url: &str| blasto_bunny_purge_cache(url.into(), Default::default());
        let data = message(purge("https://cafe.b-cdn.net/menu?day=1&size=2"));
        assert_eq!(data["method"], "POST");
        assert_eq!(data["key"], "BUNNY_API_KEY");
        assert_eq!(
            data["path"],
            "https://api.bunny.net/purge?url=https%3A%2F%2Fcafe.b-cdn.net%2Fmenu%3Fday%3D1%26size%3D2"
        );
        let options = BlastoBunnyOptions {
            api_key_env: Some("CAFE_API_KEY"),
            ..Default::default()
        };
        let named = blasto_bunny_purge_cache("https://cafe.test/".into(), options);
        assert_eq!(message(named)["key"], "CAFE_API_KEY");
        for url in [
            "",
            "https://",
            "https:///menu",
            "cafe.b-cdn.net/menu",
            "https://cafe.test/two words",
            "https://cafe.test/caf\u{e9}",
        ] {
            assert!(purge(url).unwrap_err().contains("web address"), "{url}");
        }
    }

    #[test]
    fn a_path_stays_inside_the_zone() {
        for (path, sent) in [
            ("today.txt", "today.txt"),
            ("/menus/today.txt", "menus/today.txt"),
            ("two words/50%?#.txt", "two%20words/50%25%3F%23.txt"),
            ("caf\u{e9}.txt", "caf%C3%A9.txt"),
            ("%2e%2e/today.txt", "%252e%252e/today.txt"),
        ] {
            assert_eq!(blasto_bunny_path(path).unwrap(), sent);
        }
        for path in [
            "",
            "/",
            "menus/",
            "//today.txt",
            "menus//today.txt",
            "../today.txt",
            "menus/./today.txt",
            "menus\\today.txt",
            "a\nb",
            &"x".repeat(1025),
        ] {
            let result = blasto_bunny_delete_file(path.into(), Default::default());
            assert!(result.unwrap_err().contains("use a path"), "{path:?}");
        }
        for (folder, sent) in [("", ""), ("/", ""), ("menus/", "menus/"), ("/a/b", "a/b/")] {
            let list = blasto_bunny_list_files(folder.into(), Default::default());
            assert_eq!(message(list)["path"], sent);
        }
        for folder in ["//", "..", "menus//"] {
            let list = blasto_bunny_list_files(folder.into(), Default::default());
            assert!(list.is_err(), "{folder}");
        }
    }

    #[test]
    fn a_zone_and_a_region_cannot_change_the_site() {
        for (region, site) in [
            ("", "storage.bunnycdn.com"),
            ("de", "storage.bunnycdn.com"),
            ("ny", "ny.storage.bunnycdn.com"),
            ("SYD", "syd.storage.bunnycdn.com"),
        ] {
            assert_eq!(blasto_bunny_site(region).as_deref(), Some(site));
        }
        for region in ["evil.test/", "n y", "ny.", "new-york", "verylongname"] {
            assert!(blasto_bunny_site(region).is_none(), "{region}");
        }
        assert!(blasto_bunny_zone("cafe-menus"));
        for zone in ["", "a/b", "..", "a b", "a?b"] {
            assert!(!blasto_bunny_zone(zone), "{zone}");
        }
    }

    #[test]
    fn a_rejection_and_large_text_give_a_reason() {
        let missing = blasto_bunny_get_file("missing.txt".into(), Default::default());
        assert!(missing.unwrap_err().contains("nothing in this storage"));
        for (action, status, reason) in [
            ("getFile", 401, "the zone and the region"),
            ("purgeCache", 401, "refused the API key"),
            ("purgeCache", 404, "with HTTP 404"),
            ("putFile", 429, "Try again later"),
            ("putFile", 400, "with HTTP 400"),
        ] {
            let text = blasto_bunny_rejected(action, status);
            assert!(text.ends_with(reason), "{text}");
        }
        let large = "x".repeat(BLASTO_BUNNY_LIMIT);
        let put = |body: String| blasto_bunny_put_file("a".into(), body, Default::default());
        assert!(put(large.clone()).is_ok());
        assert!(blasto_bunny_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(blasto_bunny_text(large.clone().into_bytes()).is_err());
        assert!(put(large).is_err());
        assert!(blasto_bunny_text(vec![0xff]).is_err());
        assert!(blasto_bunny_text(b"a\0b".to_vec()).is_err());
    }
}
