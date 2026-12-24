//! Compile Hybrid SDK programs and run them against a mock server on 127.0.0.1.
//!
//! `cargo test --offline` cannot download packages. These tests compile the
//! generated Rust with the small `reqwest` stand-in in `tests/support`.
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
    expect: &'static str,
}

struct Case {
    module: &'static str,
    imports: &'static str,
    ops: &'static [Op],
    auth: Auth,
    reply: &'static [u8],
}

enum Auth {
    Bearer,
    Basic,
    Header(&'static str),
    Prefix(&'static str),
    Query(&'static str),
    Json,
}

const JSON: &[u8] = br#"{"ok":true}"#;
const OK: &str = r#"{"ok":true}"#;

const CASES: &[Case] = &[
    Case {
        module: "appstore",
        imports: "getTransaction, getTransactionHistory, getSubscriptionStatuses, lookupOrder",
        ops: &[
            Op {
                call: r#"getTransaction("abc123")"#,
                method: "GET",
                path: "/inApps/v1/transactions/abc123",
                expect: OK,
            },
            Op {
                call: r#"getTransactionHistory("abc123")"#,
                method: "GET",
                path: "/inApps/v1/history/abc123",
                expect: OK,
            },
            Op {
                call: r#"getSubscriptionStatuses("abc123")"#,
                method: "GET",
                path: "/inApps/v1/subscriptions/abc123",
                expect: OK,
            },
            Op {
                call: r#"lookupOrder("abc123")"#,
                method: "GET",
                path: "/inApps/v1/lookup/abc123",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "apns",
        imports: "send",
        ops: &[Op {
            call: r#"send("abc123", "{\"aps\":{}}")"#,
            method: "POST",
            path: "/3/device/abc123",
            expect: "",
        }],
        auth: Auth::Bearer,
        reply: b"",
    },
    Case {
        module: "applepay",
        imports: "startSession",
        ops: &[Op {
            call: r#"startSession("{\"ok\":true}")"#,
            method: "POST",
            path: "/paymentservices/startSession",
            expect: OK,
        }],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "cloudkit",
        imports: "queryRecords, lookupRecords, modifyRecords",
        ops: &[
            Op {
                call: r#"queryRecords("iCloud.cafe", "{\"query\":{}}")"#,
                method: "POST",
                path: "/database/1/iCloud.cafe/production/public/records/query",
                expect: OK,
            },
            Op {
                call: r#"lookupRecords("iCloud.cafe", "{\"records\":[]}")"#,
                method: "POST",
                path: "/database/1/iCloud.cafe/production/public/records/lookup",
                expect: OK,
            },
            Op {
                call: r#"modifyRecords("iCloud.cafe", "{\"operations\":[]}")"#,
                method: "POST",
                path: "/database/1/iCloud.cafe/production/public/records/modify",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "quickbooks",
        imports: "getCompany, getInvoice, createInvoice, query",
        ops: &[
            Op {
                call: r#"getCompany("abc123")"#,
                method: "GET",
                path: "/v3/company/abc123/companyinfo/abc123",
                expect: OK,
            },
            Op {
                call: r#"getInvoice("abc123", "inv1")"#,
                method: "GET",
                path: "/v3/company/abc123/invoice/inv1",
                expect: OK,
            },
            Op {
                call: r#"createInvoice("abc123", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v3/company/abc123/invoice",
                expect: OK,
            },
            Op {
                call: r#"query("abc123", "select * from Invoice")"#,
                method: "GET",
                path: "/v3/company/abc123/query?query=select%20*%20from%20Invoice",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "xero",
        imports: "getOrganisation, getInvoices, createInvoice, getContacts",
        ops: &[
            Op {
                call: "getOrganisation()",
                method: "GET",
                path: "/api.xro/2.0/Organisation",
                expect: OK,
            },
            Op {
                call: "getInvoices()",
                method: "GET",
                path: "/api.xro/2.0/Invoices",
                expect: OK,
            },
            Op {
                call: r#"createInvoice("{\"ok\":true}")"#,
                method: "POST",
                path: "/api.xro/2.0/Invoices",
                expect: OK,
            },
            Op {
                call: "getContacts()",
                method: "GET",
                path: "/api.xro/2.0/Contacts",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "plaid",
        imports: "createLinkToken, exchangePublicToken, getAccounts, getTransactions",
        ops: &[
            Op {
                call: r#"createLinkToken("{\"user\":{}}")"#,
                method: "POST",
                path: "/link/token/create",
                expect: OK,
            },
            Op {
                call: r#"exchangePublicToken("{\"public_token\":\"t\"}")"#,
                method: "POST",
                path: "/item/public_token/exchange",
                expect: OK,
            },
            Op {
                call: r#"getAccounts("{\"access_token\":\"t\"}")"#,
                method: "POST",
                path: "/accounts/get",
                expect: OK,
            },
            Op {
                call: r#"getTransactions("{\"access_token\":\"t\"}")"#,
                method: "POST",
                path: "/transactions/get",
                expect: OK,
            },
        ],
        auth: Auth::Json,
        reply: JSON,
    },
    Case {
        module: "coinbase",
        imports: "getAccounts, getAccount, sendMoney, getExchangeRates",
        ops: &[
            Op {
                call: "getAccounts()",
                method: "GET",
                path: "/v2/accounts",
                expect: OK,
            },
            Op {
                call: r#"getAccount("abc123")"#,
                method: "GET",
                path: "/v2/accounts/abc123",
                expect: OK,
            },
            Op {
                call: r#"sendMoney("abc123", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v2/accounts/abc123/transactions",
                expect: OK,
            },
            Op {
                call: "getExchangeRates()",
                method: "GET",
                path: "/v2/exchange-rates",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "zendesk",
        imports: "getTicket, createTicket, listTickets, updateTicket",
        ops: &[
            Op {
                call: r#"getTicket("abc123")"#,
                method: "GET",
                path: "/api/v2/tickets/abc123.json",
                expect: OK,
            },
            Op {
                call: r#"createTicket("{\"ok\":true}")"#,
                method: "POST",
                path: "/api/v2/tickets.json",
                expect: OK,
            },
            Op {
                call: "listTickets()",
                method: "GET",
                path: "/api/v2/tickets.json",
                expect: OK,
            },
            Op {
                call: r#"updateTicket("abc123", "{\"ok\":true}")"#,
                method: "PUT",
                path: "/api/v2/tickets/abc123.json",
                expect: OK,
            },
        ],
        auth: Auth::Basic,
        reply: JSON,
    },
    Case {
        module: "intercom",
        imports: "getContact, createContact, listConversations, reply",
        ops: &[
            Op {
                call: r#"getContact("abc123")"#,
                method: "GET",
                path: "/contacts/abc123",
                expect: OK,
            },
            Op {
                call: r#"createContact("{\"ok\":true}")"#,
                method: "POST",
                path: "/contacts",
                expect: OK,
            },
            Op {
                call: "listConversations()",
                method: "GET",
                path: "/conversations",
                expect: OK,
            },
            Op {
                call: r#"reply("abc123", "{\"ok\":true}")"#,
                method: "POST",
                path: "/conversations/abc123/reply",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "freshdesk",
        imports: "getTicket, createTicket, listTickets, updateTicket",
        ops: &[
            Op {
                call: r#"getTicket("abc123")"#,
                method: "GET",
                path: "/api/v2/tickets/abc123",
                expect: OK,
            },
            Op {
                call: r#"createTicket("{\"ok\":true}")"#,
                method: "POST",
                path: "/api/v2/tickets",
                expect: OK,
            },
            Op {
                call: "listTickets()",
                method: "GET",
                path: "/api/v2/tickets",
                expect: OK,
            },
            Op {
                call: r#"updateTicket("abc123", "{\"ok\":true}")"#,
                method: "PUT",
                path: "/api/v2/tickets/abc123",
                expect: OK,
            },
        ],
        auth: Auth::Basic,
        reply: JSON,
    },
    Case {
        module: "shippo",
        imports: "createShipment, getRates, createTransaction, getTracking",
        ops: &[
            Op {
                call: r#"createShipment("{\"ok\":true}")"#,
                method: "POST",
                path: "/shipments/",
                expect: OK,
            },
            Op {
                call: r#"getRates("abc123")"#,
                method: "GET",
                path: "/shipments/abc123/rates/",
                expect: OK,
            },
            Op {
                call: r#"createTransaction("{\"ok\":true}")"#,
                method: "POST",
                path: "/transactions/",
                expect: OK,
            },
            Op {
                call: r#"getTracking("usps", "abc123")"#,
                method: "GET",
                path: "/tracks/usps/abc123",
                expect: OK,
            },
        ],
        auth: Auth::Prefix("ShippoToken "),
        reply: JSON,
    },
    Case {
        module: "easypost",
        imports: "createShipment, buyShipment, getTracker, createTracker",
        ops: &[
            Op {
                call: r#"createShipment("{\"ok\":true}")"#,
                method: "POST",
                path: "/v2/shipments",
                expect: OK,
            },
            Op {
                call: r#"buyShipment("abc123", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v2/shipments/abc123/buy",
                expect: OK,
            },
            Op {
                call: r#"getTracker("abc123")"#,
                method: "GET",
                path: "/v2/trackers/abc123",
                expect: OK,
            },
            Op {
                call: r#"createTracker("{\"ok\":true}")"#,
                method: "POST",
                path: "/v2/trackers",
                expect: OK,
            },
        ],
        auth: Auth::Basic,
        reply: JSON,
    },
    Case {
        module: "ups",
        imports: "track, rate, ship",
        ops: &[
            Op {
                call: r#"track("abc123")"#,
                method: "GET",
                path: "/api/track/v1/details/abc123",
                expect: OK,
            },
            Op {
                call: r#"rate("{\"ok\":true}")"#,
                method: "POST",
                path: "/api/rating/v1/Rate",
                expect: OK,
            },
            Op {
                call: r#"ship("{\"ok\":true}")"#,
                method: "POST",
                path: "/api/shipments/v1/ship",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "fedex",
        imports: "track, rate, ship",
        ops: &[
            Op {
                call: r#"track("{\"ok\":true}")"#,
                method: "POST",
                path: "/track/v1/trackingnumbers",
                expect: OK,
            },
            Op {
                call: r#"rate("{\"ok\":true}")"#,
                method: "POST",
                path: "/rate/v1/rates/quotes",
                expect: OK,
            },
            Op {
                call: r#"ship("{\"ok\":true}")"#,
                method: "POST",
                path: "/ship/v1/shipments",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "usps",
        imports: "track, rate, createLabel",
        ops: &[
            Op {
                call: r#"track("abc123")"#,
                method: "GET",
                path: "/tracking/v3/tracking/abc123",
                expect: OK,
            },
            Op {
                call: r#"rate("{\"ok\":true}")"#,
                method: "POST",
                path: "/prices/v3/base-rates/search",
                expect: OK,
            },
            Op {
                call: r#"createLabel("{\"ok\":true}")"#,
                method: "POST",
                path: "/labels/v3/label",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "mux",
        imports: "createAsset, getAsset, createLiveStream, getLiveStream",
        ops: &[
            Op {
                call: r#"createAsset("{\"ok\":true}")"#,
                method: "POST",
                path: "/video/v1/assets",
                expect: OK,
            },
            Op {
                call: r#"getAsset("abc123")"#,
                method: "GET",
                path: "/video/v1/assets/abc123",
                expect: OK,
            },
            Op {
                call: r#"createLiveStream("{\"ok\":true}")"#,
                method: "POST",
                path: "/video/v1/live-streams",
                expect: OK,
            },
            Op {
                call: r#"getLiveStream("abc123")"#,
                method: "GET",
                path: "/video/v1/live-streams/abc123",
                expect: OK,
            },
        ],
        auth: Auth::Basic,
        reply: JSON,
    },
    Case {
        module: "cloudinary",
        imports: "upload, getResource, deleteResource",
        ops: &[
            Op {
                call: r#"upload("cafe", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v1_1/cafe/image/upload",
                expect: OK,
            },
            Op {
                call: r#"getResource("cafe", "folder/today")"#,
                method: "GET",
                path: "/v1_1/cafe/resources/image/upload/folder/today",
                expect: OK,
            },
            Op {
                call: r#"deleteResource("cafe", "folder/today", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v1_1/cafe/resources/image/upload/folder/today",
                expect: OK,
            },
        ],
        auth: Auth::Basic,
        reply: JSON,
    },
    Case {
        module: "elevenlabs",
        imports: "textToSpeech, listVoices, getVoice",
        ops: &[
            Op {
                call: r#"textToSpeech("abc123", "{\"text\":\"Tea\"}")"#,
                method: "POST",
                path: "/v1/text-to-speech/abc123",
                expect: "eyJvayI6dHJ1ZX0=",
            },
            Op {
                call: "listVoices()",
                method: "GET",
                path: "/v1/voices",
                expect: OK,
            },
            Op {
                call: r#"getVoice("abc123")"#,
                method: "GET",
                path: "/v1/voices/abc123",
                expect: OK,
            },
        ],
        auth: Auth::Header("xi-api-key"),
        reply: JSON,
    },
    Case {
        module: "spotify",
        imports: "getTrack, search, getPlaylist, getMe",
        ops: &[
            Op {
                call: r#"getTrack("abc123")"#,
                method: "GET",
                path: "/v1/tracks/abc123",
                expect: OK,
            },
            Op {
                call: r#"search("tea")"#,
                method: "GET",
                path: "/v1/search?q=tea&type=track",
                expect: OK,
            },
            Op {
                call: r#"getPlaylist("abc123")"#,
                method: "GET",
                path: "/v1/playlists/abc123",
                expect: OK,
            },
            Op {
                call: "getMe()",
                method: "GET",
                path: "/v1/me",
                expect: OK,
            },
        ],
        auth: Auth::Bearer,
        reply: JSON,
    },
    Case {
        module: "figma",
        imports: "getFile, getFileNodes, getComments, postComment",
        ops: &[
            Op {
                call: r#"getFile("abc123")"#,
                method: "GET",
                path: "/v1/files/abc123",
                expect: OK,
            },
            Op {
                call: r#"getFileNodes("abc123", "1:2")"#,
                method: "GET",
                path: "/v1/files/abc123/nodes?ids=1%3A2",
                expect: OK,
            },
            Op {
                call: r#"getComments("abc123")"#,
                method: "GET",
                path: "/v1/files/abc123/comments",
                expect: OK,
            },
            Op {
                call: r#"postComment("abc123", "{\"ok\":true}")"#,
                method: "POST",
                path: "/v1/files/abc123/comments",
                expect: OK,
            },
        ],
        auth: Auth::Header("x-figma-token"),
        reply: JSON,
    },
    Case {
        module: "gmaps",
        imports: "geocode, reverseGeocode, directions, distanceMatrix",
        ops: &[
            Op {
                call: r#"geocode("Tea shop")"#,
                method: "GET",
                path: "/maps/api/geocode/json?address=Tea%20shop",
                expect: OK,
            },
            Op {
                call: r#"reverseGeocode("1.2,3.4")"#,
                method: "GET",
                path: "/maps/api/geocode/json?latlng=1.2%2C3.4",
                expect: OK,
            },
            Op {
                call: r#"directions("A", "B")"#,
                method: "GET",
                path: "/maps/api/directions/json?origin=A&destination=B",
                expect: OK,
            },
            Op {
                call: r#"distanceMatrix("A", "B")"#,
                method: "GET",
                path: "/maps/api/distancematrix/json?origins=A&destinations=B",
                expect: OK,
            },
        ],
        auth: Auth::Query("key"),
        reply: JSON,
    },
    Case {
        module: "mapbox",
        imports: "geocode, reverseGeocode, directions",
        ops: &[
            Op {
                call: r#"geocode("Tea shop")"#,
                method: "GET",
                path: "/geocoding/v5/mapbox.places/Tea%20shop.json",
                expect: OK,
            },
            Op {
                call: r#"reverseGeocode("1.2,3.4")"#,
                method: "GET",
                path: "/geocoding/v5/mapbox.places/1.2%2C3.4.json",
                expect: OK,
            },
            Op {
                call: r#"directions("1.2,3.4;5.6,7.8")"#,
                method: "GET",
                path: "/directions/v5/mapbox/driving/1.2%2C3.4%3B5.6%2C7.8",
                expect: OK,
            },
        ],
        auth: Auth::Query("access_token"),
        reply: JSON,
    },
    Case {
        module: "openweather",
        imports: "current, forecast, geocode",
        ops: &[
            Op {
                call: r#"current("London")"#,
                method: "GET",
                path: "/data/2.5/weather?q=London",
                expect: OK,
            },
            Op {
                call: r#"forecast("London")"#,
                method: "GET",
                path: "/data/2.5/forecast?q=London",
                expect: OK,
            },
            Op {
                call: r#"geocode("London")"#,
                method: "GET",
                path: "/geo/1.0/direct?q=London",
                expect: OK,
            },
        ],
        auth: Auth::Query("appid"),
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sdk mock {}", case.module));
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

fn run(case: &Case, mock: &Mock, extra: &[(&str, &str)]) -> String {
    let mut command = Command::new(&programs()[case.module]);
    for name in ["http_proxy", "HTTP_PROXY", "all_proxy", "ALL_PROXY"] {
        command.env_remove(name);
    }
    command.env(base_env(case.module), &mock.url);
    command.env("APPSTORE_TOKEN", "sample-token");
    command.env("APNS_TOKEN", "sample-token");
    command.env("APNS_TOPIC", "com.cafe.app");
    command.env("APPLEPAY_TOKEN", "sample-token");
    command.env("CLOUDKIT_TOKEN", "sample-token");
    command.env("QUICKBOOKS_TOKEN", "sample-token");
    command.env("XERO_TOKEN", "sample-token");
    command.env("XERO_TENANT_ID", "tenant-1");
    command.env("PLAID_CLIENT_ID", "client-1");
    command.env("PLAID_SECRET", "secret-1");
    command.env("COINBASE_TOKEN", "sample-token");
    command.env("ZENDESK_BASIC", "cafe/token:sample");
    command.env("INTERCOM_TOKEN", "sample-token");
    command.env("FRESHDESK_BASIC", "sample-key:X");
    command.env("SHIPPO_TOKEN", "sample-token");
    command.env("EASYPOST_KEY", "sample-key");
    command.env("UPS_TOKEN", "sample-token");
    command.env("FEDEX_TOKEN", "sample-token");
    command.env("USPS_TOKEN", "sample-token");
    command.env("MUX_BASIC", "token-id:token-secret");
    command.env("CLOUDINARY_BASIC", "api-key:api-secret");
    command.env("ELEVENLABS_KEY", "sample-key");
    command.env("SPOTIFY_TOKEN", "sample-token");
    command.env("FIGMA_TOKEN", "sample-token");
    command.env("GMAPS_KEY", "sample-key");
    command.env("MAPBOX_TOKEN", "sample-token");
    command.env("OPENWEATHER_KEY", "sample-key");
    for (name, value) in extra {
        command.env(name, value);
    }
    let output = command.output().unwrap();
    assert!(output.status.success(), "{} {output:?}", case.module);
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn base_env(module: &str) -> &'static str {
    match module {
        "appstore" => "APPSTORE_BASE_URL",
        "apns" => "APNS_BASE_URL",
        "applepay" => "APPLEPAY_BASE_URL",
        "cloudkit" => "CLOUDKIT_BASE_URL",
        "quickbooks" => "QUICKBOOKS_BASE_URL",
        "xero" => "XERO_BASE_URL",
        "plaid" => "PLAID_BASE_URL",
        "coinbase" => "COINBASE_BASE_URL",
        "zendesk" => "ZENDESK_BASE_URL",
        "intercom" => "INTERCOM_BASE_URL",
        "freshdesk" => "FRESHDESK_BASE_URL",
        "shippo" => "SHIPPO_BASE_URL",
        "easypost" => "EASYPOST_BASE_URL",
        "ups" => "UPS_BASE_URL",
        "fedex" => "FEDEX_BASE_URL",
        "usps" => "USPS_BASE_URL",
        "mux" => "MUX_BASE_URL",
        "cloudinary" => "CLOUDINARY_BASE_URL",
        "elevenlabs" => "ELEVENLABS_BASE_URL",
        "spotify" => "SPOTIFY_BASE_URL",
        "figma" => "FIGMA_BASE_URL",
        "gmaps" => "GMAPS_BASE_URL",
        "mapbox" => "MAPBOX_BASE_URL",
        "openweather" => "OPENWEATHER_BASE_URL",
        _ => unreachable!(),
    }
}

fn path_matches(seen: &str, expected: &str) -> bool {
    seen == expected
        || seen.starts_with(&format!("{expected}&"))
        || (!expected.contains('?') && seen.starts_with(&format!("{expected}?")))
}

fn check_auth(case: &Case, seen: &Request) {
    match case.auth {
        Auth::Bearer => assert_eq!(seen.header("authorization"), "Bearer sample-token"),
        Auth::Basic => {
            let value = seen.header("authorization");
            assert!(value.starts_with("Basic "), "{value}");
        }
        Auth::Header(header) => {
            let got = seen.header(header);
            assert!(
                got == "sample-key" || got == "sample-token",
                "{} {got}",
                case.module
            );
        }
        Auth::Prefix(prefix) => {
            assert_eq!(
                seen.header("authorization"),
                format!("{prefix}sample-token")
            );
        }
        Auth::Query(name) => {
            assert!(
                seen.path.contains(&format!("{name}=")),
                "{} {}",
                case.module,
                seen.path
            );
        }
        Auth::Json => {
            assert!(seen.text().contains("client_id"), "{}", seen.text());
            assert!(seen.text().contains("secret"), "{}", seen.text());
        }
    }
}

#[test]
fn every_sdk_reaches_the_mock_server() {
    for case in CASES {
        let mock = Mock::new(200, case.reply);
        let reply = run(case, &mock, &[]);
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
            check_auth(case, request);
        }
    }
}

#[test]
fn a_rejected_call_returns_a_structured_error() {
    for case in CASES {
        let mock = Mock::new(401, br#"{"error":"no"}"#);
        let reply = run(case, &mock, &[]);
        let expected = case
            .ops
            .iter()
            .map(|_| r#"failed {"ok":false,"status":401,"code":"unauthorized"}"#)
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(reply, expected, "{}", case.module);
    }
}

#[test]
fn apns_and_xero_send_their_extra_headers() {
    let apns = CASES.iter().find(|case| case.module == "apns").unwrap();
    let mock = Mock::new(200, b"");
    run(apns, &mock, &[]);
    assert_eq!(mock.all()[0].header("apns-topic"), "com.cafe.app");

    let xero = CASES.iter().find(|case| case.module == "xero").unwrap();
    let mock = Mock::new(200, br#"{"ok":true}"#);
    run(xero, &mock, &[]);
    for seen in mock.all() {
        assert_eq!(seen.header("xero-tenant-id"), "tenant-1");
    }
}
