//! Compile the remaining REST modules and run them against a mock on 127.0.0.1.
//!
//! `cargo test --offline` compiles the generated Rust with the small `reqwest`
//! stand-in in `tests/support`. No test calls an outside service.
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

#[derive(Clone, Debug)]
struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", String::as_str)
    }

    fn text(&self) -> &str {
        std::str::from_utf8(&self.body).unwrap()
    }
}

struct Mock {
    url: String,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Mock {
    fn new(status: u16, body: &'static [u8]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || serve(stream, &log, status, body));
            }
        });
        Self { url, seen }
    }

    fn all(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}

fn serve(
    stream: TcpStream,
    log: &Mutex<Vec<Request>>,
    status: u16,
    body: &'static [u8],
) -> Option<()> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .ok()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut start = line.split_whitespace().map(str::to_owned);
    let (method, path) = (start.next()?, start.next()?);
    let mut headers = HashMap::new();
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.trim_end().split_once(':') else {
            break;
        };
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    let size = headers
        .get("content-length")
        .and_then(|size| size.parse().ok());
    let mut payload = vec![0; size.unwrap_or(0)];
    reader.read_exact(&mut payload).ok()?;
    log.lock().unwrap().push(Request {
        method,
        path,
        headers,
        body: payload,
    });
    let head = format!(
        "HTTP/1.1 {status} Mock\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let stream = reader.get_mut();
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(body).ok()?;
    stream.flush().ok()
}

struct Op {
    call: &'static str,
    method: &'static str,
    path: &'static str,
    body: &'static str,
    expect: &'static str,
}

struct Case {
    module: &'static str,
    imports: &'static str,
    token: &'static str,
    url: &'static str,
    name: &'static str,
    ops: &'static [Op],
    reply: &'static [u8],
}

const JSON: &[u8] = br#"{"ok":true}"#;
const OK: &str = r#"{"ok":true}"#;

