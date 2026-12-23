//! From the repository root, with a local Blasto binary and an existing .scratch/ directory
//!     rustc --edition=2021 src/job_084.rs -o .scratch/job_084_check
//!     .scratch/job_084_check path/to/blasto

use std::env;
use std::fs;
use std::process::Command;

fn main() -> std::io::Result<()> {
    let bin = fs::canonicalize(env::args_os().nth(1).expect("supply a local Blasto binary"))?;
    let dir = env::current_dir()?.join(format!(".scratch/callback-{}", std::process::id()));
    fs::create_dir(&dir)?;
    fs::create_dir(dir.join("lib"))?;
    fs::write(
        dir.join("main.blasto"),
        concat!(
            "import { selected } from \"./lib/labels.blasto\";\r\n",
            "function main(): void { console.log(selected()); }\r\n",
        ),
    )?;

    // The quoted name is a decoy. Mark the callback before counting Unicode scalars.
    let marked = [
        "// é 🍵 after import",
        "export function selected(): u32 {",
        "    // labelSize is also a string below",
        r#"    return ["Café 🍵", "labelSize"].filter(  ^labelSize ).length;"#,
        "}",
        "export function labelSize(s: string): u32 { return s.length; }",
        "",
    ]
    .join("\r\n");
    let (before, after) = marked.split_once('^').unwrap();
    let line = before.lines().count();
    let column = before.lines().last().unwrap().chars().count() + 1;
    fs::write(dir.join("lib/labels.blasto"), format!("{before}{after}"))?;

    let location = format!("lib/labels.blasto:{line}:{column}");
    for args in [
        &["check", "main.blasto"][..],
        &["check", "main.blasto", "--json"],
        &["build", "main.blasto"],
        &["build", "main.blasto", "--target", "wasm32-wasip1"],
    ] {
        let output = Command::new(&bin)
            .current_dir(&dir)
            .env("TMPDIR", &dir)
            .args(args)
            .output()?;
        assert_eq!(output.status.code(), Some(1), "{args:?} {output:?}");
        let report = if args.contains(&"--json") {
            let json = String::from_utf8(output.stdout).unwrap();
            // Match the compact location fields printed together by Failure::json_extra.
            let fields = format!(r#""file":"lib/labels.blasto","line":{line},"column":{column},"#);
            assert!(json.contains(&fields), "{args:?} {json}");
            json
        } else {
            let text = String::from_utf8(output.stderr).unwrap();
            assert!(text.starts_with(&format!("blasto: {location}: parse: ")), "{args:?} {text}");
            text
        };
        assert!(report.contains("returns boolean") && report.contains("`labelSize`"), "{report}");
    }
    fs::remove_dir_all(&dir)?;
    println!("Terminal, JSON and both build targets identified labelSize at {location}");
    Ok(())
}
