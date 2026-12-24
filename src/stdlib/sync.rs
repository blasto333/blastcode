//! `blasto:sync`: values that every thread of one program shares, through
//! Rust's own `std::sync`.
use super::{Function, Input, Module};

const NAME: &[Input] = &[Input::Text("name")];
const VALUE: &[Input] = &[Input::Text("name"), Input::Text("value")];

pub(super) static MODULE: Module = Module {
    name: "sync",
    uses_http: false,
    functions: &[
        Function {
            name: "set",
            rust: "blasto_sync_set",
            inputs: VALUE,
        },
        Function {
            name: "get",
            rust: "blasto_sync_get",
            inputs: NAME,
        },
        Function {
            name: "has",
            rust: "blasto_sync_has",
            inputs: NAME,
        },
        Function {
            name: "remove",
            rust: "blasto_sync_remove",
            inputs: NAME,
        },
        Function {
            name: "add",
            rust: "blasto_sync_add",
            // The amount is a number. Rust checks that it is an i64.
            inputs: &[Input::Text("name"), Input::Text("amount")],
        },
        Function {
            name: "swap",
            rust: "blasto_sync_swap",
            inputs: VALUE,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("exists", "has"),
        ("del", "remove"),
        ("delete", "remove"),
        ("incr", "add"),
        ("increment", "add"),
        ("exchange", "swap"),
    ],
    runtime: include_str!("sync.rs.template"),
    offline: include_str!("sync_offline.rs.template"),
    native: include_str!("sync_native.rs.template"),
    crates: "",
    // Cloudflare runs many copies of a Worker and stops them at any time, so
    // no memory is shared by every visit.
    worker: None,
};

// Run the same code that goes into every native program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("sync.rs.template");
    include!("sync_native.rs.template");

    // Tests share one store too, so each test uses names of its own.
    #[test]
    fn a_value_can_be_saved_read_swapped_and_removed() {
        let name = || "menu".to_owned();
        let done = || Ok("OK".to_owned());
        let missing = || Err(BLASTO_SYNC_MISSING.to_owned());
        assert_eq!(blasto_sync_get(name()), missing());
        assert_eq!(blasto_sync_has(name()), Ok(false));
        assert_eq!(blasto_sync_swap(name(), "Tea".into()), Ok(String::new()));
        assert_eq!(blasto_sync_swap(name(), "Cake".into()), Ok("Tea".into()));
        assert_eq!(blasto_sync_get(name()), Ok("Cake".into()));
        assert_eq!(blasto_sync_set(name(), String::new()), done());
        assert_eq!(blasto_sync_get(name()), Ok(String::new()));
        assert_eq!(blasto_sync_has(name()), Ok(true));
        for _ in 0..2 {
            assert_eq!(blasto_sync_remove(name()), done());
            assert_eq!(blasto_sync_has(name()), Ok(false));
        }
    }

    #[test]
    fn threads_never_lose_a_count() {
        let threads: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..500 {
                        blasto_sync_add("visits".into(), 1).unwrap();
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(blasto_sync_get("visits".into()), Ok("4000".into()));
        assert_eq!(blasto_sync_add("visits".into(), -4001), Ok("-1".into()));
    }

    #[test]
    fn a_failed_sum_keeps_the_old_value() {
        let name = || "sum".to_owned();
        for (value, amount, reason) in [
            ("tea", 1, "the value is not a whole number"),
            ("1.5", 1, "the value is not a whole number"),
            ("", 1, "the value is not a whole number"),
            ("9223372036854775807", 1, "the total is too large"),
            ("-9223372036854775808", -1, "the total is too large"),
        ] {
            blasto_sync_set(name(), value.into()).unwrap();
            assert_eq!(blasto_sync_add(name(), amount), Err(reason.into()));
            assert_eq!(blasto_sync_get(name()), Ok(value.into()));
        }
    }

    #[test]
    fn names_and_values_have_a_limit() {
        for name in [String::new(), "x".repeat(513)] {
            let reason = blasto_sync_get(name).unwrap_err();
            assert_eq!(reason, "use a name of 1 to 512 bytes");
        }
        let large = "x".repeat(BLASTO_SYNC_LIMIT + 1);
        let name = || "large".to_owned();
        assert!(blasto_sync_set(name(), large.clone()).is_err());
        assert!(blasto_sync_swap(name(), large).is_err());
        assert_eq!(blasto_sync_has(name()), Ok(false));

        // Fill a separate store, so the other tests keep their room.
        let names = (0..BLASTO_SYNC_NAMES).map(|n| (n.to_string(), "1".to_owned()));
        let mut values = names.collect();
        let mut change = |name: &str, call| blasto_sync_change(&mut values, name.into(), call);
        assert!(change("new", BlastoSyncCall::Add(1)).is_err());
        assert!(change("new", BlastoSyncCall::Set("a".into())).is_err());
        assert!(change("new", BlastoSyncCall::Swap("a".into())).is_err());
        assert_eq!(change("0", BlastoSyncCall::Add(1)), Ok("2".into()));
        assert_eq!(change("0", BlastoSyncCall::Remove), Ok("OK".into()));
        assert_eq!(change("new", BlastoSyncCall::Add(1)), Ok("1".into()));
    }
}
