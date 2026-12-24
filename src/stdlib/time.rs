//! `blasto:time`: dates and the clock through chrono or JavaScript's `Date`.
use super::{Function, Input, Module, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "time",
    uses_http: false,
    functions: &[
        Function {
            name: "nowIso",
            rust: "blasto_time_now_iso",
            inputs: &[],
        },
        Function {
            name: "nowUnixMs",
            rust: "blasto_time_now_unix_ms",
            inputs: &[],
        },
        Function {
            name: "formatUtc",
            rust: "blasto_time_format_utc",
            inputs: &[Input::Text("unixMs"), Input::Text("pattern")],
        },
        Function {
            name: "parseIso",
            rust: "blasto_time_parse_iso",
            inputs: &[Input::Text("isoText")],
        },
        Function {
            name: "sleepMs",
            rust: "blasto_time_sleep_ms",
            // The one number in this list. Rust checks that it is a u32.
            inputs: &[Input::Text("ms")],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("now", "nowUnixMs"),
        ("format", "formatUtc"),
        ("parse", "parseIso"),
        ("sleep", "sleepMs"),
    ],
    runtime: include_str!("time.rs.template"),
    offline: include_str!("time_offline.rs.template"),
    native: include_str!("time_native.rs.template"),
    crates: include_str!("time.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("time_worker.rs.template"),
        javascript: include_str!("time_worker.mjs.template"),
    }),
};

// Compile the same checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("time.rs.template");
    include!("time_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_time_needs_every_part_in_range() {
        for (text, time) in [
            ("2026-12-23", "2026-12-23T00:00:00Z"),
            ("2026-12-23T09:30:00Z", "2026-12-23T09:30:00Z"),
            ("2024-02-29T23:59:59.5+05:30", "2024-02-29T23:59:59.5+05:30"),
            ("2000-02-29", "2000-02-29T00:00:00Z"),
            (
                "2026-12-23T09:30:00.123456789-08:00",
                "2026-12-23T09:30:00.123456789-08:00",
            ),
        ] {
            let data = message(blasto_time_parse_iso(text.into()));
            assert_eq!(data["module"], "time");
            assert_eq!(data["action"], "parseIso");
            assert_eq!(data["text"], time);
        }
        for text in [
            "",
            "today",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-00-10",
            "2026-13-10",
            "2026-12-00",
            "26-12-2026",
            "2026-12-23T09:30",
            "2026-12-23T09:30:00",
            "2026-12-23 09:30:00Z",
            "2026-12-23T24:00:00Z",
            "2026-12-23T09:60:00Z",
            "2026-12-23T09:30:60Z",
            "2026-12-23T09:30:00.Z",
            "2026-12-23T09:30:00.1234567890Z",
            "2026-12-23T09:30:00+0530",
            "2026-12-23T09:30:00+24:00",
            "2026-12-23T09:30:00Z ",
            "2026-12-2\u{e9}",
        ] {
            let reason = blasto_time_parse_iso(text.into()).unwrap_err();
            assert_eq!(reason, BLASTO_TIME_ISO, "{text}");
        }
    }

    #[test]
    fn a_pattern_uses_codes_that_work_everywhere() {
        let format = |ms: &str, pattern: &str| blasto_time_format_utc(ms.into(), pattern.into());
        let data = message(format("-5", "%Y-%m-%d %H:%M:%S %a %A %b %B 100%%"));
        assert_eq!(data["action"], "formatUtc");
        assert_eq!(data["ms"], -5);
        assert_eq!(data["text"], "%Y-%m-%d %H:%M:%S %a %A %b %B 100%%");
        for pattern in ["%", "%Y %", "%q", "%-d", "a\0b", &"x".repeat(1025)] {
            assert!(format("0", pattern).unwrap_err().contains("pattern"));
        }
        assert!(format("253402300799999", "%Y").is_ok());
        for ms in ["", "1.5", "noon", "253402300800000", "-62167219200001"] {
            assert!(format(ms, "%Y").unwrap_err().contains("milliseconds"));
        }
    }

    #[test]
    fn the_clock_and_a_wait_take_no_text() {
        assert_eq!(message(blasto_time_now_iso())["action"], "nowIso");
        assert_eq!(message(blasto_time_now_unix_ms())["action"], "nowUnixMs");
        assert_eq!(message(blasto_time_sleep_ms(30_000))["ms"], 30_000);
        assert!(blasto_time_sleep_ms(30_001).is_err());
    }
}
