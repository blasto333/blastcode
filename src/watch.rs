// Shared by the compiler and the generated localhost server.
use std::cell::Cell;
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const CONNECTION_LIMIT: usize = 64;

pub fn threads(value: &str) -> Result<usize, &'static str> {
    value
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=CONNECTION_LIMIT).contains(n) && value.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("expected --threads followed by a whole number from 1 to 64")
}

pub fn check_threads(threads: usize, live_hotfix: bool) -> Result<(), &'static str> {
    if live_hotfix && threads > 1 {
        return Err(
            "--live-hotfix requires a single server thread. Omit --threads or use --threads 1",
        );
    }
    Ok(())
}

pub fn budget(value: &str) -> Result<u32, &'static str> {
    value
        .parse::<u32>()
        .ok()
        .filter(|&ms| ms > 0 && value.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("expected --watch-ms followed by a positive integer up to 4294967295")
}

static WATCH: OnceLock<Mutex<Watch>> = OnceLock::new();
thread_local! {
    static ACTIVE: Cell<Option<&'static str>> = const { Cell::new(None) };
}

// Only declared handlers and fixed event names are keys. A busy route must
// not crowd out another route or hide a different kind of failure.
#[derive(Default)]
struct Reports(HashMap<(&'static str, &'static str), (Instant, u8)>);

impl Reports {
    fn allow(&mut self, handler: &'static str, event: &'static str, now: Instant) -> bool {
        let slot = self.0.entry((handler, event)).or_insert((now, 0));
        if now.duration_since(slot.0) >= Duration::from_secs(60) {
            *slot = (now, 0);
        }
        if slot.1 >= 10 {
            return false;
        }
        slot.1 += 1;
        true
    }
}

fn report(handler: &'static str, event: &'static str, extra: &str) {
    static LIMIT: OnceLock<Mutex<Reports>> = OnceLock::new();
    let limit = LIMIT.get_or_init(Mutex::default);
    if !limit
        .try_lock()
        .is_ok_and(|mut r| r.allow(handler, event, Instant::now()))
    {
        return;
    }
    // Handler names are compiler-checked ASCII identifiers. Never log request
    // paths, arguments, panic payloads or response bodies.
    let _ = writeln!(
        std::io::stderr(),
        r#"{{"schema":"blasto.watch.v1","event":"{event}","handler":"{handler}"{extra}}}"#
    );
}

pub fn start(budget: Option<u32>) {
    if let Some(ms) = budget {
        let _ = WATCH.set(Mutex::new(Watch::new(ms)));
    }
    // catch_unwind runs after the panic hook. Keep handler failures private
    // even when monitoring is off, without hiding non-handler panics.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // The hook also sees panics caught inside an interactive trial, even
        // when the original calculation supplies a successful response.
        if let Some(handler) = ACTIVE.get() {
            if WATCH.get().is_some() {
                report(handler, "panic", "");
            }
        } else {
            previous(info);
        }
    }));
}

pub fn observe(
    identify: impl FnOnce() -> Option<&'static str>,
    handle: impl FnOnce() -> Result<String, u16>,
) -> Result<String, u16> {
    let Some(handler) = identify() else {
        return handle();
    };
    // Dispatch is synchronous. Do not carry thread-local context over an await.
    ACTIVE.set(Some(handler));
    let timing = WATCH.get().map(|watch| (watch, Instant::now()));
    let result = handle();
    ACTIVE.set(None);
    let Some((watch, start)) = timing else {
        return result;
    };
    let elapsed = start.elapsed();
    if let Ok(mut watch) = watch.lock() {
        watch.record(handler, matches!(result, Err(500)), elapsed, report);
    }
    result
}

struct Watch {
    ms: u32,
    failures: HashMap<&'static str, u8>,
}

impl Watch {
    fn new(ms: u32) -> Self {
        Self {
            ms,
            failures: HashMap::new(),
        }
    }

    fn record(
        &mut self,
        handler: &'static str,
        failed: bool,
        elapsed: Duration,
        mut emit: impl FnMut(&'static str, &'static str, &str),
    ) {
        // Only declared handlers can be keys. Emit once per uninterrupted streak.
        let count = self.failures.entry(handler).or_default();
        if failed {
            *count = count.saturating_add(1);
            if *count == 3 {
                emit(handler, "repeated_500", r#","count":3"#);
            }
        } else {
            *count = 0;
        }
        if elapsed > Duration::from_millis(self.ms.into()) {
            emit(
                handler,
                "slow",
                &format!(
                    r#","elapsed_us":{},"budget_ms":{}"#,
                    elapsed.as_micros(),
                    self.ms
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noisy_handler_cannot_flood_stderr_or_hide_another_event() {
        let mut reports = Reports::default();
        let start = Instant::now();
        for _ in 0..10 {
            assert!(reports.allow("seats", "panic", start));
        }
        assert!(!reports.allow("seats", "panic", start + Duration::from_secs(59)));
        assert!(reports.allow("seats", "slow", start));
        assert!(reports.allow("tickets", "panic", start));
        assert!(reports.allow("seats", "panic", start + Duration::from_secs(60)));
    }

    #[test]
    fn requires_positive_decimal_milliseconds() {
        for invalid in ["", "0", "-1", "+1", "1.5", " 2", "2 ", "4294967296"] {
            assert!(budget(invalid).is_err());
        }
        assert_eq!(budget("500"), Ok(500));
    }

    #[test]
    fn synthetic_duration_is_over_budget_only_after_the_limit() {
        let mut watch = Watch::new(500);
        let mut events = Vec::new();
        for us in [499_999, 500_000, 500_001] {
            watch.record(
                "greet",
                false,
                Duration::from_micros(us),
                |handler, event, extra| {
                    events.push(format!("{handler} {event}{extra}"));
                },
            );
        }
        assert_eq!(
            events,
            [r#"greet slow,"elapsed_us":500001,"budget_ms":500"#]
        );
    }
}
