//! `blasto:env`: environment variables, or a Worker's variables and secrets.
use super::{Function, Input, Module, WorkerHost};

const NAME: &[Input] = &[Input::Text("name")];

pub(super) static MODULE: Module = Module {
    name: "env",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_env_get",
            inputs: NAME,
        },
        Function {
            name: "has",
            rust: "blasto_env_has",
            inputs: NAME,
        },
        Function {
            name: "currentDir",
            rust: "blasto_env_current_dir",
            inputs: &[],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[("cwd", "currentDir"), ("exists", "has"), ("var", "get")],
    runtime: include_str!("env.rs.template"),
    offline: include_str!("env_offline.rs.template"),
    native: include_str!("env_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("env_worker.rs.template"),
        javascript: include_str!("env_worker.mjs.template"),
    }),
};

// Run the same code that goes into every native program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("env.rs.template");
    include!("env_native.rs.template");

    #[test]
    fn a_variable_is_read_by_name() {
        // Cargo sets this one for every test.
        let name = || "CARGO_MANIFEST_DIR".to_owned();
        let value = std::env::var(name()).unwrap();
        assert_eq!(blasto_env_get(name()), Ok(value));
        assert_eq!(blasto_env_has(name()), Ok(true));

        let missing = || "BLASTO_TEST_NEVER_SET".to_owned();
        assert_eq!(blasto_env_get(missing()), Err(BLASTO_ENV_MISSING.into()));
        assert_eq!(blasto_env_has(missing()), Ok(false));
        for name in ["", "A=B", "A\0B"] {
            assert!(blasto_env_get(name.into()).is_err());
            assert!(blasto_env_has(name.into()).is_err());
        }
        assert!(!blasto_env_current_dir().unwrap().is_empty());
    }
}

// Inspect the message a Worker would get.
#[cfg(test)]
#[allow(dead_code)]
mod worker {
    use crate::json::quoted;

    include!("env.rs.template");
    include!("env_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    #[test]
    fn a_worker_gets_only_the_name() {
        let message = blasto_env_get("CAFE_NAME".into()).unwrap();
        let data: serde_json::Value = serde_json::from_str(&message).unwrap();
        assert_eq!(data["module"], "env");
        assert_eq!(data["action"], "get");
        assert_eq!(data["name"], "CAFE_NAME");
        assert_eq!(blasto_env_has("CAFE_NAME".into()), Ok(false));
        let folder = blasto_env_current_dir().unwrap_err();
        assert!(folder.contains("Cloudflare Workers"));
    }
}
