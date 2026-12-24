//! `blasto:aws`: S3, SQS and Secrets Manager through the official AWS SDK.
use super::{Function, Input, Module, OptionField, OptionKind};

const OBJECT: &[Input] = &[Input::Text("bucket"), Input::Text("key")];

pub(super) static MODULE: Module = Module {
    name: "aws",
    uses_http: false,
    functions: &[
        Function {
            name: "s3Get",
            rust: "blasto_aws_s3_get",
            inputs: OBJECT,
        },
        Function {
            name: "s3Put",
            rust: "blasto_aws_s3_put",
            inputs: &[
                Input::Text("bucket"),
                Input::Text("key"),
                Input::Text("body"),
            ],
        },
        Function {
            name: "s3Delete",
            rust: "blasto_aws_s3_delete",
            inputs: OBJECT,
        },
        Function {
            name: "sqsSend",
            rust: "blasto_aws_sqs_send",
            inputs: &[Input::Text("queueUrl"), Input::Text("message")],
        },
        Function {
            name: "getSecret",
            rust: "blasto_aws_get_secret",
            inputs: &[Input::Text("secretId")],
        },
    ],
    // No option holds a key. The SDK finds credentials by itself.
    options: &[OptionField {
        name: "regionEnv",
        rust: "region_env",
        kind: OptionKind::Env,
    }],
    options_type: "BlastoAwsOptions",
    renamed: &[
        ("getObject", "s3Get"),
        ("putObject", "s3Put"),
        ("deleteObject", "s3Delete"),
        ("sendMessage", "sqsSend"),
        ("getSecretValue", "getSecret"),
    ],
    runtime: include_str!("aws.rs.template"),
    offline: include_str!("aws_offline.rs.template"),
    native: include_str!("aws_native.rs.template"),
    crates: include_str!("aws.crates.template"),
    // The SDK opens its own TLS connections from Rust. A Worker cannot run it.
    worker: None,
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("aws.rs.template");

    const QUEUE: &str = "https://sqs.us-east-1.amazonaws.com/123456789012/orders";

    // Show what the SDK would receive.
    fn blasto_aws_transport(request: BlastoAwsRequest) -> Result<String, String> {
        let BlastoAwsRequest {
            action,
            target,
            key,
            body,
            region_env,
        } = request;
        let region = region_env.unwrap_or("default");
        Ok(format!("{action} {target} [{key}] [{body}] {region}"))
    }

    #[test]
    fn each_call_sends_its_own_parts() {
        let none = BlastoAwsOptions::default;
        let bucket = || "cafe-menu".to_owned();
        let key = || "today.txt".to_owned();
        for (result, expected) in [
            (
                blasto_aws_s3_get(bucket(), key(), none()),
                "s3Get cafe-menu [today.txt] [] default".to_owned(),
            ),
            (
                blasto_aws_s3_put(bucket(), key(), "Tea".into(), none()),
                "s3Put cafe-menu [today.txt] [Tea] default".to_owned(),
            ),
            (
                blasto_aws_s3_delete(bucket(), key(), none()),
                "s3Delete cafe-menu [today.txt] [] default".to_owned(),
            ),
            (
                blasto_aws_sqs_send(QUEUE.into(), "Tea".into(), none()),
                format!("sqsSend {QUEUE} [] [Tea] default"),
            ),
            (
                blasto_aws_get_secret("menu-key".into(), none()),
                "getSecret menu-key [] [] default".to_owned(),
            ),
        ] {
            assert_eq!(result.unwrap(), expected);
        }
        let options = BlastoAwsOptions {
            region_env: Some("CAFE_REGION"),
        };
        let secret = blasto_aws_get_secret("menu-key".into(), options);
        assert!(secret.unwrap().ends_with("CAFE_REGION"));
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let none = BlastoAwsOptions::default;
        let get = |bucket: &str, key: &str| blasto_aws_s3_get(bucket.into(), key.into(), none());
        assert!(get(&"x".repeat(63), &"x".repeat(1024)).is_ok());
        for bucket in ["", "ab", "a/b", "-menu", "menu.", "a b", &"x".repeat(64)] {
            assert!(get(bucket, "today").unwrap_err().contains("bucket name"));
        }
        for key in ["", "a\0b", &"x".repeat(1025)] {
            assert!(get("cafe-menu", key).unwrap_err().contains("1024 bytes"));
        }

        let send = |to: &str, text: &str| blasto_aws_sqs_send(to.into(), text.into(), none());
        for queue in ["", "orders", "ftp://sqs.test/a", "https://sqs.test/a b"] {
            assert!(send(queue, "Tea").unwrap_err().contains("full address"));
        }
        let fifo = format!("{QUEUE}.fifo");
        assert!(send(&fifo, "Tea").unwrap_err().contains("not FIFO"));
        assert!(send(QUEUE, "").unwrap_err().contains("empty"));

        for name in ["", "a\nb", &"x".repeat(2049)] {
            assert!(blasto_aws_get_secret(name.into(), none()).is_err());
        }

        let large = "x".repeat(BLASTO_AWS_LIMIT);
        assert!(send(QUEUE, &large).is_ok());
        assert!(blasto_aws_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(send(QUEUE, &large).is_err());
        assert!(blasto_aws_text(large.into_bytes()).is_err());
        assert!(blasto_aws_text(vec![0xff]).is_err());
    }

    #[test]
    fn a_region_cannot_change_the_address() {
        for (region, valid) in [
            ("us-east-1", true),
            ("eu-central-2", true),
            ("", false),
            ("US-EAST-1", false),
            ("us-east-1.example.test/", false),
        ] {
            assert_eq!(blasto_aws_region_name(region), valid, "{region}");
        }
    }

    #[test]
    fn a_rejection_shows_only_a_short_code() {
        for (code, reason) in [
            ("NoSuchKey", "under this key"),
            ("AWS.SimpleQueueService.NonExistentQueue", "this address"),
            ("ResourceNotFoundException", "in this region"),
            ("AccessDenied", "may not do that"),
            ("ExpiredToken", "have expired"),
            ("InvalidAccessKeyId", "refused the credentials"),
            ("SlowDown", "with code SlowDown"),
        ] {
            let text = blasto_aws_rejected(Some(code));
            assert!(text.ends_with(reason), "{text}");
        }
        let long = "x".repeat(65);
        for code in [None, Some(""), Some("sample Key"), Some(long.as_str())] {
            assert_eq!(blasto_aws_rejected(code), "AWS rejected the request");
        }
    }
}
