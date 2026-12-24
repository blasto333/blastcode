#!/usr/bin/env python3
"""Write the Phase 4B Hybrid SDK modules. Run from the repository root."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "src" / "stdlib"

# auth: bearer, header:Name, prefix:Name:Prefix, basic, query:name, json:field=ENV,...
SDKS = [
    {
        "name": "appstore",
        "title": "App Store Server API",
        "base": "https://api.storekit.itunes.apple.com",
        "base_env": "APPSTORE_BASE_URL",
        "token_env": "APPSTORE_TOKEN",
        "auth": "bearer",
        "ops": [
            ("getTransaction", "GET", "/inApps/v1/transactions/{id}", ["id"], None),
            ("getTransactionHistory", "GET", "/inApps/v1/history/{id}", ["id"], None),
            ("getSubscriptionStatuses", "GET", "/inApps/v1/subscriptions/{id}", ["id"], None),
            ("lookupOrder", "GET", "/inApps/v1/lookup/{id}", ["id"], None),
        ],
    },
    {
        "name": "apns",
        "title": "Apple Push Notification service",
        "base": "https://api.push.apple.com",
        "base_env": "APNS_BASE_URL",
        "token_env": "APNS_TOKEN",
        "auth": "bearer",
        "extra_env": [("topicEnv", "topic_env", "APNS_TOPIC")],
        "header_env": [("apns-topic", "APNS_TOPIC", "topicEnv")],
        "ops": [
            ("send", "POST", "/3/device/{id}", ["id"], "json"),
        ],
    },
    {
        "name": "applepay",
        "title": "Apple Pay",
        "base": "https://apple-pay-gateway.apple.com",
        "base_env": "APPLEPAY_BASE_URL",
        "token_env": "APPLEPAY_TOKEN",
        "auth": "bearer",
        "ops": [
            ("startSession", "POST", "/paymentservices/startSession", [], "json"),
        ],
    },
    {
        "name": "cloudkit",
        "title": "CloudKit",
        "base": "https://api.apple-cloudkit.com",
        "base_env": "CLOUDKIT_BASE_URL",
        "token_env": "CLOUDKIT_TOKEN",
        "auth": "bearer",
        "ops": [
            ("queryRecords", "POST", "/database/1/{id}/production/public/records/query", ["id"], "json"),
            ("lookupRecords", "POST", "/database/1/{id}/production/public/records/lookup", ["id"], "json"),
            ("modifyRecords", "POST", "/database/1/{id}/production/public/records/modify", ["id"], "json"),
        ],
    },
    {
        "name": "quickbooks",
        "title": "QuickBooks",
        "base": "https://quickbooks.api.intuit.com",
        "base_env": "QUICKBOOKS_BASE_URL",
        "token_env": "QUICKBOOKS_TOKEN",
        "auth": "bearer",
        "ops": [
            ("getCompany", "GET", "/v3/company/{id}/companyinfo/{id}", ["id"], None),
            ("getInvoice", "GET", "/v3/company/{companyId}/invoice/{id}", ["companyId", "id"], None),
            ("createInvoice", "POST", "/v3/company/{id}/invoice", ["id"], "json"),
            ("query", "GET", "/v3/company/{id}/query", ["id"], "query:query"),
        ],
    },
    {
        "name": "xero",
        "title": "Xero",
        "base": "https://api.xero.com",
        "base_env": "XERO_BASE_URL",
        "token_env": "XERO_TOKEN",
        "auth": "bearer",
        "extra_env": [("tenantEnv", "tenant_env", "XERO_TENANT_ID")],
        "header_env": [("xero-tenant-id", "XERO_TENANT_ID", "tenantEnv")],
        "ops": [
            ("getOrganisation", "GET", "/api.xro/2.0/Organisation", [], None),
            ("getInvoices", "GET", "/api.xro/2.0/Invoices", [], None),
            ("createInvoice", "POST", "/api.xro/2.0/Invoices", [], "json"),
            ("getContacts", "GET", "/api.xro/2.0/Contacts", [], None),
        ],
    },
    {
        "name": "plaid",
        "title": "Plaid",
        "base": "https://production.plaid.com",
        "base_env": "PLAID_BASE_URL",
        "token_env": "PLAID_SECRET",
        "auth": "json:client_id=PLAID_CLIENT_ID,secret=PLAID_SECRET",
        "extra_env": [("clientIdEnv", "client_id_env", "PLAID_CLIENT_ID")],
        "ops": [
            ("createLinkToken", "POST", "/link/token/create", [], "json"),
            ("exchangePublicToken", "POST", "/item/public_token/exchange", [], "json"),
            ("getAccounts", "POST", "/accounts/get", [], "json"),
            ("getTransactions", "POST", "/transactions/get", [], "json"),
        ],
    },
    {
        "name": "coinbase",
        "title": "Coinbase",
        "base": "https://api.coinbase.com",
        "base_env": "COINBASE_BASE_URL",
        "token_env": "COINBASE_TOKEN",
        "auth": "bearer",
        "ops": [
            ("getAccounts", "GET", "/v2/accounts", [], None),
            ("getAccount", "GET", "/v2/accounts/{id}", ["id"], None),
            ("sendMoney", "POST", "/v2/accounts/{id}/transactions", ["id"], "json"),
            ("getExchangeRates", "GET", "/v2/exchange-rates", [], None),
        ],
    },
    {
        "name": "zendesk",
        "title": "Zendesk",
        "base": "https://example.zendesk.com",
        "base_env": "ZENDESK_BASE_URL",
        "token_env": "ZENDESK_BASIC",
        "auth": "basic",
        "ops": [
            ("getTicket", "GET", "/api/v2/tickets/{id}.json", ["id"], None),
            ("createTicket", "POST", "/api/v2/tickets.json", [], "json"),
            ("listTickets", "GET", "/api/v2/tickets.json", [], None),
            ("updateTicket", "PUT", "/api/v2/tickets/{id}.json", ["id"], "json"),
        ],
    },
    {
        "name": "intercom",
        "title": "Intercom",
        "base": "https://api.intercom.io",
        "base_env": "INTERCOM_BASE_URL",
        "token_env": "INTERCOM_TOKEN",
        "auth": "bearer",
        "ops": [
            ("getContact", "GET", "/contacts/{id}", ["id"], None),
            ("createContact", "POST", "/contacts", [], "json"),
            ("listConversations", "GET", "/conversations", [], None),
            ("reply", "POST", "/conversations/{id}/reply", ["id"], "json"),
        ],
    },
    {
        "name": "freshdesk",
        "title": "Freshdesk",
        "base": "https://example.freshdesk.com",
        "base_env": "FRESHDESK_BASE_URL",
        "token_env": "FRESHDESK_BASIC",
        "auth": "basic",
        "ops": [
            ("getTicket", "GET", "/api/v2/tickets/{id}", ["id"], None),
            ("createTicket", "POST", "/api/v2/tickets", [], "json"),
            ("listTickets", "GET", "/api/v2/tickets", [], None),
            ("updateTicket", "PUT", "/api/v2/tickets/{id}", ["id"], "json"),
        ],
    },
    {
        "name": "shippo",
        "title": "Shippo",
        "base": "https://api.goshippo.com",
        "base_env": "SHIPPO_BASE_URL",
        "token_env": "SHIPPO_TOKEN",
        "auth": "prefix:Authorization:ShippoToken ",
        "ops": [
            ("createShipment", "POST", "/shipments/", [], "json"),
            ("getRates", "GET", "/shipments/{id}/rates/", ["id"], None),
            ("createTransaction", "POST", "/transactions/", [], "json"),
            ("getTracking", "GET", "/tracks/{id}/{id2}", ["id", "id2"], None),
        ],
    },
    {
        "name": "easypost",
        "title": "EasyPost",
        "base": "https://api.easypost.com",
        "base_env": "EASYPOST_BASE_URL",
        "token_env": "EASYPOST_KEY",
        "auth": "basic",
        "ops": [
            ("createShipment", "POST", "/v2/shipments", [], "json"),
            ("buyShipment", "POST", "/v2/shipments/{id}/buy", ["id"], "json"),
            ("getTracker", "GET", "/v2/trackers/{id}", ["id"], None),
            ("createTracker", "POST", "/v2/trackers", [], "json"),
        ],
    },
    {
        "name": "ups",
        "title": "UPS",
        "base": "https://onlinetools.ups.com",
        "base_env": "UPS_BASE_URL",
        "token_env": "UPS_TOKEN",
        "auth": "bearer",
        "ops": [
            ("track", "GET", "/api/track/v1/details/{id}", ["id"], None),
            ("rate", "POST", "/api/rating/v1/Rate", [], "json"),
            ("ship", "POST", "/api/shipments/v1/ship", [], "json"),
        ],
    },
    {
        "name": "fedex",
        "title": "FedEx",
        "base": "https://apis.fedex.com",
        "base_env": "FEDEX_BASE_URL",
        "token_env": "FEDEX_TOKEN",
        "auth": "bearer",
        "ops": [
            ("track", "POST", "/track/v1/trackingnumbers", [], "json"),
            ("rate", "POST", "/rate/v1/rates/quotes", [], "json"),
            ("ship", "POST", "/ship/v1/shipments", [], "json"),
        ],
    },
    {
        "name": "usps",
        "title": "USPS",
        "base": "https://apis.usps.com",
        "base_env": "USPS_BASE_URL",
        "token_env": "USPS_TOKEN",
        "auth": "bearer",
        "ops": [
            ("track", "GET", "/tracking/v3/tracking/{id}", ["id"], None),
            ("rate", "POST", "/prices/v3/base-rates/search", [], "json"),
            ("createLabel", "POST", "/labels/v3/label", [], "json"),
        ],
    },
    {
        "name": "mux",
        "title": "Mux",
        "base": "https://api.mux.com",
        "base_env": "MUX_BASE_URL",
        "token_env": "MUX_BASIC",
        "auth": "basic",
        "ops": [
            ("createAsset", "POST", "/video/v1/assets", [], "json"),
            ("getAsset", "GET", "/video/v1/assets/{id}", ["id"], None),
            ("createLiveStream", "POST", "/video/v1/live-streams", [], "json"),
            ("getLiveStream", "GET", "/video/v1/live-streams/{id}", ["id"], None),
        ],
    },
    {
        "name": "cloudinary",
        "title": "Cloudinary",
        "base": "https://api.cloudinary.com",
        "base_env": "CLOUDINARY_BASE_URL",
        "token_env": "CLOUDINARY_BASIC",
        "auth": "basic",
        "resource_ids": ["id2"],
        "ops": [
            ("upload", "POST", "/v1_1/{id}/image/upload", ["id"], "json"),
            ("getResource", "GET", "/v1_1/{id}/resources/image/upload/{id2}", ["id", "id2"], None),
            ("deleteResource", "POST", "/v1_1/{id}/resources/image/upload/{id2}", ["id", "id2"], "json"),
        ],
    },
    {
        "name": "elevenlabs",
        "title": "ElevenLabs",
        "base": "https://api.elevenlabs.io",
        "base_env": "ELEVENLABS_BASE_URL",
        "token_env": "ELEVENLABS_KEY",
        "auth": "header:xi-api-key",
        "ops": [
            ("textToSpeech", "POST", "/v1/text-to-speech/{id}", ["id"], "bytes"),
            ("listVoices", "GET", "/v1/voices", [], None),
            ("getVoice", "GET", "/v1/voices/{id}", ["id"], None),
        ],
    },
    {
        "name": "spotify",
        "title": "Spotify",
        "base": "https://api.spotify.com",
        "base_env": "SPOTIFY_BASE_URL",
        "token_env": "SPOTIFY_TOKEN",
        "auth": "bearer",
        "ops": [
            ("getTrack", "GET", "/v1/tracks/{id}", ["id"], None),
            ("search", "GET", "/v1/search", [], "query:q+type=track"),
            ("getPlaylist", "GET", "/v1/playlists/{id}", ["id"], None),
            ("getMe", "GET", "/v1/me", [], None),
        ],
    },
    {
        "name": "figma",
        "title": "Figma",
        "base": "https://api.figma.com",
        "base_env": "FIGMA_BASE_URL",
        "token_env": "FIGMA_TOKEN",
        "auth": "header:X-Figma-Token",
        "ops": [
            ("getFile", "GET", "/v1/files/{id}", ["id"], None),
            ("getFileNodes", "GET", "/v1/files/{id}/nodes", ["id"], "query:ids"),
            ("getComments", "GET", "/v1/files/{id}/comments", ["id"], None),
            ("postComment", "POST", "/v1/files/{id}/comments", ["id"], "json"),
        ],
    },
    {
        "name": "gmaps",
        "title": "Google Maps",
        "base": "https://maps.googleapis.com",
        "base_env": "GMAPS_BASE_URL",
        "token_env": "GMAPS_KEY",
        "auth": "query:key",
        "ops": [
            ("geocode", "GET", "/maps/api/geocode/json", [], "query:address"),
            ("reverseGeocode", "GET", "/maps/api/geocode/json", [], "query:latlng"),
            ("directions", "GET", "/maps/api/directions/json", [], "query2:origin,destination"),
            ("distanceMatrix", "GET", "/maps/api/distancematrix/json", [], "query2:origins,destinations"),
        ],
    },
    {
        "name": "mapbox",
        "title": "Mapbox",
        "base": "https://api.mapbox.com",
        "base_env": "MAPBOX_BASE_URL",
        "token_env": "MAPBOX_TOKEN",
        "auth": "query:access_token",
        "segment_ids": True,
        "ops": [
            ("geocode", "GET", "/geocoding/v5/mapbox.places/{id}.json", ["id"], None),
            ("reverseGeocode", "GET", "/geocoding/v5/mapbox.places/{id}.json", ["id"], None),
            ("directions", "GET", "/directions/v5/mapbox/driving/{id}", ["id"], None),
        ],
    },
    {
        "name": "openweather",
        "title": "OpenWeather",
        "base": "https://api.openweathermap.org",
        "base_env": "OPENWEATHER_BASE_URL",
        "token_env": "OPENWEATHER_KEY",
        "auth": "query:appid",
        "ops": [
            ("current", "GET", "/data/2.5/weather", [], "query:q"),
            ("forecast", "GET", "/data/2.5/forecast", [], "query:q"),
            ("geocode", "GET", "/geo/1.0/direct", [], "query:q"),
        ],
    },
]


def snake(name):
    out = []
    for i, ch in enumerate(name):
        if ch.isupper() and i:
            out.append("_")
        out.append(ch.lower())
    return "".join(out)


def rust_name(module, fn):
    return f"blasto_{module}_{snake(fn)}"


def camel_options(module):
    return "Blasto" + module[0].upper() + module[1:] + "Options"


def auth_rust(sdk):
    auth = sdk["auth"]
    token = sdk["token_field"]
    default = sdk["token_env"]
    key = f'options.{token}.unwrap_or("{default}")'
    if auth == "bearer":
        return f"BlastoSdkRestAuth::Bearer({key})"
    if auth == "basic":
        return f"BlastoSdkRestAuth::Basic({key})"
    if auth.startswith("header:"):
        return f'BlastoSdkRestAuth::Header("{auth.split(":", 1)[1]}", {key})'
    if auth.startswith("prefix:"):
        _, name, prefix = auth.split(":", 2)
        return f'BlastoSdkRestAuth::Prefix("{name}", "{prefix}", {key})'
    if auth.startswith("query:"):
        return f'BlastoSdkRestAuth::Query("{auth.split(":", 1)[1]}", {key})'
    if auth.startswith("json:"):
        pairs = []
        for item in auth.split(":", 1)[1].split(","):
            field, env = item.split("=")
            if field == "client_id":
                env_expr = 'options.client_id_env.unwrap_or("PLAID_CLIENT_ID")'
            else:
                env_expr = key
            pairs.append(f'("{field}", {env_expr})')
        return "BlastoSdkRestAuth::Json(vec![" + ", ".join(pairs) + "])"
    raise ValueError(auth)


def write_module(sdk):
    name = sdk["name"]
    opts = camel_options(name)
    sdk["token_field"] = "token_env"
    extra = sdk.get("extra_env", [])
    header_env = sdk.get("header_env", [])

    functions = []
    renamed = []
    runtime_fns = []
    for op in sdk["ops"]:
        fname, method, path, ids, body = op
        rust = rust_name(name, fname)
        inputs = []
        rust_args = []
        for ident in ids:
            inputs.append(f'Input::Text("{ident}")')
            rust_args.append(f"{snake(ident)}: String")
        query_args = []
        body_kind = body
        if body == "json" or body == "bytes":
            inputs.append('Input::Text("json")')
            rust_args.append("json: String")
        elif body and body.startswith("query:"):
            spec = body.split(":", 1)[1]
            q, extra_query = (spec.split("+", 1) + [""])[:2]
            inputs.append(f'Input::Text("{q}")')
            rust_args.append(f"{snake(q)}: String")
            query_args.append(q)
            if extra_query:
                query_args.append(extra_query)
            body_kind = None
        elif body and body.startswith("query2:"):
            a, b = body.split(":", 1)[1].split(",")
            inputs.append(f'Input::Text("{a}")')
            inputs.append(f'Input::Text("{b}")')
            rust_args.append(f"{snake(a)}: String")
            rust_args.append(f"{snake(b)}: String")
            query_args.extend([a, b])
            body_kind = None
        functions.append(
            "        Function {\n"
            f'            name: "{fname}",\n'
            f'            rust: "{rust}",\n'
            f"            inputs: &[{', '.join(inputs)}],\n"
            "        },"
        )
        rust_args.append(f"options: {opts}")
        path_expr = f'"{path}"'
        for ident in ids:
            path_expr = f'{{ let path = {path_expr}.replace("{{{ident}}}", &blasto_sdkrest_id(&{ident})?); path }}'
        # simpler path building
        path_build = [f'    let mut path = "{path}".to_owned();']
        for ident in ids:
            if ident in sdk.get("resource_ids", []):
                encode = "blasto_sdkrest_resource"
            elif sdk.get("segment_ids"):
                encode = "blasto_sdkrest_segment"
            else:
                encode = "blasto_sdkrest_id"
            path_build.append(
                f'    path = path.replace("{{{ident}}}", &{encode}(&{snake(ident)})?);'
            )
        if query_args:
            parts = []
            for item in query_args:
                if "=" in item:
                    key, value = item.split("=", 1)
                    parts.append(f'("{key}", "{value}")')
                else:
                    parts.append(f'("{item}", {snake(item)}.as_str())')
            path_build.append(f"    path.push_str(&blasto_sdkrest_query(&[{', '.join(parts)}]));")
        if not ids and not query_args:
            path_build = [f'    let path = "{path}".to_owned();']
        body_expr = "String::new()"
        checks = []
        if body_kind == "json" or body_kind == "bytes":
            checks.append("    blasto_sdkrest_json(&json)?;")
            body_expr = "json"
        headers_env = []
        for header, default, opt in header_env:
            field = [e[1] for e in extra if e[0] == opt][0]
            headers_env.append(
                f'("{header}", options.{field}.unwrap_or("{default}"))'
            )
        send = "blasto_sdkrest_bytes" if body_kind == "bytes" else f"blasto_{name}_transport"
        runtime_fns.append(
            f"fn {rust}({', '.join(rust_args)}) -> Result<String, String> {{\n"
            + "\n".join(checks + path_build)
            + "\n"
            + f"    {send}(BlastoSdkRestRequest {{\n"
            + f'        method: "{method}",\n'
            + "        path,\n"
            + f"        body: {body_expr},\n"
            + f'        default_base: "{sdk["base"]}",\n'
            + f'        base_env: options.base_url_env.unwrap_or("{sdk["base_env"]}"),\n'
            + f"        auth: {auth_rust(sdk)},\n"
            + "        headers: Vec::new(),\n"
            + f"        headers_env: vec![{', '.join(headers_env)}],\n"
            + "    })\n"
            + "}\n"
        )

    option_fields = [
        ("tokenEnv", "token_env"),
        ("baseUrlEnv", "base_url_env"),
    ] + [(a, b) for a, b, _ in extra]
    options_rs = ",\n".join(
        "        OptionField {\n"
        f'            name: "{a}",\n'
        f'            rust: "{b}",\n'
        "            kind: OptionKind::Env,\n"
        "        }"
        for a, b in option_fields
    )
    struct_fields = "\n".join(f"    {b}: Option<&'static str>," for _, b in option_fields)

    (ROOT / f"{name}.rs").write_text(
        f'''//! `blasto:{name}`: {sdk["title"]} through the portable HTTP client.
use super::{{Function, Input, Module, OptionField, OptionKind, WorkerHost}};

pub(super) static MODULE: Module = Module {{
    name: "{name}",
    uses_http: true,
    functions: &[
{chr(10).join(functions)}
    ],
    options: &[
{options_rs}
    ],
    options_type: "{opts}",
    renamed: &[],
    runtime: include_str!("{name}.rs.template"),
    offline: include_str!("{name}_offline.rs.template"),
    native: include_str!("{name}_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {{
        rust: include_str!("{name}_worker.rs.template"),
        javascript: "",
    }}),
}};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {{
    include!("http.rs.template");
    include!("rest.rs.template");
    include!("{name}.rs.template");
    include!("{name}_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {{
        Err("the network is off in tests".into())
    }}

    #[test]
    fn a_call_stays_offline_and_rejects_a_bad_id() {{
        let none = {opts}::default;
        let sample = {first_call(sdk, name, opts)};
        assert_eq!(sample.unwrap_err(), "the network is off in tests");
        {bad_id_assert(sdk, name, opts)}
        {bad_json_assert(sdk, name, opts)}
        let _ = none;
    }}
}}
'''
    )

    (ROOT / f"{name}.rs.template").write_text(
        f"""#[derive(Default)]
