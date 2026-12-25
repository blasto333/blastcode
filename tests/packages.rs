//! External pkg: imports, using a local git mirror and no network.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto packages {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("app")).unwrap();
        fs::create_dir(root.join("cache")).unwrap();
        fs::create_dir(root.join("mirror")).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, text).unwrap();
    }

    fn git(&self, dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .current_dir(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.test")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.test")
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    }

    fn publish(&self, owner: &str, repo: &str, files: &[(&str, &str)]) -> PathBuf {
        let src = self.0.join("src").join(owner).join(repo);
        fs::create_dir_all(&src).unwrap();
        for (path, text) in files {
            let file = src.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        self.git(&src, &["init"]);
        self.git(&src, &["add", "."]);
        self.git(&src, &["commit", "-m", "package"]);
        self.git(&src, &["tag", "v1"]);
        let bare = self
            .0
            .join("mirror")
            .join(owner)
            .join(format!("{repo}.git"));
        fs::create_dir_all(bare.parent().unwrap()).unwrap();
        let output = Command::new("git")
            .args(["clone", "--bare", "--"])
            .arg(&src)
            .arg(&bare)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        src
    }

    fn run(&self, args: &[&str], status: i32) -> Output {
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(self.0.join("app"))
            .env("BLASTO_PKG_CACHE", self.0.join("cache"))
            .env("BLASTO_PKG_MIRROR", self.0.join("mirror"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(status), "{args:?}: {output:?}");
        output
    }

    fn error(&self, args: &[&str]) -> Value {
        let output = self.run(args, 1);
        let error: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!("{}", String::from_utf8_lossy(&output.stderr));
        });
        assert_eq!(error["ok"], false, "{error}");
        error
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const LIB: &str = r#"import { tax } from "./tax.blasto";
import { get } from "blasto:env";
export function price(): u32 { return tax(5); }
export function port(): string { return get("PORT") ?? "0"; }"#;

const TAX: &str = "export function tax(n: u32): u32 { return n + 1; }";

fn shop() -> Work {
    let work = Work::new();
    work.publish(
        "acme",
        "prices",
        &[("src/lib.blasto", LIB), ("src/tax.blasto", TAX)],
    );
    work.write(
        "app/main.blasto",
        r#"import { price } from "pkg:acme/prices@v1";
function main(): void { console.log(price()); }"#,
    );
    work
}

#[test]
fn a_package_runs_on_native_and_writes_a_lockfile() {
    let work = shop();
    work.run(&["check", "main.blasto"], 0);
    let lock = fs::read_to_string(work.0.join("app/blasto.lock")).unwrap();
    assert!(lock.contains("pkg:acme/prices@v1"), "{lock}");
    assert!(lock.contains("\"commit\""), "{lock}");
    assert!(lock.contains("\"sha256\""), "{lock}");
    let output = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "6\n"
    );
}

#[test]
fn a_cached_package_builds_offline() {
    let work = shop();
    work.run(&["check", "main.blasto"], 0);
    fs::remove_dir_all(work.0.join("mirror")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("app"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_OFFLINE", "1")
        .args(["run", "main.blasto"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "6\n"
    );
}

#[test]
fn a_changed_cache_fails_the_lockfile_check() {
    let work = shop();
    work.run(&["check", "main.blasto"], 0);
    let cache = work.0.join("cache/src/acme/prices");
    let commit = fs::read_dir(&cache)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(
        commit.join("src/tax.blasto"),
        "export function tax(n: u32): u32 { return 9; }",
    )
    .unwrap();
    let error = work.error(&["check", "main.blasto", "--json"]);
    assert!(
        error["message"].as_str().unwrap().contains("lockfile"),
        "{error}"
    );
}

#[test]
fn blasto_stripe_is_not_shadowed_by_a_pkg_import() {
    let work = Work::new();
    work.publish(
        "org",
        "stripe",
        &[(
            "mod.blasto",
            "export function vendorCustomer(): u32 { return 7; }",
        )],
    );
    work.write(
        "app/main.blasto",
        r#"import { getCustomer } from "blasto:stripe";
import { vendorCustomer } from "pkg:org/stripe@v1";
function main(): void { console.log(vendorCustomer()); }"#,
    );
    work.run(&["check", "main.blasto"], 0);
    let output = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "7\n"
    );
}

#[test]
fn invalid_pkg_paths_never_repeat_the_rejected_text() {
    let work = Work::new();
    for path in [
        "pkg:../secret/repo@v1",
        "pkg:acme/prices@-v1",
        "pkg:acme/prices@v1/../../tmp",
        "pkg:-acme/prices@v1",
    ] {
        work.write(
            "app/main.blasto",
            &format!("import {{ price }} from \"{path}\";\nfunction main(): void {{ console.log(price()); }}"),
        );
        let error = work.error(&["check", "main.blasto", "--json"]);
        let message = error["message"].as_str().unwrap();
        assert!(!message.contains("secret"), "{message}");
        assert!(!message.contains("/tmp"), "{message}");
        assert!(!message.contains(path), "{message}");
    }
}

fn wasi_target_installed() -> bool {
    Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .ok()
        .is_some_and(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.trim() == "wasm32-wasip1")
        })
}

