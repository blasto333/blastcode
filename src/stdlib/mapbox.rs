//! `blasto:mapbox`: Mapbox through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "mapbox",
    uses_http: true,
    functions: &[
        Function {
            name: "geocode",
            rust: "blasto_mapbox_geocode",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "reverseGeocode",
            rust: "blasto_mapbox_reverse_geocode",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "directions",
            rust: "blasto_mapbox_directions",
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
    options_type: "BlastoMapboxOptions",
    renamed: &[],
    runtime: include_str!("mapbox.rs.template"),
    offline: include_str!("mapbox_offline.rs.template"),
    native: include_str!("mapbox_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("mapbox_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("mapbox.rs.template");
    include!("mapbox_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoMapboxOptions::default;
        assert_eq!(
            blasto_mapbox_geocode("Tea shop".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_mapbox_geocode("bad/id".into(), none())
            .unwrap_err()
            .contains("path value"));
        assert_eq!(
            blasto_mapbox_reverse_geocode("Tea shop".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_mapbox_reverse_geocode("bad/id".into(), none())
            .unwrap_err()
            .contains("path value"));
        assert_eq!(
            blasto_mapbox_directions("Tea shop".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_mapbox_directions("bad/id".into(), none())
            .unwrap_err()
            .contains("path value"));
        let _ = none;
    }
}
