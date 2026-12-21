//! Exercise the real CLI with an offline stand-in for Wrangler.
use std::process::Command;

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn local_d1_isolates_wrangler_and_cleans_up_even_on_failure() {
    use std::fs;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    use std::path::{Path, PathBuf};

    struct Work(PathBuf);
    impl Drop for Work {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let dir = std::env::temp_dir().join(format!("blasto d1 {}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let work = Work(dir.canonicalize().unwrap());
    let dir = &work.0;
    let wrangler = dir.join("wrangler");
    fs::write(
        &wrangler,
        r#"#!/bin/sh
set -e
[ -z "$CLOUDFLARE_API_TOKEN$NODE_OPTIONS$WRANGLER_CONFIG" ]
[ "$WRANGLER_SEND_METRICS" = false ] && [ "$WRANGLER_SEND_ERROR_REPORTS" = false ] || exit 1
[ "$HOME" = "$PWD" ] && [ "$TMPDIR" = "$PWD" ] && [ "$PWD" != "$PATH" ] || exit 1
[ -f wrangler.json ] && [ -s query.sql ] || exit 1
printf '%s\n' "$@" > "$PATH/args"
printf '%s\n' "$PWD" > "$PATH/scratch"
if [ -f "$PATH/fail" ]; then
    echo private-error >&2
    echo private-data
    exit 1
fi
printf '%s\n' '[{"success":true,"results":[]},{"success":true,"results":[{"key":"menu-1","body":"[{\"name\":\"Tea\"}]"}]}]'
"#,
    )
    .unwrap();
    fs::set_permissions(&wrangler, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(dir.join("menu.json"), r#"[{"name":"Tea"}]"#).unwrap();
    let run = |operation| {
        let result = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(dir)
            .env_clear()
            .env("PATH", std::env::join_paths([Path::new("."), dir]).unwrap())
            .env("TMPDIR", dir)
            .env("CLOUDFLARE_API_TOKEN", "fixture")
            .env("NODE_OPTIONS", "fixture")
            .env("WRANGLER_CONFIG", "fixture")
            .args([
                "d1",
                operation,
                "cafe",
                "menu-1",
                "--local",
                "--persist-to",
                "my state",
            ])
            .stdin(fs::File::open(dir.join("menu.json")).unwrap())
            .output()
            .unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("args")).unwrap(),
            format!("d1\nexecute\nBLASTO\n--local\n--json\n--config\nwrangler.json\n--file\nquery.sql\n--persist-to\n{}/my state\n", dir.display())
        );
        let scratch = fs::read_to_string(dir.join("scratch")).unwrap();
        let scratch = Path::new(scratch.trim_end());
        assert_eq!(scratch.parent(), Some(dir.as_path()));
        assert!(!scratch.exists());
        result
    };
    let pushed = run("push");
    assert!(pushed.status.success(), "{pushed:?}");
    assert_eq!(pushed.stdout, b"Saved to local D1.\n");
    assert!(pushed.stderr.is_empty());

    fs::write(dir.join("fail"), "").unwrap();
    fs::remove_file(dir.join("scratch")).unwrap();
    let failed = run("pull");
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    let message = String::from_utf8(failed.stderr).unwrap();
    assert!(message.contains("local D1 failed") && !message.contains("private"));
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn unsupported_systems_reject_push_before_reading_input() {
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .args(["d1", "push", "cafe", "menu-1", "--local"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("requires Linux or macOS"));
}