fn worker_app() -> Work {
    let work = Work::new();
    work.publish(
        "acme",
        "prices",
        &[(
            "src/lib.blasto",
            "export function price(): u32 { return 6; }",
        )],
    );
    work.write(
        "app/main.blasto",
        r#"import { price } from "pkg:acme/prices@v1";
@GET("/price")
export function route(): u32 { return price(); }
function main(): void { console.log(price()); }"#,
    );
    work
}

#[test]
fn a_package_can_build_a_worker() {
    let work = worker_app();
    work.run(&["check", "main.blasto"], 0);
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("app"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .args(["build", "main.blasto", "--emit=worker", "-o", "worker"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("package imports") && !stderr.contains("pkg:"),
        "{stderr}"
    );
    // cargo test runs before CI installs wasm32-wasip1. Other Worker tests
    // also require a successful emit only when that target is present.
    if wasi_target_installed() {
        assert_eq!(output.status.code(), Some(0), "{stderr}");
        assert!(work.0.join("app/worker").is_dir());
        assert!(work.0.join("app/worker/worker.mjs").is_file());
    } else {
        assert_ne!(output.status.code(), Some(0), "{stderr}");
        assert!(
            stderr.contains("wasm32-wasip1")
                || stderr.contains("can't find crate")
                || stderr.contains("toolchain"),
            "{stderr}"
        );
        assert!(!work.0.join("app/worker").exists());
    }
}

#[test]
#[ignore = "requires the wasm32-wasip1 Rust target"]
fn a_package_builds_a_worker_when_the_wasi_target_is_installed() {
    let work = worker_app();
    work.run(
        &["build", "main.blasto", "--emit=worker", "-o", "worker"],
        0,
    );
    assert!(work.0.join("app/worker").is_dir());
    assert!(work.0.join("app/worker/worker.mjs").is_file());
}

#[test]
fn a_package_cannot_import_outside_its_folder() {
    let work = Work::new();
    work.publish(
        "acme",
        "prices",
        &[(
            "src/lib.blasto",
            "import { leak } from \"./../secret.blasto\";\nexport function price(): u32 { return leak(); }",
        )],
    );
    work.write(
        "app/main.blasto",
        "import { price } from \"pkg:acme/prices@v1\";\nfunction main(): void { console.log(price()); }",
    );
    work.write("secret.blasto", "export function leak(): u32 { return 1; }");
    let error = work.error(&["check", "main.blasto", "--json"]);
    assert!(
        error["message"].as_str().unwrap().contains("relative path")
            || error["message"].as_str().unwrap().contains("outside"),
        "{error}"
    );
}

#[test]
fn a_subpath_loads_one_file_from_the_package() {
    let work = Work::new();
    work.publish(
        "acme",
        "shop",
        &[
            (
                "src/lib.blasto",
                "export function root(): u32 { return 1; }",
            ),
            (
                "prices.blasto",
                "export function price(): u32 { return 4; }",
            ),
        ],
    );
    work.write(
        "app/main.blasto",
        "import { price } from \"pkg:acme/shop/prices@v1\";\nfunction main(): void { console.log(price()); }",
    );
    let output = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "4\n"
    );
}

#[test]
fn a_cached_branch_follows_the_fetched_commit() {
    let work = Work::new();
    let src = work.publish(
        "acme",
        "prices",
        &[(
            "src/lib.blasto",
            "export function price(): u32 { return 6; }",
        )],
    );
    work.git(&src, &["checkout", "-b", "stable"]);
    let bare = work.0.join("mirror/acme/prices.git");
    let seeded = Command::new("git")
        .args(["--git-dir"])
        .arg(&bare)
        .args(["fetch", "--"])
        .arg(&src)
        .args(["stable:stable"])
        .output()
        .unwrap();
    assert!(seeded.status.success(), "{seeded:?}");
    work.write(
        "app/main.blasto",
        r#"import { price } from "pkg:acme/prices@stable";
function main(): void { console.log(price()); }"#,
    );
    let first = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&first.stdout).replace("\r\n", "\n"),
        "6\n"
    );
    fs::write(
        src.join("src/lib.blasto"),
        "export function price(): u32 { return 9; }",
    )
    .unwrap();
    work.git(&src, &["add", "."]);
    work.git(&src, &["commit", "-m", "next"]);
    let pushed = Command::new("git")
        .args(["--git-dir"])
        .arg(&bare)
        .args(["fetch", "--"])
        .arg(&src)
        .args(["stable:stable"])
        .output()
        .unwrap();
    assert!(pushed.status.success(), "{pushed:?}");
    fs::remove_file(work.0.join("app/blasto.lock")).unwrap();
    let second = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&second.stdout).replace("\r\n", "\n"),
        "9\n"
    );
}

