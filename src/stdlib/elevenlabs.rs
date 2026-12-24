//! `blasto:elevenlabs`: ElevenLabs through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "elevenlabs",
    uses_http: true,
    functions: &[
        Function {
            name: "textToSpeech",
            rust: "blasto_elevenlabs_text_to_speech",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "listVoices",
            rust: "blasto_elevenlabs_list_voices",
            inputs: &[],
        },
        Function {
            name: "getVoice",
            rust: "blasto_elevenlabs_get_voice",
            inputs: &[Input::Text("id")],
        },
    ],
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "baseUrlEnv",
            rust: "base_url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoElevenlabsOptions",
    renamed: &[],
    runtime: include_str!("elevenlabs.rs.template"),
    offline: include_str!("elevenlabs_offline.rs.template"),
    native: include_str!("elevenlabs_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("elevenlabs_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("elevenlabs.rs.template");
    include!("elevenlabs_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoElevenlabsOptions::default;
        assert_eq!(
            blasto_elevenlabs_text_to_speech("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_elevenlabs_text_to_speech("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_elevenlabs_text_to_speech("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_elevenlabs_list_voices(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_elevenlabs_get_voice("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_elevenlabs_get_voice("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        let _ = none;
    }
}
