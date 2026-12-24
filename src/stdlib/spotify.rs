//! `blasto:spotify`: Spotify through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "spotify",
    uses_http: true,
    functions: &[
        Function {
            name: "getTrack",
            rust: "blasto_spotify_get_track",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "search",
            rust: "blasto_spotify_search",
            inputs: &[Input::Text("q")],
        },
        Function {
            name: "getPlaylist",
            rust: "blasto_spotify_get_playlist",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getMe",
            rust: "blasto_spotify_get_me",
            inputs: &[],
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
    options_type: "BlastoSpotifyOptions",
    renamed: &[],
    runtime: include_str!("spotify.rs.template"),
    offline: include_str!("spotify_offline.rs.template"),
    native: include_str!("spotify_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("spotify_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("spotify.rs.template");
    include!("spotify_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoSpotifyOptions::default;
        assert_eq!(
            blasto_spotify_get_track("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_spotify_get_track("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_spotify_search("tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_spotify_get_playlist("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_spotify_get_playlist("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_spotify_get_me(none()).unwrap_err(),
            "the network is off in tests"
        );
        let _ = none;
    }
}