#[test]
fn invalid_lockfiles_and_pins_are_rejected_without_rewriting_them() {
    let work = shop();
    work.run(&["check", "main.blasto"], 0);
    let path = work.0.join("app/blasto.lock");
    let lock: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let reject = |text: &str, expected: &str| {
        work.write("app/blasto.lock", text);
        let error = work.error(&["check", "main.blasto", "--json"]);
        assert!(
            error["message"].as_str().unwrap().contains(expected),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    };
    reject("{", "blasto.lock is not valid");
    for (field, value) in [
        ("commit", "abc"),
        ("sha256", "bad"),
        ("entry", "../outside.blasto"),
    ] {
        let mut changed = lock.clone();
        changed["packages"]["pkg:acme/prices@v1"][field] = value.into();
        reject(&changed.to_string(), "lockfile pin is not valid");
    }
}

fn cached_shop() -> (Work, PathBuf) {
    let work = shop();
    work.run(&["check", "main.blasto"], 0);
    let lock: Value =
        serde_json::from_slice(&fs::read(work.0.join("app/blasto.lock")).unwrap()).unwrap();
    let commit = lock["packages"]["pkg:acme/prices@v1"]["commit"]
        .as_str()
        .unwrap();
    let root = work.0.join("cache/src/acme/prices").join(commit);
    (work, root)
}

#[test]
fn cached_package_limits_include_non_source_files() {
    let (work, root) = cached_shop();
    let check_limit = || {
        let error = work.error(&["check", "main.blasto", "--json"]);
        assert_eq!(
            error["message"],
            "a package can use at most 256 files and 8 MiB"
        );
    };
    let data = fs::File::create(root.join("data.bin")).unwrap();
    data.set_len(8 * 1024 * 1024).unwrap();
    check_limit();
    data.set_len(0).unwrap();
    // Two source files, data.bin and 254 empty files make 257.
    for i in 0..254 {
        fs::write(root.join(format!("extra-{i}")), []).unwrap();
    }
    check_limit();
}

#[test]
fn a_directory_subpath_pins_its_own_module() {
    let work = Work::new();
    work.publish("acme", "shop", &[("sales/mod.blasto", TAX)]);
    work.write(
        "app/main.blasto",
        r#"import { tax } from "pkg:acme/shop/sales@v1";
function main(): void { console.log(tax(2)); }"#,
    );
    work.run(&["check", "main.blasto"], 0);
    let lock: Value =
        serde_json::from_slice(&fs::read(work.0.join("app/blasto.lock")).unwrap()).unwrap();
    assert_eq!(
        lock["packages"]["pkg:acme/shop/sales@v1"]["entry"],
        "sales/mod.blasto"
    );
}

#[cfg(unix)]
#[test]
fn cached_packages_reject_links_even_to_unused_local_files() {
    let (work, root) = cached_shop();
    std::os::unix::fs::symlink("src/lib.blasto", root.join("alias")).unwrap();
    let error = work.error(&["check", "main.blasto", "--json"]);
    assert_eq!(error["message"], "package paths cannot contain links");
}

#[test]
fn package_component_limits_are_checked_before_offline_resolution() {
    let work = Work::new();
    let parts = [
        "a".repeat(39),
        "b".repeat(100),
        "c".repeat(128),
        "d".repeat(128),
    ];
    let check = |[owner, repo, subpath, reference]: &[String; 4], reason: &str| {
        work.write(
            "app/main.blasto",
            &format!("  import {{ price }} from \"pkg:{owner}/{repo}/{subpath}@{reference}\";"),
        );
        let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(work.0.join("app"))
            .env("BLASTO_PKG_CACHE", work.0.join("cache"))
            .env("BLASTO_PKG_OFFLINE", "1")
            .args(["check", "main.blasto", "--json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(
            error["message"].as_str().unwrap().contains(reason),
            "{error}"
        );
    };
    check(&parts, "not in the lockfile");
    for (index, reason) in [
        "name one package",
        "name one package",
        "add a subpath",
        "write a version",
    ]
    .iter()
    .enumerate()
    {
        let mut too_long = parts.clone();
        too_long[index].push('x');
        check(&too_long, reason);
    }
}

#[test]
fn a_pinned_branch_restores_after_the_branch_is_deleted() {
    let work = Work::new();
    let src = work.publish(
        "acme",
        "prices",
        &[(
            "src/lib.blasto",
            "export function price(): u32 { return 6; }",
        )],
    );
    work.git(&src, &["checkout", "-b", "feat"]);
    fs::write(
        src.join("src/lib.blasto"),
        "export function price(): u32 { return 7; }",
    )
    .unwrap();
    work.git(&src, &["commit", "-am", "feat"]);
    work.git(&src, &["checkout", "-"]);
    work.git(&src, &["merge", "--no-ff", "-m", "merge", "feat"]);
    let bare = work.0.join("mirror/acme/prices.git");
    let seeded = Command::new("git")
        .args(["--git-dir"])
        .arg(&bare)
        .args(["fetch", "--"])
        .arg(&src)
        .args(["+refs/heads/*:refs/heads/*"])
        .output()
        .unwrap();
    assert!(seeded.status.success(), "{seeded:?}");
    work.write(
        "app/main.blasto",
        r#"import { price } from "pkg:acme/prices@feat";
function main(): void { console.log(price()); }"#,
    );
    let first = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&first.stdout).replace("\r\n", "\n"),
        "7\n"
    );
    work.git(&src, &["branch", "-D", "feat"]);
    let deleted = Command::new("git")
        .args(["--git-dir"])
        .arg(&bare)
        .args(["branch", "-D", "feat"])
        .output()
        .unwrap();
    assert!(deleted.status.success(), "{deleted:?}");

    // The pinned commit is still reachable from main, so a fresh cache restores it.
    fs::remove_dir_all(work.0.join("cache")).unwrap();
    let restored = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&restored.stdout).replace("\r\n", "\n"),
        "7\n"
    );

    // A new project without a lockfile must not resolve the deleted branch from a warm cache.
    fs::create_dir(work.0.join("other")).unwrap();
    fs::copy(
        work.0.join("app/main.blasto"),
        work.0.join("other/main.blasto"),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("other"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .args(["check", "main.blasto", "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!work.0.join("other/blasto.lock").exists());
}

#[test]
fn a_changed_cache_copy_is_not_pinned_as_genuine() {
    let (work, root) = cached_shop();
    fs::write(
        root.join("src/lib.blasto"),
        "export function price(): u32 { return 99; }",
    )
    .unwrap();
    fs::create_dir(work.0.join("other")).unwrap();
    fs::copy(
        work.0.join("app/main.blasto"),
        work.0.join("other/main.blasto"),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("other"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .args(["check", "main.blasto", "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!work.0.join("other/blasto.lock").exists());
}

#[test]
fn only_the_package_blasto_toml_entry_selects_the_package_entry() {
    let work = Work::new();
    work.publish(
        "acme",
        "prices",
        &[
            (
                "src/lib.blasto",
                "export function price(): u32 { return 6; }",
            ),
            ("demo.blasto", "export function price(): u32 { return 42; }"),
            (
                "blasto.toml",
                "[package]\nentry = \"custom.blasto\"\n\n[tool.demo]\nentry = \"demo.blasto\"\n",
            ),
            (
                "custom.blasto",
                "export function price(): u32 { return 8; }",
            ),
        ],
    );
    work.write(
        "app/main.blasto",
        r#"import { price } from "pkg:acme/prices@v1";
function main(): void { console.log(price()); }"#,
    );
    let output = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "8\n"
    );
    let lock: Value =
        serde_json::from_slice(&fs::read(work.0.join("app/blasto.lock")).unwrap()).unwrap();
    assert_eq!(
        lock["packages"]["pkg:acme/prices@v1"]["entry"],
        "custom.blasto"
    );
}

#[test]
fn package_table_headers_allow_whitespace_and_trailing_comments() {
    for (index, header) in [
        "[package] # package settings",
        "[ package ]",
        r#"["package"]"#,
        "['package']",
    ]
    .into_iter()
    .enumerate()
    {
        let work = Work::new();
        let manifest = format!(
            "{header}\nentry = \"custom.blasto\"\n\n[tool.demo]\nentry = \"demo.blasto\"\n"
        );
        let repo = format!("prices{index}");
        work.publish(
            "acme",
            &repo,
            &[
                (
                    "src/lib.blasto",
                    "export function price(): u32 { return 6; }",
                ),
                ("demo.blasto", "export function price(): u32 { return 42; }"),
                ("blasto.toml", manifest.as_str()),
                (
                    "custom.blasto",
                    "export function price(): u32 { return 8; }",
                ),
            ],
        );
        work.write(
            "app/main.blasto",
            &format!(
                "import {{ price }} from \"pkg:acme/{repo}@v1\";\nfunction main(): void {{ console.log(price()); }}"
            ),
        );
        let output = work.run(&["run", "main.blasto"], 0);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "8\n",
            "{header}"
        );
        let lock: Value =
            serde_json::from_slice(&fs::read(work.0.join("app/blasto.lock")).unwrap()).unwrap();
        assert_eq!(
            lock["packages"][format!("pkg:acme/{repo}@v1")]["entry"],
            "custom.blasto",
            "{header}"
        );
    }
}

#[cfg(unix)]
#[test]
fn loading_a_package_leaves_a_surrounding_git_index_alone() {
    let work = shop();
    let user = work.0.join("user");
    fs::create_dir(&user).unwrap();
    work.git(&user, &["init"]);
    fs::write(user.join("README.md"), "hello").unwrap();
    work.git(&user, &["add", "."]);
    work.git(&user, &["commit", "-m", "init"]);
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("app"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .env("GIT_INDEX_FILE", user.join(".git/index"))
        .args(["check", "main.blasto"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let listed = Command::new("git")
        .current_dir(&user)
        .args(["ls-files"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&listed.stdout), "README.md\n");
}

#[test]
fn an_invalid_lockfile_does_not_stop_a_program_without_package_imports() {
    let work = Work::new();
    work.write(
        "app/main.blasto",
        "function main(): void { console.log(1); }",
    );
    work.write("app/blasto.lock", "{");
    work.run(&["check", "main.blasto"], 0);
    let output = work.run(&["run", "main.blasto"], 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "1\n"
    );
    assert_eq!(
        fs::read_to_string(work.0.join("app/blasto.lock")).unwrap(),
        "{"
    );
}

#[test]
fn an_entry_in_src_finds_the_lockfile_in_the_project_folder() {
    let work = shop();
    fs::create_dir(work.0.join("app/src")).unwrap();
    fs::rename(
        work.0.join("app/main.blasto"),
        work.0.join("app/src/main.blasto"),
    )
    .unwrap();
    work.run(&["check", "src/main.blasto"], 0);
    assert!(work.0.join("app/blasto.lock").is_file());
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("app/src"))
        .env("BLASTO_PKG_CACHE", work.0.join("cache"))
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .env("BLASTO_PKG_OFFLINE", "1")
        .args(["run", "main.blasto"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!work.0.join("app/src/blasto.lock").exists());
}

#[test]
fn a_relative_package_cache_can_materialize_a_package() {
    let work = shop();
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .current_dir(work.0.join("app"))
        .env("BLASTO_PKG_CACHE", "../cache")
        .env("BLASTO_PKG_MIRROR", work.0.join("mirror"))
        .args(["run", "main.blasto"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(work.0.join("cache").is_dir());
}
