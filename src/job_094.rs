//! Run from the repository root with a locally built Blasto CLI.
//!     rustc --edition=2021 src/job_094.rs -o .scratch/job_094_check
//!     .scratch/job_094_check .scratch/target/debug/blasto
use std::env;
use std::fs;
use std::io;
use std::process::{self, Command};

const INPUT: &str = r#"function label(name: string, preview: boolean): string {
    if (preview) {
        if (name !== "") {
            return "name.strip()" + " → " + name.strip();
        }
    }
    return name;
}

test(label("  Café  ", true) === "name.strip() → Café");

function main(name: string, preview: boolean): void {
    console.log(label(name, preview));
}
"#;

fn main() -> io::Result<()> {
    let cli = env::args_os().nth(1).expect("pass the local Blasto executable");
    let cli = fs::canonicalize(cli)?;
    let dir = env::current_dir()?.join(format!(".scratch/job_094-{}", process::id()));
    fs::create_dir(&dir)?;
    let input = dir.join("input.blasto");
    let copy = dir.join("copy.blasto");
    fs::write(&input, INPUT)?;

    let check = |file: &str, flags: &[&str]| {
        Command::new(&cli)
            .current_dir(&dir)
            .env("TMPDIR", &dir)
            .args(["check", file, "--json"])
            .args(flags)
            .status()
    };

    // The status still describes the original error after a successful save.
    let status = check("input.blasto", &["--suggest", "--save-as", "copy.blasto"])?;
    assert_eq!(status.code(), Some(1));
    assert_eq!(fs::read(&input)?, INPUT.as_bytes());

    // Only the unquoted call follows the final plus. Compare every other byte,
    // including the matching literal before it and the test expectation after it.
    let expected = INPUT.replacen(" + name.strip();", " + name.trim();", 1);
    assert_eq!(fs::read(&copy)?, expected.as_bytes());
    assert!(check("copy.blasto", &[])?.success());
    println!("Verified {}", copy.display());
    Ok(())
}
