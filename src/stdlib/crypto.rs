//! `blasto:crypto`: hashes, encryption, random values and text encodings
//! through Rust crates or Web Crypto.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const TEXT: &[Input] = &[Input::Text("text")];
const ENCODED: &[Input] = &[Input::Text("encoded")];
const KEYED: &[&str] = &["hmacSha256", "verifyHmacSha256", "encrypt", "decrypt"];

pub(super) static MODULE: Module = Module {
    name: "crypto",
    uses_http: false,
    functions: &[
        Function {
            name: "sha256Bytes",
            rust: "blasto_crypto_sha256_bytes",
            inputs: &[Input::Bytes("data")],
        },
        Function {
            name: "sha256",
            rust: "blasto_crypto_sha256",
            inputs: TEXT,
        },
        Function {
            name: "sha512",
            rust: "blasto_crypto_sha512",
            inputs: TEXT,
        },
        Function {
            name: "hmacSha256",
            rust: "blasto_crypto_hmac_sha256",
            inputs: TEXT,
        },
        Function {
            name: "verifyHmacSha256",
            rust: "blasto_crypto_verify_hmac_sha256",
            inputs: &[Input::Text("text"), Input::Text("macHex")],
        },
        Function {
            name: "encrypt",
            rust: "blasto_crypto_encrypt",
            inputs: &[Input::Text("plaintext")],
        },
        Function {
            name: "decrypt",
            rust: "blasto_crypto_decrypt",
            inputs: &[Input::Text("encrypted")],
        },
        Function {
            name: "hashPassword",
            rust: "blasto_crypto_hash_password",
            inputs: &[Input::Text("password")],
        },
        Function {
            name: "verifyPassword",
            rust: "blasto_crypto_verify_password",
            inputs: &[Input::Text("password"), Input::Text("hash")],
        },
        Function {
            name: "randomBytes",
            rust: "blasto_crypto_random_bytes",
            inputs: &[Input::Count("count")],
        },
        Function {
            name: "randomUuid",
            rust: "blasto_crypto_random_uuid",
            inputs: &[],
        },
        Function {
            name: "base64Encode",
            rust: "blasto_crypto_base64_encode",
            inputs: TEXT,
        },
        Function {
            name: "base64Decode",
            rust: "blasto_crypto_base64_decode",
            inputs: ENCODED,
        },
        Function {
            name: "base64UrlEncode",
            rust: "blasto_crypto_base64_url_encode",
            inputs: TEXT,
        },
        Function {
            name: "base64UrlDecode",
            rust: "blasto_crypto_base64_url_decode",
            inputs: ENCODED,
        },
        Function {
            name: "hexEncode",
            rust: "blasto_crypto_hex_encode",
            inputs: TEXT,
        },
        Function {
            name: "hexDecode",
            rust: "blasto_crypto_hex_decode",
            inputs: ENCODED,
        },
    ],
    options: &[OptionField {
        name: "keyEnv",
        rust: "key_env",
        kind: OptionKind::KeyEnv { only: KEYED },
    }],
    options_type: "BlastoCryptoOptions",
    // MD5 and SHA-1 are broken, so their names lead to a safe choice.
    renamed: &[
        ("atob", "base64Decode"),
        ("base64urlDecode", "base64UrlDecode"),
        ("base64urlEncode", "base64UrlEncode"),
        ("btoa", "base64Encode"),
        ("hash", "sha256"),
        ("hmac", "hmacSha256"),
        ("md5", "sha256"),
        ("randomHex", "randomBytes"),
        ("randomUUID", "randomUuid"),
        ("sha1", "sha256"),
    ],
    runtime: include_str!("crypto.rs.template"),
    offline: include_str!("crypto_offline.rs.template"),
    native: include_str!("crypto_native.rs.template"),
    crates: include_str!("crypto.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("crypto_worker.rs.template"),
        javascript: include_str!("crypto_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use super::{KEYED, MODULE};
    use crate::json::quoted;

    include!("crypto.rs.template");
    include!("crypto_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    fn none() -> BlastoCryptoOptions {
        BlastoCryptoOptions::default()
    }

    fn keyed() -> BlastoCryptoOptions {
        BlastoCryptoOptions {
            key_env: Some("CAFE_KEY"),
        }
    }

    fn check(action: &'static str, text: &str, expected: &str) -> Result<(), String> {
        let options = if KEYED.contains(&action) {
            keyed()
        } else {
            none()
        };
        blasto_crypto_prepare(action, text.into(), expected.into(), 0, options).map(|_| ())
    }

    #[test]
    fn a_worker_gets_the_name_of_a_key() {
        let text = || "Tea \"today\"\n".to_owned();
        for (result, action, key) in [
            (blasto_crypto_sha256(text(), none()), "sha256", ""),
            (blasto_crypto_sha512(text(), none()), "sha512", ""),
            (
                blasto_crypto_hmac_sha256(text(), keyed()),
                "hmacSha256",
                "CAFE_KEY",
            ),
            (
                blasto_crypto_encrypt(text(), keyed()),
                "encrypt",
                "CAFE_KEY",
            ),
            (
                blasto_crypto_decrypt(text(), keyed()),
                "decrypt",
                "CAFE_KEY",
            ),
            (
                blasto_crypto_base64_encode(text(), none()),
                "base64Encode",
                "",
            ),
            (
                blasto_crypto_base64_decode(text(), none()),
                "base64Decode",
                "",
            ),
            (
                blasto_crypto_base64_url_encode(text(), none()),
                "base64UrlEncode",
                "",
            ),
            (
                blasto_crypto_base64_url_decode(text(), none()),
                "base64UrlDecode",
                "",
            ),
            (blasto_crypto_hex_encode(text(), none()), "hexEncode", ""),
            (blasto_crypto_hex_decode(text(), none()), "hexDecode", ""),
        ] {
            let data = message(result);
            assert_eq!(data["module"], "crypto");
            assert_eq!(data["action"], action);
            assert_eq!(data["text"], text());
            assert_eq!(data["expected"], "");
            assert_eq!(data["count"], 0);
            assert_eq!(data["keyEnv"], key, "{action}");
        }
        let code = "0aB1".repeat(16);
        let data = message(blasto_crypto_verify_hmac_sha256(
            text(),
            code.clone(),
            keyed(),
        ));
        assert_eq!(data["action"], "verifyHmacSha256");
        assert_eq!(data["expected"], code);
        let data = message(blasto_crypto_random_bytes(16, none()));
        assert_eq!(data["action"], "randomBytes");
        assert_eq!(data["count"], 16);
        let data = message(blasto_crypto_random_uuid(none()));
        assert_eq!(data["action"], "randomUuid");
    }

    #[test]
    fn a_worker_refuses_to_hash_a_password() {
        let hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA";
        for (result, name) in [
            (
                blasto_crypto_hash_password("sample-pw".into(), none()),
                "hashPassword",
            ),
            (
                blasto_crypto_verify_password("sample-pw".into(), hash.into(), none()),
                "verifyPassword",
            ),
        ] {
            let reason = result.unwrap_err();
            assert!(reason.starts_with(name), "{reason}");
            assert!(reason.contains("Cloudflare Workers"));
            assert!(!reason.contains("sample-pw"));
        }
    }

    #[test]
    fn mistakes_give_a_reason_without_the_text() {
        let code = "0aB1".repeat(16);
        assert_eq!(check("verifyHmacSha256", "Tea", &code), Ok(()));
        for wrong in ["", "sample", &code[1..], &format!("g{}", &code[1..])] {
            let reason = check("verifyHmacSha256", "Tea", wrong).unwrap_err();
            assert_eq!(reason, "use a code of exactly 64 hex digits");
        }
        assert!(check("encrypt", "", "").is_ok());
        assert!(check("encrypt", "sample\0", "").is_err());

        let hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA";
        let longest = "x".repeat(1024);
        let too_long = format!("{longest}x");
        let long_hash = format!("{hash}{longest}");
        for (password, hash, valid) in [
            ("sample-pw", hash, true),
            (longest.as_str(), hash, true),
            (too_long.as_str(), hash, false),
            ("", hash, false),
            ("sample-pw", "sample-pw", false),
            (
                "sample-pw",
                "$argon2i$v=19$m=8,t=1,p=1$c2FsdA$aGFzaA",
                false,
            ),
            ("sample-pw", long_hash.as_str(), false),
        ] {
            let result = check("verifyPassword", password, hash);
            assert_eq!(result.is_ok(), valid);
            assert!(!result.err().unwrap_or_default().contains("sample-pw"));
        }
        assert!(check("hashPassword", "", "").is_err());

        for (count, valid) in [(0, false), (1, true), (1024, true), (1025, false)] {
            let result = blasto_crypto_random_bytes(count, none());
            assert_eq!(result.is_ok(), valid, "{count}");
        }
    }

    #[test]
    fn a_call_never_runs_without_its_key() {
        for action in KEYED {
            let code = "0".repeat(64);
            let request = blasto_crypto_prepare(action, "Tea".into(), code, 0, none());
            assert!(request.map(|_| ()).unwrap_err().contains("keyEnv"));
        }
    }

    #[test]
    fn text_has_a_limit_and_encrypted_text_still_fits() {
        let large = "x".repeat(BLASTO_CRYPTO_LIMIT);
        for action in ["sha256", "encrypt", "hexEncode"] {
            assert!(check(action, &large, "").is_ok());
            assert!(check(action, &format!("{large}x"), "").is_err());
        }
        // A nonce and a tag add 28 bytes. Base64 turns 3 bytes into 4 letters.
        assert!((BLASTO_CRYPTO_LIMIT + 28).div_ceil(3) * 4 <= 2 * BLASTO_CRYPTO_LIMIT);
        let encoded = large.repeat(2);
        for action in ["decrypt", "base64Decode", "base64UrlDecode", "hexDecode"] {
            assert!(check(action, &encoded, "").is_ok());
            assert!(check(action, &format!("{encoded}x"), "").is_err());
        }

        assert_eq!(blasto_crypto_text(b"Tea".to_vec()).unwrap(), "Tea");
        assert!(blasto_crypto_text(vec![0xff]).is_err());
        assert!(blasto_crypto_text(b"a\0b".to_vec()).is_err());
    }

    #[test]
    fn both_hosts_handle_each_action_and_give_the_same_reasons() {
        let worker = MODULE.worker.as_ref().unwrap();
        for function in MODULE.functions {
            let name = function.name;
            assert!(MODULE.runtime.contains(&format!("\"{name}\"")), "{name}");
            assert!(MODULE.native.contains(&format!("\"{name}\" => ")), "{name}");
            let password = matches!(name, "hashPassword" | "verifyPassword");
            let case = format!("case '{name}':");
            assert_eq!(worker.javascript.contains(&case), !password, "{name}");
            assert_eq!(worker.rust.contains(&format!("\"{name}\"")), password);
        }
        let native = [MODULE.runtime, MODULE.native].concat();
        for reason in [
            "missing environment variable ",
            "must hold a 32-byte key in base64 or hex",
            "the encrypted text was changed or the key is different",
            "the text is not valid base64",
            "the text is not valid base64url",
            "the text is not valid hex",
            "the decoded data is not UTF-8 text",
            "the crypto call failed",
        ] {
            assert!(native.contains(reason), "{reason}");
            assert!(worker.javascript.contains(reason), "{reason}");
        }
    }
}
