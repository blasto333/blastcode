//! Offline tests, failure reproduction and saved-fix verification in a disposable local container.
//! No project mounts, host credentials, source filenames or live model access.
use crate::backend::{self, Failure, Scratch};
use crate::{hidden, testing, Options};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const IMAGE: &str = include_str!("isolate-image.txt").trim_ascii_end();
const WORKER: &str = include_str!("isolated.cjs");
const SOURCE_LIMIT: u64 = 256 * 1024;
const REPLY_LIMIT: u64 = 16 * 1024;

fn unavailable(message: impl Into<String>) -> Failure {
    Failure::new("isolation", message)
}

fn frame(source: &Path, reply: Option<&Path>, hidden: Option<&Path>) -> Result<Vec<u8>, Failure> {
    let mut data = vec![0; 8];
    for (index, (file, limit)) in [
        (Some(source), SOURCE_LIMIT),
        (reply, REPLY_LIMIT),
        (hidden, hidden::LIMIT),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(file) = file else { continue };
        if !fs::metadata(file)?.is_file() {
            return Err(unavailable(
                "expected regular files for isolated verification",
            ));
        }
        let size = fs::File::open(file)?
            .take(limit + 1)
            .read_to_end(&mut data)?;
        if size as u64 > limit {
            return Err(unavailable(
                "limit the source to 256 KiB and each additional input to 16 KiB",
            ));
        }
        if index < 2 {
            data[index * 4..index * 4 + 4].copy_from_slice(&(size as u32).to_le_bytes());
        }
    }
    Ok(data)
}

fn local_socket(host: Option<&str>, context: Option<&str>) -> Result<String, Failure> {
    let host = host.unwrap_or("unix:///var/run/docker.sock");
    if !host.starts_with("unix:///") || context.is_some_and(|c| !matches!(c, "" | "default")) {
        return Err(unavailable(
            "use a local Docker Unix socket without a custom DOCKER_CONTEXT",
        ));
    }
    Ok(host.into())
}

// Use an empty Docker configuration so credentials and configured proxy
// variables cannot be injected into the container. Never pull at runtime.
fn docker(host: &str, work: &Path) -> Command {
    let mut cmd = Command::new("docker");
    cmd.env_clear()
        .env("PATH", env::var_os("PATH").unwrap_or_default())
        .env("HOME", work)
        .arg("--config")
        .arg(work)
        .args(["--host", host]);
    cmd
}

fn mount(path: &Path, destination: &str) -> Result<String, Failure> {
    let path = path
        .to_str()
        .filter(|p| !p.contains([',', '"', '\n', '\r']))
        .ok_or_else(|| {
            unavailable("move the SDK to a path without commas, quotes or line breaks")
        })?;
    Ok(format!(
        "type=bind,source={path},target={destination},readonly"
    ))
}

fn container(
    host: &str,
    work: &Path,
    sdk: &Path,
    command: &str,
    opt: &Options,
) -> Result<Command, Failure> {
    let mut cmd = docker(host, work);
    cmd.args([
        "run",
        "--rm",
        "--init",
        "--interactive",
        "--pull=never",
        "--cidfile",
    ])
    .arg(work.join("cid"))
    .args([
        "--network=none",
        "--read-only",
        "--user=65532:65532",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--cgroupns=private",
        "--cpus=1",
        "--memory=768m",
        "--memory-swap=768m",
        "--pids-limit=128",
        "--tmpfs",
        "/tmp:rw,exec,nosuid,nodev,size=256m,mode=1777",
        "--workdir=/tmp",
        "--env=HOME=/tmp",
        "--mount",
    ])
    .arg(mount(&sdk.join("bin/blasto"), "/sdk/bin/blasto")?)
    .arg("--mount")
    .arg(mount(&sdk.join("toolchain"), "/sdk/toolchain")?)
    .args([
        "--entrypoint=/usr/bin/timeout",
        IMAGE,
        "-k",
        "2s",
        "90s",
        "/usr/local/bin/node",
        "--input-type=commonjs",
        "-e",
        WORKER,
        "--",
        command,
        "/tmp/program.blasto",
    ]);
    if matches!(command, "fix" | "generate" | "replay") {
        if opt.reply.is_some() {
            cmd.args(["--reply", "/tmp/reply.json"]);
        }
        if opt.hidden_tests.is_some() {
            cmd.args(["--hidden-tests", "/tmp/hidden.tests"]);
        }
        if let Some(name) = &opt.function {
            if name.is_empty()
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || name.starts_with(|c: char| c.is_ascii_digit())
            {
                return Err(unavailable("expected a helper identifier"));
            }
            cmd.args(["--function", name]);
        }
    } else {
        if opt.coverage {
            cmd.arg("--coverage");
        }
        if opt.release {
            cmd.arg("--release");
        }
        if opt.target.is_some() {
            cmd.args(["--target", "wasm32-wasip1"]);
        }
    }
    if opt.json {
        cmd.arg("--json");
    }
    Ok(cmd)
}

