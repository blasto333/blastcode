//! A compiler-generated hook identifies one arithmetic failure on both targets.
//! Timeouts, compiler errors and arbitrary nonzero exits never become evidence.
use crate::backend::Failure;
use crate::frontend::{self, FixProbe, Translation};
use crate::generation::{after_literal, direct_call};
use crate::replay::cross_check;
use crate::testing::{self, TestResult};
use crate::Options;

fn runtime() -> Failure {
    Failure::new(
        "runtime",
        "could not verify one arithmetic failure in a direct test of the selected helper",
    )
}

fn marker(stderr: &[u8]) -> Option<(usize, usize, &'static str)> {
    let message = std::str::from_utf8(stderr).ok()?.strip_suffix('\n')?;
    let mut fields = message.strip_prefix("BLASTO_ARITHMETIC\t")?.split('\t');
    let index = fields.next()?.parse().ok()?;
    let line = fields.next()?.parse().ok()?;
    let reason = match fields.next()? {
        "divide" => "division by zero",
        "remainder" => "remainder by zero",
        "add" => "addition overflow",
        "subtract" => "subtraction overflow",
        "multiply" => "multiplication overflow",
        "divide_overflow" => "division overflow",
        "remainder_overflow" => "remainder overflow",
        "negate" => "negation overflow",
        _ => return None,
    };
    fields.next().is_none().then_some((index, line, reason))
}

pub(super) fn baseline(
    source: &str,
    program: &Translation,
    selected: Option<&str>,
) -> Result<(Vec<TestResult>, Option<usize>), Failure> {
    let mut options = Options {
        release: true,
        ..Options::default()
    };
    let native = testing::run_process(program, &options)?;
    options.target = Some("wasm32-wasip1".into());
    let wasm = testing::run_process(program, &options)?;
    if native.status.success() && wasm.status.success() {
        if !native.stderr.is_empty() || !wasm.stderr.is_empty() {
            return Err(runtime());
        }
        let results = testing::records(&native.stdout, program.tests.len(), None)?.results;
        if testing::records(&wasm.stdout, program.tests.len(), None)?.results != results {
            return Err(Failure::new(
                "target_mismatch",
                "native and WASI test results differ",
            ));
        }
        return Ok((results, None));
    }
    if native.status.code() != Some(74)
        || wasm.status.code() != Some(74)
        || native.stderr != wasm.stderr
        || native.stdout != wasm.stdout
    {
        return Err(runtime());
    }
    let (index, line, reason) = marker(&native.stderr).ok_or_else(runtime)?;
    let case = program.tests.get(index).ok_or_else(runtime)?;
    let mut helpers = program
        .functions
        .iter()
        .filter(|f| f.pure && selected.is_none_or(|name| f.name == name));
    let (Some(helper), None) = (helpers.next(), helpers.next()) else {
        return Err(runtime());
    };
    if helper.body.is_empty()
        || helper.rust_line != line
        || !direct_call(&case.expr, &helper.name)
        || after_literal(&case.want) != Some("")
        || frontend::validate_replacement(&source[helper.body.clone()]).is_err()
    {
        return Err(runtime());
    }
    let prefix = if index == 0 && native.stdout.is_empty() {
        Vec::new()
    } else {
        testing::records(&native.stdout, index, None)?.results
    };
    // Run every other test before asking a model. A second crash stops here.
    // Both copies evaluate the exact literal with its original type. Candidate
    // verification always re-runs the full, unmodified tests and all oracles.
    let rest = frontend::translate_fix(source, FixProbe::Skip(index))?;
    let mut baseline = cross_check(&rest).map_err(|_| runtime())?;
    if baseline[..index] != prefix || !baseline[index].passed {
        return Err(runtime());
    }
    baseline[index].passed = false;
    baseline[index].got = format!("runtime error: {reason}");
    Ok((baseline, Some(index)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_a_complete_known_hook_record() {
        assert_eq!(
            marker(b"BLASTO_ARITHMETIC\t2\t4\tdivide\n"),
            Some((2, 4, "division by zero"))
        );
        for (reason, message) in [
            ("remainder", "remainder by zero"),
            ("add", "addition overflow"),
            ("subtract", "subtraction overflow"),
            ("multiply", "multiplication overflow"),
            ("divide_overflow", "division overflow"),
            ("remainder_overflow", "remainder overflow"),
            ("negate", "negation overflow"),
        ] {
            let record = format!("BLASTO_ARITHMETIC\t0\t1\t{reason}\n");
            assert_eq!(marker(record.as_bytes()), Some((0, 1, message)));
        }
        for invalid in [
            "",
            "attempt to divide by zero\n",
            "BLASTO_ARITHMETIC\t2\t4\tdivide",
            "BLASTO_ARITHMETIC\t2\t4\tother\n",
            "BLASTO_ARITHMETIC\t2\t4\tdivide\textra\n",
            "BLASTO_ARITHMETIC\t2\t4\tdivide\nmore\n",
            "BLASTO_ARITHMETIC\t-1\t4\tdivide\n",
            "BLASTO_ARITHMETIC\t2\tline\tdivide\n",
        ] {
            assert_eq!(marker(invalid.as_bytes()), None);
        }
    }
}
