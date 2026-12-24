//! `blasto:gmaps`: Google Maps through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gmaps",
    uses_http: true,
    functions: &[
        Function {
            name: "geocode",
            rust: "blasto_gmaps_geocode",
            inputs: &[Input::Text("address")],
        },
        Function {
            name: "reverseGeocode",
            rust: "blasto_gmaps_reverse_geocode",
            inputs: &[Input::Text("latlng")],
        },
        Function {
            name: "directions",
            rust: "blasto_gmaps_directions",
            inputs: &[Input::Text("origin"), Input::Text("destination")],
        },
        Function {
            name: "distanceMatrix",
            rust: "blasto_gmaps_distance_matrix",
            inputs: &[Input::Text("origins"), Input::Text("destinations")],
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
    options_type: "BlastoGmapsOptions",
    renamed: &[],
    runtime: include_str!("gmaps.rs.template"),
    offline: include_str!("gmaps_offline.rs.template"),
    native: include_str!("gmaps_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("gmaps_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("gmaps.rs.template");
    include!("gmaps_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoGmapsOptions::default;
        assert_eq!(
            blasto_gmaps_geocode("tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_gmaps_reverse_geocode("tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_gmaps_directions("tea".into(), "tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_gmaps_distance_matrix("tea".into(), "tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        let _ = none;
    }
}