struct {opts} {{
{struct_fields}
}}

{chr(10).join(runtime_fns)}
"""
    )
    (ROOT / f"{name}_offline.rs.template").write_text(
        f"""fn blasto_{name}_transport(_request: BlastoSdkRestRequest) -> Result<String, String> {{
    Err("the network is off in tests".into())
}}
"""
    )
    native = f"""fn blasto_{name}_transport(request: BlastoSdkRestRequest) -> Result<String, String> {{
    blasto_sdkrest_send(request)
}}
"""
    if any(op[4] == "bytes" for op in sdk["ops"]):
        native = f"""fn blasto_{name}_transport(request: BlastoSdkRestRequest) -> Result<String, String> {{
    blasto_sdkrest_send(request)
}}

fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {{
    blasto_sdkrest_send_bytes(request)
}}
"""
        # offline runtime still has the stub; native/worker replace bytes helper.
        # Keep stub in runtime; native file also defines it, which would duplicate.
        # So don't put stub in runtime when native defines it. Handle below.
    (ROOT / f"{name}_native.rs.template").write_text(native)
    worker = native.replace("blasto_sdkrest_send", "blasto_sdkrest_send")
    (ROOT / f"{name}_worker.rs.template").write_text(worker)


def first_call(sdk, name, opts):
    fname, method, path, ids, body = sdk["ops"][0]
    rust = rust_name(name, fname)
    args = []
    for ident in ids:
        args.append('"abc123".into()')
    if body in ("json", "bytes"):
        args.append('r#"{"ok":true}"#.into()')
    elif body and body.startswith("query:"):
        args.append('"tea".into()')
    elif body and body.startswith("query2:"):
        args.append('"a".into()')
        args.append('"b".into()')
    args.append("none()")
    return f"{rust}({', '.join(args)})"


def bad_id_assert(sdk, name, opts):
    for fname, method, path, ids, body in sdk["ops"]:
        if ids:
            rust = rust_name(name, fname)
            bad = '"bad/id".into()' if sdk.get("segment_ids") else '"bad id".into()'
            args = [bad] + ['"abc123".into()'] * (len(ids) - 1)
            if body in ("json", "bytes"):
                args.append('r#"{"ok":true}"#.into()')
            elif body and str(body).startswith("query:"):
                args.append('"tea".into()')
            elif body and str(body).startswith("query2:"):
                args.extend(['"a".into()', '"b".into()'])
            args.append("none()")
            needle = "path value" if sdk.get("segment_ids") else "use an id"
            return (
                f'assert!({rust}({", ".join(args)}).unwrap_err().contains("{needle}"));'
            )
    return ""


def bad_json_assert(sdk, name, opts):
    for fname, method, path, ids, body in sdk["ops"]:
        if body in ("json", "bytes"):
            rust = rust_name(name, fname)
            args = ['"abc123".into()'] * len(ids)
            args.append('"not-json".into()')
            args.append("none()")
            return (
                f'assert!({rust}({", ".join(args)}).unwrap_err().contains("JSON"));'
            )
    return ""


def main():
    rest_native = ROOT / "rest_native.rs.template"
    text = rest_native.read_text()
    if "blasto_sdkrest_send_bytes" not in text:
        rest_native.write_text(
            text
            + """
