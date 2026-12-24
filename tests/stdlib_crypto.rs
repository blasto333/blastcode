//! Exercise `blasto:crypto` through the CLI without downloading a crate.
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const CAFE: &str = r#"import {
    sha256, sha512, hmacSha256, verifyHmacSha256, encrypt, decrypt, hashPassword, verifyPassword,
    randomBytes, randomUuid, base64Encode, base64Decode, base64UrlEncode, base64UrlDecode,
    hexEncode, hexDecode,
} from "blasto:crypto";

@GET("/ticket")
function ticket(): string {
    return randomUuid() ?? "no ticket";
}

function seal(note: string): string {
    if (const sealed: string = encrypt(note, { keyEnv: "CAFE_KEY" })) {
        return sealed;
    } else (const reason) {
        return reason;
    }
}

function signed(note: string, code: string): string {
    if (const answer = verifyHmacSha256(note, code, { keyEnv: "CAFE_SIGNING_KEY" })) {
        return answer;
    } else (const reason) {
        return reason;
    }
}

function login(password: string, saved: string): string {
    if (const answer = verifyPassword(password, saved)) {
        return answer;
    } else (const reason) {
        return reason;
    }
}

function token(count: u32): string {
    if (const made = randomBytes(count)) {
        return made;
    } else (const reason) {
        return reason;
    }
}

function others(note: string): string {
    const short = sha256(note) ?? "a";
    const long = sha512(note) ?? "b";
    const code = hmacSha256(note, { keyEnv: "CAFE_SIGNING_KEY" }) ?? "c";
    const opened = decrypt(note, { keyEnv: "CAFE_KEY" }) ?? "d";
    const saved = hashPassword(note) ?? "e";
    const packed = base64Encode(note) ?? "f";
    const unpacked = base64Decode(note) ?? "g";
    const digits = hexEncode(note) ?? "h";
    const letters = hexDecode(note) ?? "i";
    const link = base64UrlEncode(note) ?? "j";
    const linked = base64UrlDecode(note) ?? "k";
    return short + long + code + opened + saved + packed + unpacked + digits + letters + link + linked;
}

test(ticket() === "no ticket");
test(seal("Tea") === "crypto calls are off in tests");
test(signed("Tea", "abc") === "use a code of exactly 64 hex digits");
test(login("", "abc") === "use a password of 1 to 1024 bytes");
test(login("tea", "abc") === "use a password hash made by hashPassword");
test(token(16) === "crypto calls are off in tests");
test(token(0) === "ask for 1 to 1024 random bytes");
test(others("Tea") === "abcdefghijk");

function main(): void {
    console.log(sha256("Tea"));
    console.log(ticket());
}
"#;

struct Work(PathBuf);

impl Work {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "blasto crypto {} {}",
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

    fn check_error(&self) -> Value {
        let output = self.run(&["check", "cafe.blasto", "--json"]);
        assert!(!output.status.success());
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn call(name: &str, call: &str) -> Work {
    Work::new(&format!(
        "import {{ {name} }} from \"blasto:crypto\";\nfunction main(): void {{\nconsole.log({call});\n}}"
    ))
}

#[test]
fn checks_and_tests_work_offline() {
    let work = Work::new(CAFE);
    let check = work.run(&["check", "cafe.blasto", "--json"]);
    assert!(check.status.success(), "{check:?}");
    let tests = work.run(&["test", "cafe.blasto", "--json"]);
    assert!(tests.status.success(), "{tests:?}");
    let report: Value = serde_json::from_slice(&tests.stdout).unwrap();
    assert_eq!(report["tests"], 8);
    assert!(!work.0.join("target").exists());
}

#[test]
fn windows_line_endings_work() {
    let work = Work::new(&CAFE.replace("\r\n", "\n").replace('\n', "\r\n"));
    let check = work.run(&["check", "cafe.blasto", "--json"]);
    assert!(check.status.success(), "{check:?}");
}

#[test]
fn generated_code_uses_the_crates_and_reads_keys_when_it_runs() {
    let work = Work::new(CAFE);
    let build = work.run(&["build", "cafe.blasto", "--emit=rust", "-o", "cafe.rs"]);
    assert!(build.status.success(), "{build:?}");
    let rust = fs::read_to_string(work.0.join("cafe.rs")).unwrap();
    for part in [
        "sha2::Sha256::digest(text)",
        "sha2::Sha512::digest(text)",
        "hmac::Hmac::<sha2::Sha256>::new_from_slice(",
        "mac.verify_slice(&code)",
        "aes_gcm::Aes256Gcm::new_from_slice(",
        "argon2::Argon2::default()",
        "rand::rngs::OsRng",
        "base64::engine::general_purpose::STANDARD",
        "URL_SAFE_NO_PAD.encode(text)",
        "URL_SAFE_NO_PAD.decode(text)",
        "hex::encode(",
        "uuid::Uuid::new_v4()",
        "std::env::var(key)",
        "key_env: Some(\"CAFE_KEY\")",
        "key_env: Some(\"CAFE_SIGNING_KEY\")",
    ] {
        assert!(rust.contains(part), "{part}");
    }
    assert!(!rust.contains("Err(\"crypto calls are off"));
    assert_eq!(rust.matches("fn blasto_crypto_transport(").count(), 1);
}

#[test]
fn a_key_in_the_source_is_rejected_without_repeating_it() {
    let hex = "ABCDEF0123456789".repeat(4);
    for options in [
        "{ keyEnv: \"sample-Key-123\" }".to_owned(),
        "{ key: \"sample-Key-123\" }".to_owned(),
        "\"sample-Key-123\"".to_owned(),
        format!("{{ keyEnv: \"{hex}\" }}"),
    ] {
        for name in ["encrypt", "decrypt", "hmacSha256"] {
            let work = call(name, &format!("{name}(\"Tea\", {options})"));
            let error = work.check_error();
            assert_eq!(error["line"], 3, "{error}");
            let text = error.to_string();
            assert!(!text.contains("sample-Key"), "{text}");
            assert!(!text.contains(&hex), "{text}");
        }
    }
}

#[test]
fn a_missing_key_stops_the_check() {
    for name in ["encrypt", "decrypt", "hmacSha256"] {
        let error = call(name, &format!("{name}(\"Tea\")")).check_error();
        assert_eq!(error["line"], 3, "{error}");
        assert!(error.to_string().contains("keyEnv"), "{error}");
    }
}

#[test]
fn a_wrong_type_points_to_the_call() {
    for (name, code) in [
        ("sha256", "sha256(5)"),
        ("randomBytes", "randomBytes(\"16\")"),
        ("verifyPassword", "verifyPassword(\"Tea\", 5)"),
    ] {
        let error = call(name, code).check_error();
        assert_eq!(error["ok"], false);
        assert_eq!(error["line"], 3, "{error}");
    }
}

#[test]
fn unsupported_builds_explain_where_crypto_works() {
    let work = Work::new(CAFE);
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