const CASES: &[Case] = &[
    Case {
        module: "gsheets",
        imports: "getSpreadsheet, updateValues",
        token: "GOOGLE_SHEETS_ACCESS_TOKEN",
        url: "GOOGLE_SHEETS_API_URL",
        name: "Google Sheets",
        ops: &[
            Op {
                call: r#"getSpreadsheet("abc123")"#,
                method: "GET",
                path: "/v4/spreadsheets/abc123",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"updateValues("abc123", "A1", "{\"values\":[[\"Tea\"]]}")"#,
                method: "PUT",
                path: "/v4/spreadsheets/abc123/values/A1",
                body: r#"{"values":[["Tea"]]}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "gslides",
        imports: "getPresentation, createPresentation",
        token: "GOOGLE_SLIDES_ACCESS_TOKEN",
        url: "GOOGLE_SLIDES_API_URL",
        name: "Google Slides",
        ops: &[
            Op {
                call: r#"getPresentation("abc123")"#,
                method: "GET",
                path: "/v1/presentations/abc123",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createPresentation("{\"title\":\"Menu\"}")"#,
                method: "POST",
                path: "/v1/presentations",
                body: r#"{"title":"Menu"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "gcalendar",
        imports: "listEvents, createEvent",
        token: "GOOGLE_CALENDAR_ACCESS_TOKEN",
        url: "GOOGLE_CALENDAR_API_URL",
        name: "Google Calendar",
        ops: &[
            Op {
                call: r#"listEvents("tea")"#,
                method: "GET",
                path: "/calendar/v3/calendars/primary/events",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createEvent("{\"summary\":\"Tea\"}")"#,
                method: "POST",
                path: "/calendar/v3/calendars/primary/events",
                body: r#"{"summary":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "gcontacts",
        imports: "listContacts, createContact",
        token: "GOOGLE_CONTACTS_ACCESS_TOKEN",
        url: "GOOGLE_CONTACTS_API_URL",
        name: "Google Contacts",
        ops: &[
            Op {
                call: r#"listContacts("tea")"#,
                method: "GET",
                path: "/v1/people/me/connections",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createContact("{\"names\":[{\"givenName\":\"Sam\"}]}")"#,
                method: "POST",
                path: "/v1/people:createContact",
                body: r#"{"names":[{"givenName":"Sam"}]}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "teams",
        imports: "listTeams, sendMessage",
        token: "TEAMS_ACCESS_TOKEN",
        url: "TEAMS_API_URL",
        name: "Microsoft Teams",
        ops: &[
            Op {
                call: "listTeams()",
                method: "GET",
                path: "/v1.0/me/joinedTeams",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"sendMessage("team1", "chan1", "{\"body\":{\"content\":\"Tea\"}}")"#,
                method: "POST",
                path: "/v1.0/teams/team1/channels/chan1/messages",
                body: r#"{"body":{"content":"Tea"}}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "mscalendar",
        imports: "listEvents, createEvent",
        token: "MSCALENDAR_ACCESS_TOKEN",
        url: "MSCALENDAR_API_URL",
        name: "Microsoft Calendar",
        ops: &[
            Op {
                call: r#"listEvents("tea")"#,
                method: "GET",
                path: "/v1.0/me/events",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createEvent("{\"subject\":\"Tea\"}")"#,
                method: "POST",
                path: "/v1.0/me/events",
                body: r#"{"subject":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "paypal",
        imports: "getOrder, createOrder",
        token: "PAYPAL_ACCESS_TOKEN",
        url: "PAYPAL_API_URL",
        name: "PayPal",
        ops: &[
            Op {
                call: r#"getOrder("abc123")"#,
                method: "GET",
                path: "/v2/checkout/orders/abc123",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createOrder("{\"intent\":\"CAPTURE\"}")"#,
                method: "POST",
                path: "/v2/checkout/orders",
                body: r#"{"intent":"CAPTURE"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "amazon",
        imports: "listOrders, getOrder",
        token: "AMAZON_ACCESS_TOKEN",
        url: "AMAZON_API_URL",
        name: "Amazon Selling Partner",
        ops: &[
            Op {
                call: r#"listOrders("tea")"#,
                method: "GET",
                path: "/orders/v0/orders",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"getOrder("abc123")"#,
                method: "GET",
                path: "/orders/v0/orders/abc123",
                body: "",
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "x",
        imports: "searchPosts, createPost",
        token: "X_ACCESS_TOKEN",
        url: "X_API_URL",
        name: "X",
        ops: &[
            Op {
                call: r#"searchPosts("tea")"#,
                method: "GET",
                path: "/2/tweets/search/recent",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createPost("{\"text\":\"Tea\"}")"#,
                method: "POST",
                path: "/2/tweets",
                body: r#"{"text":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "meta",
        imports: "listPosts, createPost",
        token: "META_ACCESS_TOKEN",
        url: "META_API_URL",
        name: "Meta",
        ops: &[
            Op {
                call: r#"listPosts("abc123")"#,
                method: "GET",
                path: "/v21.0/abc123/feed",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createPost("abc123", "{\"message\":\"Tea\"}")"#,
                method: "POST",
                path: "/v21.0/abc123/feed",
                body: r#"{"message":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "linkedin",
        imports: "getProfile, createPost",
        token: "LINKEDIN_ACCESS_TOKEN",
        url: "LINKEDIN_API_URL",
        name: "LinkedIn",
        ops: &[
            Op {
                call: "getProfile()",
                method: "GET",
                path: "/v2/userinfo",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createPost("{\"text\":\"Tea\"}")"#,
                method: "POST",
                path: "/v2/ugcPosts",
                body: r#"{"text":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "youtube",
        imports: "search, getVideo",
        token: "YOUTUBE_ACCESS_TOKEN",
        url: "YOUTUBE_API_URL",
        name: "YouTube",
        ops: &[
            Op {
                call: r#"search("tea")"#,
                method: "GET",
                path: "/youtube/v3/search",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"getVideo("abc123")"#,
                method: "GET",
                path: "/youtube/v3/videos",
                body: "",
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "tiktok",
        imports: "listVideos, getVideo",
        token: "TIKTOK_ACCESS_TOKEN",
        url: "TIKTOK_API_URL",
        name: "TikTok",
        ops: &[
            Op {
                call: r#"listVideos("")"#,
                method: "POST",
                path: "/v2/video/list/",
                body: r#"{"max_count":20}"#,
                expect: OK,
            },
            Op {
                call: r#"getVideo("abc123")"#,
                method: "POST",
                path: "/v2/video/query/",
                body: r#"{"filters":{"video_ids":["abc123"]}}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "reddit",
        imports: "listPosts, submitPost",
        token: "REDDIT_ACCESS_TOKEN",
        url: "REDDIT_API_URL",
        name: "Reddit",
        ops: &[
            Op {
                call: r#"listPosts("cafe")"#,
                method: "GET",
                path: "/r/cafe/hot",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"submitPost("{\"title\":\"Tea\"}")"#,
                method: "POST",
                path: "/api/submit",
                body: r#"{"title":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "asana",
        imports: "listTasks, createTask",
        token: "ASANA_ACCESS_TOKEN",
        url: "ASANA_API_URL",
        name: "Asana",
        ops: &[
            Op {
                call: r#"listTasks("tea")"#,
                method: "GET",
                path: "/api/1.0/tasks",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createTask("{\"name\":\"Tea\"}")"#,
                method: "POST",
                path: "/api/1.0/tasks",
                body: r#"{"name":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "clickup",
        imports: "listTasks, createTask",
        token: "CLICKUP_ACCESS_TOKEN",
        url: "CLICKUP_API_URL",
        name: "ClickUp",
        ops: &[
            Op {
                call: r#"listTasks("abc123")"#,
                method: "GET",
                path: "/api/v2/list/abc123/task",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createTask("abc123", "{\"name\":\"Tea\"}")"#,
                method: "POST",
                path: "/api/v2/list/abc123/task",
                body: r#"{"name":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
    Case {
        module: "trello",
        imports: "listBoards, createCard",
        token: "TRELLO_ACCESS_TOKEN",
        url: "TRELLO_API_URL",
        name: "Trello",
        ops: &[
            Op {
                call: "listBoards()",
                method: "GET",
                path: "/1/members/me/boards",
                body: "",
                expect: OK,
            },
            Op {
                call: r#"createCard("{\"name\":\"Tea\"}")"#,
                method: "POST",
                path: "/1/cards",
                body: r#"{"name":"Tea"}"#,
                expect: OK,
            },
        ],
        reply: JSON,
    },
];

fn source(case: &Case) -> String {
    let mut text = format!(
        "import {{ {} }} from \"blasto:{}\";\nfunction show(reply: string): void {{\n    console.log(reply);\n}}\nfunction main(): void {{\n",
        case.imports, case.module
    );
    for op in case.ops {
        text += &format!(
            "    if (const reply = {}) {{\n        show(reply);\n    }} else (const reason) {{\n        show(\"failed \" + reason);\n    }}\n",
            op.call
        );
    }
    text += "}\n";
    text
}

fn finish(command: &mut Command) {
    let output = command.output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}\n{stderr}");
}

fn program(case: &Case) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("third party {}", case.module));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.blasto"), source(case)).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_blasto"));
    finish(command.current_dir(&dir).args([
        "build",
        "main.blasto",
        "--emit=rust",
        "-o",
        "main.rs",
    ]));
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/reqwest.rs");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut command = Command::new(&rustc);
    command
        .current_dir(&dir)
        .args(["--edition=2021", "--crate-type=rlib"]);
    finish(
        command
            .args(["--cap-lints=allow", "--crate-name=reqwest"])
            .arg(&library),
    );
    let binary = format!("main{}", std::env::consts::EXE_SUFFIX);
    let mut command = Command::new(&rustc);
    command
        .current_dir(&dir)
        .args(["--edition=2021", "main.rs", "-o"]);
    finish(
        command
            .arg(&binary)
            .args(["--extern", "reqwest=libreqwest.rlib"]),
    );
    dir.join(binary)
}

fn programs() -> &'static HashMap<&'static str, PathBuf> {
    static PROGRAMS: OnceLock<HashMap<&'static str, PathBuf>> = OnceLock::new();
    PROGRAMS.get_or_init(|| {
        CASES
            .iter()
            .map(|case| (case.module, program(case)))
            .collect()
    })
}

fn run(case: &Case, mock: &Mock) -> String {
    let mut command = Command::new(&programs()[case.module]);
    for name in ["http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
        command.env_remove(name);
    }
    command.env(case.url, &mock.url);
    command.env(case.token, "sample-token");
    let output = command.output().unwrap();
    assert!(output.status.success(), "{} {output:?}", case.module);
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn path_matches(seen: &str, expected: &str) -> bool {
    seen == expected
        || seen.starts_with(&format!("{expected}&"))
        || (!expected.contains('?') && seen.starts_with(&format!("{expected}?")))
}

#[test]
fn every_module_reaches_the_mock_server() {
    for case in CASES {
        let mock = Mock::new(200, case.reply);
        let reply = run(case, &mock);
        let expected = case
            .ops
            .iter()
            .map(|op| op.expect)
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(reply, expected, "{}", case.module);
        let seen = mock.all();
        assert_eq!(seen.len(), case.ops.len(), "{} {seen:?}", case.module);
        for (op, request) in case.ops.iter().zip(seen.iter()) {
            assert_eq!(request.method, op.method, "{} {}", case.module, op.call);
            assert!(
                path_matches(&request.path, op.path),
                "{} {} {}",
                case.module,
                op.path,
                request.path
            );
            assert_eq!(
                request.header("authorization"),
                "Bearer sample-token",
                "{}",
                case.module
            );
            if !op.body.is_empty() {
                assert_eq!(request.text(), op.body, "{} {}", case.module, op.call);
            }
        }
    }
}

#[test]
fn a_rejected_call_returns_a_reason() {
    for case in CASES {
        let mock = Mock::new(401, br#"{"error":"no"}"#);
        let reply = run(case, &mock);
        let expected = case
            .ops
            .iter()
            .map(|_| {
                format!(
                    "failed {} refused the token. It may have expired",
                    case.name
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(reply, expected, "{}", case.module);
    }
}
