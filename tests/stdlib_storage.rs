//! Exercise `blasto:bunny`, `blasto:dropbox` and `blasto:gdrive` through the
//! CLI without opening a connection or downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const BUNNY: &str = r#"import { getFile, putFile, deleteFile, listFiles, purgeCache } from "blasto:bunny";

@GET("/menu")
function menu(): string {
    return getFile("menus/today.txt") ?? "Tea";
}

function save(path: string, text: string): string {
    if (const saved: string = putFile(path, text, { accessKeyEnv: "CAFE_KEY", zoneEnv: "CAFE_ZONE" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function refresh(url: string): string {
    if (const done = purgeCache(url, { apiKeyEnv: "CAFE_API_KEY" })) {
        return done;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = deleteFile("menus/today.txt", { regionEnv: "CAFE_REGION" }) ?? "none";
    const list = listFiles("menus") ?? "[]";
    return removed + list;
}

interface Entry { name: string; type: string; }

function count(folder: string): u32 {
    const entries: Entry[] = JSON.parse(listFiles(folder) ?? '[{"name":"today.txt","type":"file"}]');
    let found = 0;
    for (const entry of entries) {
        if (entry.type === "file") {
            found = found + 1;
        }
    }
    return found;
}

test(count("menus") === 1);
test(menu() === "Tea");
test(save("menus/today.txt", "Tea") === "the network is off in tests");
test(save("../today.txt", "Tea") === "use a path such as menus/today.txt, up to 1024 bytes");
test(refresh("cafe.test/menu") === "use a full web address without spaces or accents, up to 2048 bytes");
test(others() === "none[]");

function main(): void {
    putFile("menus/today.txt", "Tea");
    console.log(menu());
}
"#;

const DROPBOX: &str = r#"import { download, upload, deleteFile, listFolder } from "blasto:dropbox";

@GET("/menu")
function menu(): string {
    return download("/menus/today.txt") ?? "Tea";
}

function save(path: string, text: string): string {
    if (const saved: string = upload(path, text, { tokenEnv: "CAFE_TOKEN" })) {
        return saved;
    } else (const reason) {
        return reason;
    }
}

function others(): string {
    const removed = deleteFile("/menus/today.txt") ?? "none";
    const list = listFolder("") ?? "[]";
    return removed + list;
}

interface Entry { name: string; path: string; type: string; }

function count(folder: string): u32 {
    const entries: Entry[] = JSON.parse(listFolder(folder) ?? '[{"name":"today.txt","path":"/menus/today.txt","type":"file"}]');
    let found = 0;
    for (const entry of entries) {
        if (entry.type === "file") {
            found = found + 1;
        }
    }
    return found;
}

test(count("/menus") === 1);
test(menu() === "Tea");
test(save("/menus/today.txt", "Tea") === "the network is off in tests");
test(save("menus/today.txt", "Tea") === "use a path that starts with /, such as /menus/today.txt");
test(others() === "none[]");

function main(): void {
    upload("/menus/today.txt", "Tea");
    console.log(menu());
}
"#;

const GDRIVE: &str = r#"import { download, upload, deleteFile, listFiles } from "blasto:gdrive";

@GET("/menu")
function menu(): string {
    return download("sample-File_1") ?? "Tea";
}

function save(name: string, text: string): string {
    if (const id: string = upload(name, text, { tokenEnv: "CAFE_TOKEN" })) {
        return id;
    } else (const reason) {
        return reason;
    }
}

function remove(id: string): string {
    if (const done = deleteFile(id)) {
        return done;
    } else (const reason) {
        return reason;
    }
}

function search(): string {
    return listFiles("name contains 'menu'") ?? "[]";
}

interface Entry { id: string; name: string; mimeType: string; }

function count(folder: string): u32 {
    const entries: Entry[] = JSON.parse(listFiles(folder) ?? '[{"id":"1aBcD","name":"today.txt","mimeType":"text/plain"}]');
    let found = 0;
    for (const entry of entries) {
        if (entry.mimeType === "text/plain") {
            found = found + 1;
        }
    }
    return found;
}

test(count("trashed = false") === 1);
test(menu() === "Tea");
test(save("today.txt", "Tea") === "the network is off in tests");
test(save("", "Tea") === "use a file name of 1 to 1024 bytes on one line");
test(remove("a/b") === "use a file ID from Google Drive, not a name or a web address");
test(search() === "[]");

function main(): void {
    upload("today.txt", "Tea");
    console.log(menu());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto storage {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("cafe.blasto"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_blasto"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn rust(&self) -> String {
        let build = self.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
        assert!(build.status.success(), "{build:?}");
        fs::read_to_string(self.0.join("cafe.rs")).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn checks_and_tests_work_offline() {
    for (source, count) in [(BUNNY, 6), (DROPBOX, 5), (GDRIVE, 6)] {
        let work = Work::new(source);
        let check = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(check.status.success(), "{check:?}");
        let tests = work.run(&["test", "cafe.blasto", "--json"]);
        assert!(tests.status.success(), "{tests:?}");
        let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
        assert_eq!(report["tests"], count);
        assert!(!work.0.join("target").exists());
    }
}

#[test]
fn generated_bunny_code_sends_checked_requests() {
    let rust = Work::new(BUNNY).rust();
    for part in [
        "reqwest::blocking::Client::builder()",
        "reqwest::redirect::Policy::none()",
        "std::env::var(key)",
        "set_sensitive(true)",
        "header(\"AccessKey\", key)",
        "storage.bunnycdn.com",
        "https://api.bunny.net/purge?url={}",
        "unwrap_or(\"BUNNY_STORAGE_KEY\")",
        "unwrap_or(\"BUNNY_API_KEY\")",
        "unwrap_or(\"BUNNY_STORAGE_ZONE\")",
        "unwrap_or(\"BUNNY_STORAGE_REGION\")",
        "access_key_env: Some(\"CAFE_KEY\")",
        "api_key_env: Some(\"CAFE_API_KEY\")",
        "zone_env: Some(\"CAFE_ZONE\")",
        "region_env: Some(\"CAFE_REGION\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_bunny_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_dropbox_transport("));
}

#[test]
fn generated_dropbox_code_uses_the_official_sdk() {
    let rust = Work::new(DROPBOX).rust();
    for part in [
        "dropbox_sdk::sync_routes::files",
        "impl dropbox_sdk::client_trait::HttpClient for BlastoDropboxClient",
        "files::upload(&client,",
        "files::delete_v2(&client,",
        "files::list_folder(&client,",
        "files::list_folder_continue(&client,",
        "files::download(&client,",
        "reqwest::redirect::Policy::none()",
        "std::env::var(key)",
        "unwrap_or(\"DROPBOX_ACCESS_TOKEN\")",
        "token_env: Some(\"CAFE_TOKEN\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_dropbox_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_gdrive_transport("));
}

#[test]
fn generated_drive_code_reads_a_token_or_uses_the_google_sign_in() {
    let rust = Work::new(GDRIVE).rust();
    for part in [
        "https://www.googleapis.com/drive/v3/files",
        "https://www.googleapis.com/upload/drive/v3/files",
        "google_cloud_auth::credentials::{AccessTokenCredentials, Builder}",
        "https://www.googleapis.com/auth/drive",
        "bearer_auth(token)",
        "reqwest::redirect::Policy::none()",
        "rustls::crypto::ring::default_provider()",
        "std::env::var(key)",
        "\"GOOGLE_DRIVE_ACCESS_TOKEN\"",
        "token_env: Some(\"CAFE_TOKEN\")",
        "from_secs(30)",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"the network is off"));
    assert_eq!(rust.matches("fn blasto_gdrive_transport(").count(), 1);
    assert!(!rust.contains("fn blasto_bunny_transport("));
}

#[test]
fn a_key_in_the_source_is_rejected_without_repeating_it() {
    for (module, options, problem) in [
        (
            "bunny",
            "accessKeyEnv: \"sample-pw\"",
            "environment variable",
        ),
        ("bunny", "accessKey: \"sample-pw\"", "unknown option"),
        ("dropbox", "tokenEnv: \"sample-pw\"", "environment variable"),
        ("dropbox", "token: \"sample-pw\"", "unknown option"),
        ("gdrive", "tokenEnv: \"sample-pw\"", "environment variable"),
        ("gdrive", "token: \"sample-pw\"", "unknown option"),
    ] {
        let work = Work::new(&format!(
            "import {{ deleteFile }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log(deleteFile(\"menu\", {{ {options} }}));\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["line"], 3, "{error}");
        let text = error.to_string();
        assert!(text.contains(problem), "{text}");
        assert!(!text.contains("sample-pw"), "{text}");
    }
}

#[test]
fn a_wrong_type_points_to_the_call() {
    for (module, name, call) in [
        ("bunny", "putFile", "putFile(\"today.txt\", 5)"),
        ("bunny", "purgeCache", "purgeCache(5)"),
        ("dropbox", "upload", "upload(\"/today.txt\", 5)"),
        ("dropbox", "listFolder", "listFolder(5)"),
        ("gdrive", "upload", "upload(\"today.txt\", 5)"),
        ("gdrive", "listFiles", "listFiles(5)"),
    ] {
        let work = Work::new(&format!(
            "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{\nconsole.log({call});\n}}"
        ));
        let output = work.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success(), "{call}");
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["ok"], false);
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn unsupported_builds_explain_where_each_module_works() {
    for source in [BUNNY, DROPBOX, GDRIVE] {
        let work = Work::new(source);
        for (args, place) in [
            (&["--emit=cgi"][..], "CGI builds"),
            (&["--emit=asm"][..], "assembly listings"),
            (&["--target", "wasm32-wasip1"][..], "builds with --target"),
        ] {
            let args = [&["build", "cafe.blasto", "-o", "cafe.out"][..], args].concat();
            let output = work.run(&args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(stderr.contains(place), "{stderr}");
            assert!(stderr.contains("Cloudflare Worker"), "{stderr}");
            assert!(!work.0.join("cafe.out").exists());
        }
    }
}
