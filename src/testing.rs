//! Run generated test cases in a separate process. Only run trusted sources.
use crate::backend::{compile, Failure, Scratch};
use crate::frontend::Translation;
use crate::{interop, Options};
use std::env;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(5);
const OUTPUT_LIMIT: u64 = 1024 * 1024;

const WASI_RUNNER: &str = r#"
if (parseInt(process.versions.node, 10) < 22) throw Error('WASI tests require Node.js 22+');
const { WASI } = require('node:wasi');
const wasi = new WASI({ version: 'preview1', args: [], env: {}, preopens: {} });
const wasm = new WebAssembly.Module(require('node:fs').readFileSync(process.argv[1]));
process.exitCode = wasi.start(new WebAssembly.Instance(wasm, wasi.getImportObject()));
"#;

#[derive(Debug, PartialEq, Eq)]
pub struct TestResult {
    pub passed: bool,
    pub got: String,
    pub want: String,
}

pub struct TestReport {
    pub results: Vec<TestResult>,
    /// One counter per helper in declaration order when coverage was requested.
    pub calls: Option<Vec<u64>>,
}

pub fn node_command() -> Result<Command, Failure> {
    let node = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(format!("node{}", env::consts::EXE_SUFFIX)))
        .find(|path| path.is_file())
        .ok_or_else(|| Failure::new("toolchain", "WASI and replay require Node.js 22+ on PATH"))?;
    let mut cmd = Command::new(node.canonicalize()?);
    clear_env(&mut cmd);
    Ok(cmd)
}

pub(crate) fn clear_env(cmd: &mut Command) {
    cmd.env_clear();
    #[cfg(windows)]
    if let Some(root) = env::var_os("SystemRoot") {
        cmd.env("SystemRoot", root);
    }
}

pub fn run(code: &Translation, opt: &Options) -> Result<TestReport, Failure> {
    let output = run_process(code, opt)?;
    if !output.status.success() {
        let err = &output.stderr;
        let detail = String::from_utf8_lossy(&err[..err.len().min(2048)]);
        let mut message = format!("test process failed ({})", output.status);
        if !detail.trim().is_empty() {
            message.push_str(": ");
            message.push_str(detail.trim());
        }
        return Err(Failure::new("runtime", message));
    }
    records(
        &output.stdout,
        code.tests.len(),
        opt.coverage.then_some(code.functions.len()),
    )
}