fn blasto_sdkrest_send_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    let url = format!(
        "{}{}",
        blasto_sdkrest_base(request.default_base, request.base_env)?,
        request.path
    );
    let options = blasto_sdkrest_options(&request);
    let body = blasto_http_encode(request.body.as_bytes());
    blasto_http_request_bytes("POST", url, body, options).map_err(blasto_sdkrest_error)
}
"""
        )
        worker = ROOT / "rest_worker.rs.template"
        worker.write_text(worker.read_text() + """
fn blasto_sdkrest_send_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    let url = format!(
        "{}{}",
        blasto_sdkrest_base(request.default_base, request.base_env)?,
        request.path
    );
    let options = blasto_sdkrest_options(&request);
    let body = blasto_http_encode(request.body.as_bytes());
    blasto_http_request_bytes("POST", url, body, options).map_err(blasto_sdkrest_error)
}
""")
    for sdk in SDKS:
        write_module(sdk)
        # Drop the unused bytes stub when the module has no bytes call.
        runtime = (ROOT / f"{sdk['name']}.rs.template").read_text()
        if not any(op[4] == "bytes" for op in sdk["ops"]):
            runtime = runtime.replace(
                '''
fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    let _ = request;
    Err("bytes helper is replaced by the transport".into())
}
''',
                "",
            )
            (ROOT / f"{sdk['name']}.rs.template").write_text(runtime)
        else:
            # Runtime stub would clash with native/worker definition. Remove stub.
            runtime = runtime.replace(
                """
fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    blasto_elevenlabs_transport(request)
}
""",
                "",
            )
            (ROOT / f"{sdk['name']}.rs.template").write_text(runtime)
            # Offline transport only covers JSON calls. Bytes calls also stay offline.
            (ROOT / f"{sdk['name']}_offline.rs.template").write_text(
                f"""fn blasto_{sdk['name']}_transport(_request: BlastoSdkRestRequest) -> Result<String, String> {{
    Err("the network is off in tests".into())
}}

fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {{
    blasto_{sdk['name']}_transport(request)
}}
"""
            )
            # Native and worker already define blasto_sdkrest_bytes. Runtime also
            # defines it for unit tests that include the offline transport.
            native = (ROOT / f"{sdk['name']}_native.rs.template").read_text()
            native = native.replace(
                """
fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    blasto_sdkrest_send_bytes(request)
}
""",
                "",
            )
            (ROOT / f"{sdk['name']}_native.rs.template").write_text(
                native
                + """
fn blasto_sdkrest_bytes(request: BlastoSdkRestRequest) -> Result<String, String> {
    blasto_sdkrest_send_bytes(request)
}
"""
            )
            (ROOT / f"{sdk['name']}_worker.rs.template").write_text(
                (ROOT / f"{sdk['name']}_native.rs.template").read_text()
            )
    print(f"wrote {len(SDKS)} modules")


if __name__ == "__main__":
    main()
