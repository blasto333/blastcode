use std::fs;
use std::process::Command;

#[test]
fn embedded_projects_work_outside_the_checkout() {
    let root = std::env::temp_dir().join(format!("blasto starters {}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let run = |dir: &str, args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(root.join(dir))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{dir} {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let names = ["api", "worker", "cli", "cgi", "chat", "cron"];
    let list = run(".", &["new", "--list-templates"]);
    assert_eq!(list.lines().collect::<Vec<_>>(), names);
    let bad = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(&root)
        .args(["new", "bad", "--template", "missing"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(!root.join("bad").exists());
    let message = String::from_utf8(bad.stderr).unwrap();
    assert!(message.contains("unknown template 'missing'"));
    for name in names {
        assert!(message.contains(name));
        run(".", &["new", name, "--template", name]);
        let project = root.join(name);
        assert!(project.join("src/main.blasto").is_file());
        assert_eq!(project.join("wrangler.toml").is_file(), name == "worker");
        run(name, &["check"]);
        let report = run(name, &["test"]);
        assert!(
            report.contains("passed, 0 failed") && !report.starts_with("0 "),
            "{report}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn playground() {
    assert!(Command::new("node")
        .arg("tests/playground.mjs")
        .env("BLASTO_BIN", env!("CARGO_BIN_EXE_blasto"))
        .status()
        .unwrap()
        .success());
}