pub(crate) fn run_process(code: &Translation, opt: &Options) -> Result<Output, Failure> {
    if code.tests.is_empty() {
        return Err(Failure::new("no_tests", "no test cases found"));
    }
    let scratch = Scratch::new(&env::temp_dir().canonicalize()?)?;
    let artifact = compile(&scratch, code, opt, false)?;
    let mut cmd = match opt.target.as_deref() {
        None => {
            let mut native = Command::new(&artifact);
            clear_env(&mut native);
            interop::find_libraries(&mut native, &interop::libraries(code, opt)?);
            native
        }
        Some("wasm32-wasip1") => {
            let mut node = node_command()?;
            node.args(["--no-warnings", "--input-type=commonjs", "-e", WASI_RUNNER])
                .arg(&artifact);
            node
        }
        Some(_) => {
            return Err(Failure::io(
                "tests support native and wasm32-wasip1 targets",
            ))
        }
    };
    cmd.current_dir(artifact.parent().expect("compiled in scratch directory"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    execute(&mut cmd)
}

// Drain both pipes concurrently so a full stderr cannot stall stdout or vice versa.
pub(crate) fn capture(
    pipe: impl Read + Send + 'static,
) -> thread::JoinHandle<Result<Vec<u8>, Failure>> {
    thread::spawn(move || read_limited(pipe))
}

pub(crate) fn read_limited(pipe: impl Read) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    pipe.take(OUTPUT_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > OUTPUT_LIMIT {
        return Err(Failure::io("process output exceeded 1 MiB"));
    }
    Ok(bytes)
}

fn execute(cmd: &mut Command) -> Result<Output, Failure> {
    let mut child = cmd
        .spawn()
        .map_err(|e| Failure::io(&format!("cannot start tests: {e}")))?;
    let start = Instant::now();
    let stdout = capture(child.stdout.take().expect("piped stdout"));
    let stderr = capture(child.stderr.take().expect("piped stderr"));
    let status = loop {
        let failure = match child.try_wait() {
            Ok(Some(status)) if stdout.is_finished() && stderr.is_finished() => break status,
            Ok(_) if start.elapsed() < TIMEOUT => {
                thread::sleep(Duration::from_millis(5));
                continue;
            }
            Ok(_) => Failure::new("runtime", "test execution timed out after 5 seconds"),
            Err(e) => e.into(),
        };
        let _ = child.kill();
        let _ = child.wait();
        return Err(failure);
    };
    let reader_failed = |_| Failure::io("error collecting test output");
    Ok(Output {
        status,
        stdout: stdout.join().map_err(reader_failed)??,
        stderr: stderr.join().map_err(reader_failed)??,
    })
}

pub(crate) fn records(
    bytes: &[u8],
    count: usize,
    helpers: Option<usize>,
) -> Result<TestReport, Failure> {
    let malformed = || Failure::io("malformed test output");
    let text = std::str::from_utf8(bytes).map_err(|_| malformed())?;
    let mut results = Vec::new();
    let mut lines = text.lines();
    for line in lines.by_ref().take(count) {
        let mut fields = line.split('\t');
        let index = fields.next().ok_or_else(malformed)?;
        let passed = fields
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(malformed)?;
        let got = fields.next().ok_or_else(malformed)?;
        let want = fields.next().ok_or_else(malformed)?;
        if index != results.len().to_string()
            || fields.next().is_some()
            || got.is_empty()
            || want.is_empty()
            // All current test values are integers, booleans or strings, with unambiguous Debug output.
            || passed != (got == want)
            || line.chars().any(|c| c.is_control() && c != '\t')
        {
            return Err(malformed());
        }
        results.push(TestResult {
            passed,
            got: got.into(),
            want: want.into(),
        });
    }
    let calls = if let Some(helpers) = helpers {
        let mut fields = lines.next().ok_or_else(malformed)?.split('\t');
        if fields.next() != Some("coverage") {
            return Err(malformed());
        }
        let values = fields
            .map(|s| s.parse::<u64>().map_err(|_| malformed()))
            .collect::<Result<Vec<_>, _>>()?;
        if values.len() != helpers {
            return Err(malformed());
        }
        Some(values)
    } else {
        None
    };
    if results.len() != count || lines.next().is_some() || !text.ends_with('\n') {
        return Err(Failure::io("incomplete or unexpected test results"));
    }
    Ok(TestReport { results, calls })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_debug_values_and_mismatches() {
        let cases = records(b"0\ttrue\t1\t1\n1\tfalse\t\"a\\tb\"\t\"c\"\n", 2, None)
            .unwrap()
            .results;
        assert!(cases[0].passed);
        assert!(!cases[1].passed);
        assert_eq!(cases[1].got, r#""a\tb""#);
        assert_eq!(cases[1].want, r#""c""#);
    }

    #[test]
    fn rejects_bad_or_incomplete_results() {
        for output in [
            "",
            "1\ttrue\t1\t1\n",
            "0\ttrue\t1\t1",
            "0\toops\t1\t1\n",
            "0\ttrue\t1\t2\n",
            "0\tfalse\t1\t1\n",
            "0\ttrue\t\t1\n",
            "0\ttrue\t1\t1\textra\n",
        ] {
            assert!(records(output.as_bytes(), 1, None).is_err());
        }
        assert!(records(b"0\ttrue\t1\t1\n0\ttrue\t1\t1\n", 2, None).is_err());
        assert!(records(b"0\ttrue\t1\t1\n", 2, None).is_err());
    }

    #[test]
    fn coverage_requires_exactly_one_counter_per_helper() {
        let sample = b"0\ttrue\t1\t1\ncoverage\t0\t3\n";
        assert_eq!(records(sample, 1, Some(2)).unwrap().calls, Some(vec![0, 3]));
        for count in [None, Some(1), Some(3)] {
            assert!(records(sample, 1, count).is_err());
        }
        for suffix in [
            "",
            "other\t1\n",
            "coverage\tbad\n",
            "coverage\t1\ncoverage\t2\n",
        ] {
            let output = format!("0\ttrue\t1\t1\n{suffix}");
            assert!(records(output.as_bytes(), 1, Some(1)).is_err());
        }
    }
}