fn stop_container(host: &str, work: &Path) {
    // Only address the exact container ID written by Docker to this private directory.
    if let Ok(id) = fs::read_to_string(work.join("cid")) {
        let id = id.trim();
        if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
            let Ok(mut cleanup) = docker(host, work)
                .args(["rm", "--force", id])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                match cleanup.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) if Instant::now() < deadline => {
                        thread::sleep(Duration::from_millis(20))
                    }
                    _ => {
                        let _ = cleanup.kill();
                        let _ = cleanup.wait();
                        return;
                    }
                }
            }
        }
    }
}

fn send_when_ready(
    mut reader: impl Read,
    mut writer: impl Write,
    bytes: &[u8],
) -> std::io::Result<()> {
    let mut ready = [0; 6];
    reader.read_exact(&mut ready)?;
    if &ready != b"READY\n" {
        return Err(std::io::Error::other("worker did not confirm isolation"));
    }
    writer.write_all(bytes)
}

pub fn execute(command: &str, opt: &Options) -> Result<ExitCode, Failure> {
    if !cfg!(all(
        feature = "bundled-sdk",
        target_os = "linux",
        target_arch = "x86_64"
    )) {
        return Err(unavailable(
            "--isolate requires the Linux x64 offline SDK and local Docker",
        ));
    }
    let host = local_socket(
        env::var("DOCKER_HOST").ok().as_deref(),
        env::var("DOCKER_CONTEXT").ok().as_deref(),
    )?;
    let work = Scratch::new(&env::temp_dir().canonicalize()?)?;
    let mut cmd = container(&host, &work.0, &backend::sdk_root()?, command, opt)?;
    let snapshot = || {
        frame(
            &opt.source,
            opt.reply.as_deref(),
            opt.hidden_tests.as_deref(),
        )
    };
    let input = snapshot()?;
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| unavailable(format!("cannot start local Docker: {e}")))?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let stdin = child.stdin.take().expect("piped stdin");
    let stderr = testing::capture(child.stderr.take().expect("piped stderr"));
    let exchange = thread::spawn(move || {
        let sent = send_when_ready(&mut stdout, stdin, &input);
        (sent, testing::read_limited(stdout), input)
    });
    let deadline = Instant::now() + Duration::from_secs(105);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) if exchange.is_finished() && stderr.is_finished() => break status,
            Ok(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            result => {
                let _ = child.kill();
                let _ = child.wait();
                stop_container(&host, &work.0);
                return Err(unavailable(
                    result
                        .err()
                        .map(|e| e.to_string())
                        .unwrap_or_else(|| "isolated verification timed out".into()),
                ));
            }
        }
    };
    let failed = |_| unavailable("could not collect isolated verification result");
    let err = stderr.join().map_err(failed)??;
    let (sent, output, original) = exchange.join().map_err(failed)?;
    let out = output?;
    if sent.is_err() || !matches!(status.code(), Some(0 | 1)) || (opt.json && out.is_empty()) {
        let message = String::from_utf8_lossy(&err[..err.len().min(1024)]);
        return Err(unavailable(format!(
            "isolated verification failed ({status}). {}\nCheck Docker limits and pre-pull {IMAGE}.",
            message.trim()
        )));
    }
    if snapshot()? != original {
        return Err(Failure::new(
            "stale",
            "an input changed during isolated verification",
        ));
    }
    std::io::stdout().write_all(&out)?;
    std::io::stderr().write_all(&err)?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_preserves_boundaries_and_limits_both_inputs() {
        let temp = Scratch::new(&env::temp_dir()).unwrap();
        let source = temp.0.join("source.blasto");
        let reply = temp.0.join("reply.json");
        fs::write(&source, "abc").unwrap();
        fs::write(&reply, "def").unwrap();
        let snapshot = || frame(&source, Some(&reply), None);
        let original = snapshot().unwrap();
        assert_eq!(original, b"\x03\0\0\0\x03\0\0\0abcdef");
        fs::write(&source, "abcd").unwrap();
        fs::write(&reply, "ef").unwrap();
        assert_ne!(original, snapshot().unwrap());
        fs::write(&reply, vec![0; REPLY_LIMIT as usize + 1]).unwrap();
        assert!(snapshot().is_err());
        assert!(frame(&source, None, Some(&reply)).is_err());
        fs::write(&source, vec![0; SOURCE_LIMIT as usize + 1]).unwrap();
        assert!(frame(&source, None, None).is_err());
    }

    #[test]
    fn source_waits_for_the_readiness_signal() {
        for response in ["", "READY", "ERROR\n", "DENIED\n"] {
            let mut written = Vec::new();
            assert!(send_when_ready(response.as_bytes(), &mut written, b"private").is_err());
            assert!(written.is_empty());
        }
        let mut written = Vec::new();
        send_when_ready("READY\n".as_bytes(), &mut written, b"program").unwrap();
        assert_eq!(written, b"program");
    }

    #[test]
    fn replay_sends_only_selected_inputs_and_fixed_worker_paths() {
        for with_reply in [false, true] {
            let opt = Options {
                source: "/private/cart.blasto".into(),
                function: Some("total".into()),
                reply: with_reply.then(|| "/private/saved.json".into()),
                json: true,
                ..Options::default()
            };
            let command = container(
                "unix:///var/run/docker.sock",
                Path::new("/tmp/work"),
                Path::new("/sdk"),
                "replay",
                &opt,
            )
            .unwrap();
            let args = command
                .get_args()
                .map(|a| a.to_str().unwrap())
                .collect::<Vec<_>>();
            let mut expected = vec!["replay", "/tmp/program.blasto"];
            if with_reply {
                expected.extend(["--reply", "/tmp/reply.json"]);
            }
            expected.extend(["--function", "total", "--json"]);
            assert!(args.ends_with(&expected));
            assert!(!args.iter().any(|s| s.contains("/private/")));
        }
    }

    #[test]
    fn isolate_only_uses_local_sockets_and_trusted_mounts() {
        assert!(local_socket(Some("ssh://remote"), None).is_err());
        assert!(local_socket(None, Some("remote")).is_err());
        assert!(mount(Path::new("/tmp/guest,rw"), "/sdk").is_err());
        let options = Options {
            source: "/private/never-mount-this.blasto".into(),
            reply: Some("/private/never-mount-this.json".into()),
            ..Options::default()
        };
        let command = container(
            "unix:///var/run/docker.sock",
            Path::new("/tmp/work"),
            Path::new("/sdk"),
            "fix",
            &options,
        )
        .unwrap();
        let args = command
            .get_args()
            .map(|x| x.to_string_lossy())
            .collect::<Vec<_>>();
        for required in [
            "--network=none",
            "--read-only",
            "--pull=never",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--memory=768m",
            "--cpus=1",
            "--pids-limit=128",
        ] {
            assert!(args.iter().any(|v| v == required), "{required}");
        }
        assert_eq!(
            args.iter()
                .filter(|s| s.starts_with("type=bind,") && s.ends_with(",readonly"))
                .count(),
            2
        );
        assert!(!args.iter().any(|s| s.contains("never-mount-this")));
    }
}
