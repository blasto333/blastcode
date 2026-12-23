//! Build a local Worker from parsed GET routes. The JS host handles HTTP, while
//! a single WASI command dispatches to the same typed helpers as the native server.
use crate::backend::{self, Failure, Scratch};
use crate::frontend::Translation;
use crate::stdlib::{self, Host, Module};
use crate::web::Route;
use crate::Options;
use std::fs;
use std::path::PathBuf;

const ADAPTER: &str = include_str!("worker.mjs.template");
const CONFIG: &str = r#"{
  "name": "blasto-local-example",
  "main": "worker.mjs",
  "compatibility_date": "2025-09-01",
  "workers_dev": false,
  "preview_urls": false,
  "dev": { "ip": "127.0.0.1", "port": 8844 }
}
"#;

// The first argument identifies the route in declaration order. Parse and
// check the bounds again in WASI, even when running the module without JS.
fn dispatch(code: &mut Translation, routes: &[Route]) {
    // With a standard module, saved replies follow the route's own arguments
    // and "=" separates a result from a request for the next reply.
    let (rest, prefix) = if code.stdlib.is_some() {
        (r#"is_some_and(|arg| arg != "--std")"#, "=")
    } else {
        ("is_some()", "")
    };
    code.emit(1, "fn main() {");
    code.emit(1, "let mut args = std::env::args().skip(1);");
    code.emit(1, "match args.next().as_deref() {");
    for (index, route) in routes.iter().enumerate() {
        let line = route.line;
        code.emit(line, &format!(r#"Some("{index}") => {{"#));
        let mut args = Vec::new();
        for (i, param) in route.params.iter().enumerate() {
            code.emit(line, &format!(
                "let p{i} = args.next().and_then(|s| s.parse::<u32>().ok()).filter(|v| ({}..={}).contains(v)).unwrap_or_else(|| std::process::exit(2));",
                param.min, param.max
            ));
            // Route::add_param ensures the checked bound fits the helper's argument type.
            args.push(format!("p{i}.try_into().unwrap()"));
        }
        code.emit(
            line,
            &format!("if args.next().{rest} {{ std::process::exit(2); }}"),
        );
        code.emit(
            line,
            &format!(
                r#"println!("{prefix}{{}}", f_{}({}));"#,
                route.helper,
                args.join(", ")
            ),
        );
        code.emit(line, "},");
    }
    code.emit(1, "_ => std::process::exit(2),");
    code.emit(1, "}");
    code.emit(1, "}");
}

fn routes_json(routes: &[Route]) -> String {
    format!(
        "[{}]",
        routes.iter().map(Route::json).collect::<Vec<_>>().join(",")
    )
}

// Only a program that calls a standard module needs an async handler and the
// Worker's environment. Other Workers keep their synchronous handler.
fn adapter(modules: &[&Module]) -> String {
    let mut wasi = include_str!("wasi.mjs.template").to_owned();
    let (handler, call) = if modules.is_empty() {
        (
            "function handle(request)",
            "invoke(program, [String(index), ...args])",
        )
    } else {
        wasi.push('\n');
        wasi.push_str(&stdlib::worker_hosts(modules));
        (
            "async function handle(request, env)",
            "await invokeWithHosts(program, [String(index), ...args], env)",
        )
    };
    ADAPTER
        .replace("__BLASTO_WASI__", &wasi)
        .replace("__BLASTO_HANDLER__", handler)
        .replace("__BLASTO_CALL__", call)
}

pub fn doctor(opt: &Options) -> Result<std::process::ExitCode, Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let project = crate::modules::Project::load(&opt.source, source)?;
    let mut code =
        crate::frontend::translate_project(&project, crate::frontend::Mode::Server, false)?;
    crate::web::check_paths(&code, &opt.expected_get)?;
    let routes = std::mem::take(&mut code.routes);
    if routes.is_empty() {
        return Err(Failure::new(
            "route",
            r#"no @GET routes found. Add @GET("/") above a pure helper."#,
        ));
    }
    stdlib::link(&mut code, Host::Worker);
    dispatch(&mut code, &routes);
    let scratch = Scratch::new(&std::env::temp_dir())?;
    backend::worker_tools(&scratch, opt)?;
    // Type-check the same dispatch as a real build. Never execute input code.
    backend::compile(&scratch, &code, opt, true)?;
    if opt.json {
        println!(
            r#"{{"ok":true,"schema":"blasto.doctor.v1","target":"cloudflare-workers","rust_target":"wasm32-wasip1","file":{},"routes":{}}}"#,
            backend::quoted(&opt.source.to_string_lossy()),
            routes_json(&routes)
        );
    } else {
        println!("Cloudflare Workers check passed. Rust and wasm32-wasip1 are ready.");
        for route in routes {
            println!("GET {} calls {}", route.path, route.helper);
        }
        println!("Use blasto build with --emit=worker --release to build the Worker.");
    }
    Ok(std::process::ExitCode::SUCCESS)
}

pub fn compile(
    scratch: &Scratch,
    mut code: Translation,
    opt: &Options,
) -> Result<PathBuf, Failure> {
    let routes = std::mem::take(&mut code.routes);
    let modules = stdlib::link(&mut code, Host::Worker);
    dispatch(&mut code, &routes);
    let program = backend::compile(scratch, &code, opt, false)?;
    let metadata = routes_json(&routes);
    let directory = scratch.0.join("worker");
    fs::create_dir(&directory)?;
    fs::rename(program, directory.join("program.wasm"))?;
    fs::write(
        directory.join("worker.mjs"),
        adapter(&modules).replace("__BLASTO_ROUTES__", &metadata),
    )?;
    fs::write(directory.join("routes.json"), metadata + "\n")?;
    fs::write(directory.join("wrangler.jsonc"), CONFIG)?;
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_entry_uses_parsed_routes_even_when_main_is_first() {
        let source = r#"
            function main(n: u16): void { console.log(n); }
            @GET("/hi", "message")
            function greeting(): string { return "Hello"; }
            @GET("/items", "items", count >= 1 && count <= 5)
            function items(count: u8): u8 { return count; }
        "#;
        let mut code = crate::frontend::translate_server(source).unwrap();
        let routes = std::mem::take(&mut code.routes);
        dispatch(&mut code, &routes);
        assert_eq!(ADAPTER.matches("__BLASTO_ROUTES__").count(), 1);
        assert_eq!(code.rust.matches("fn main()").count(), 1);
        let entry = code.rust.split_once("fn main()").unwrap().1;
        assert!(entry.contains("f_greeting()"));
        assert!(entry.contains("f_items(p0.try_into().unwrap())"));
        assert!(entry.contains("(1..=5).contains(v)"));
        assert_eq!(code.rust.lines().count(), code.lines.len());

        let plain = adapter(&[]);
        assert!(plain.contains("export function handle(request) {"));
        assert!(plain.contains("const value = invoke(program, [String(index), ...args])"));
        assert!(!plain.contains("fetch(") && !plain.contains("async "));
        assert_eq!(plain.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_http_calls_outside_the_wasi_program() {
        let source = r#"import { get } from "blasto:http";
            @GET("/menu", "menu", day <= 7)
            function menu(day: u8): string {
                return get(`https://example.com/${day}`, { bearerEnv: "MENU_TOKEN" }) ?? "";
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        assert!(!code.rust.contains("reqwest"));
        assert!(!code.rust.contains("std::env::var"));
        let entry = code.rust.split_once("fn main()").unwrap().1;
        assert!(entry.contains(r#"is_some_and(|arg| arg != "--std")"#));
        assert!(entry.contains(r#"println!("={}", f_menu("#));

        let script = adapter(&modules);
        assert!(script.contains("export async function handle(request, env) {"));
        assert!(script.contains("await invokeWithHosts(program, "));
        assert!(script.contains("const hosts = { http: host_http }"));
        assert!(script.contains("redirect: 'manual'"));
        assert!(script.contains("env?.[key]"));
        assert_eq!(script.matches("await fetch(").count(), 1);
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_sql_calls_with_a_d1_binding() {
        let source = r#"import { query } from "blasto:sql";
            @GET("/menu", "menu", price <= 100)
            function menu(price: u8): string {
                const sql = "SELECT name FROM menu WHERE price <= ?";
                return query(sql, JSON.stringify([price]), { binding: "MENU_DB" }) ?? "[]";
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        assert!(code.rust.contains("Some(\"MENU_DB\")"));
        for native in ["sqlx::", "tokio::", "std::env::var("] {
            assert!(!code.rust.contains(native), "{native}");
        }

        let script = adapter(&modules);
        assert!(script.contains("const hosts = { sql: host_sql }"));
        assert!(script.contains("env?.[request.binding]"));
        assert!(script.contains("database.prepare(request.sql).bind(...inputs)"));
        for call in ["statement.all()", "statement.first()", "statement.run()"] {
            assert_eq!(script.matches(call).count(), 1, "{call}");
        }
        assert!(!script.contains("fetch("));
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_redis_calls_with_a_kv_binding() {
        let source = r#"import { get, set } from "blasto:redis";
            @GET("/menu", "menu", day <= 7)
            function menu(day: u8): string {
                const saved = set(`menu-${day}`, "Tea", { ttlSeconds: 60 }) ?? "";
                return get(`menu-${day}`, { binding: "MENU_KV" }) ?? saved;
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        assert!(code.rust.contains("Some(\"MENU_KV\")"));
        assert!(code.rust.contains("unwrap_or(\"CACHE\")"));
        for native in ["redis::", "rustls::", "std::env::var("] {
            assert!(!code.rust.contains(native), "{native}");
        }

        let script = adapter(&modules);
        assert!(script.contains("const hosts = { redis: host_redis }"));
        assert!(script.contains("env?.[binding]"));
        for call in [
            "store.get(key, 'arrayBuffer')",
            "store.get(key, 'stream')",
            "store.put(key, value, ttl ? { expirationTtl: ttl } : {})",
            "store.delete(key)",
        ] {
            assert_eq!(script.matches(call).count(), 1, "{call}");
        }
        assert!(!script.contains("fetch("));
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_file_calls_with_fetch() {
        for (module, call, options, parts) in [
            (
                "bunny",
                "getFile",
                "accessKeyEnv: \"CAFE_NAME\"",
                &[
                    "AccessKey: secret",
                    "https://${site}storage.bunnycdn.com/${name}/${path}",
                ][..],
            ),
            (
                "dropbox",
                "download",
                "tokenEnv: \"CAFE_NAME\"",
                &[
                    "Authorization: `Bearer ${secret}`",
                    "https://content.dropboxapi.com/2/files/download",
                    "https://content.dropboxapi.com/2/files/upload",
                    "https://api.dropboxapi.com/2/files/${route}",
                ][..],
            ),
            (
                "gdrive",
                "download",
                "tokenEnv: \"CAFE_NAME\"",
                &[
                    "Authorization: `Bearer ${secret}`",
                    "&pageToken=${encodeURIComponent(page.nextPageToken)}",
                ][..],
            ),
        ] {
            let source = format!(
                "import {{ {call} }} from \"blasto:{module}\";\n\
                 @GET(\"/menu\") function menu(): string {{\n\
                 return {call}(\"/today\", {{ {options} }}) ?? \"Tea\"; }}\n\
                 function main(): void {{}}"
            );
            let path = std::path::Path::new("main.blasto");
            let project =
                crate::modules::Project::load_with(path, source, |_| unreachable!()).unwrap();
            let mode = crate::frontend::Mode::Server;
            let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
            let routes = std::mem::take(&mut code.routes);
            let modules = stdlib::link(&mut code, Host::Worker);
            dispatch(&mut code, &routes);
            assert_eq!(code.rust.lines().count(), code.lines.len());
            assert!(code.rust.contains("Some(\"CAFE_NAME\")"));
            for native in ["reqwest::", "dropbox_sdk::", "std::env::var("] {
                assert!(!code.rust.contains(native), "{native}");
            }

            let script = adapter(&modules);
            let hosts = format!("const hosts = {{ {module}: host_{module} }}");
            assert!(script.contains(&hosts));
            for part in parts {
                assert!(script.contains(part), "{part}");
            }
            assert_eq!(script.matches("await fetch(").count(), 1);
            assert!(script.contains("redirect: 'manual'"));
            assert_eq!(script.matches("__BLASTO").count(), 1);
        }
    }

    #[test]
    fn a_worker_answers_cloudflare_calls_with_bindings_and_fetch() {
        let source = r#"import { r2Get, kvPut, apiGet } from "blasto:cloudflare";
            @GET("/menu", "menu", day <= 7)
            function menu(day: u8): string {
                const saved = kvPut(`menu-${day}`, "Tea", { binding: "MENU_KV" }) ?? "";
                const zones = apiGet("/zones", { tokenEnv: "CAFE_TOKEN" }) ?? saved;
                return r2Get(`menu-${day}`) ?? zones;
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        assert!(code.rust.contains("Some(\"MENU_KV\")"));
        assert!(code.rust.contains("Some(\"CAFE_TOKEN\")"));
        assert!(!code.rust.contains("network is off"));
        for native in ["aws_sdk_s3::", "reqwest::", "tokio::", "std::env::var("] {
            assert!(!code.rust.contains(native), "{native}");
        }

        let script = adapter(&modules);
        assert!(script.contains("const hosts = { cloudflare: host_cloudflare }"));
        for call in [
            "bucket.get(target)",
            "bucket.put(target, body, ",
            "bucket.delete(target)",
            "store.get(target, 'arrayBuffer')",
            "store.put(target, body)",
            "store.delete(target)",
            "fetch(`https://api.cloudflare.com/client/v4${target}`",
            "redirect: 'manual'",
            "env?.[token]",
        ] {
            assert_eq!(script.matches(call).count(), 1, "{call}");
        }
        assert_eq!(script.matches("env?.[binding]").count(), 2);
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_core_calls_with_its_own_tools() {
        let source = r#"import { get } from "blasto:env";
            import { join } from "blasto:path";
            import { formatUtc, nowUnixMs } from "blasto:time";
            import { pretty } from "blasto:json";
            import { replaceAll } from "blasto:regex";
            import { parse } from "blasto:url";
            import { gunzip } from "blasto:compress";
            @GET("/menu")
            function menu(): string {
                const name = get("CAFE_NAME") ?? join("cafe", "menu");
                const day = formatUtc(nowUnixMs(), "%A") ?? "";
                const site = parse("https://example.com") ?? pretty("[]");
                return replaceAll("a", name, day) ?? gunzip(site);
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        for native in ["std::env::var(", "std::path::Path", "SystemTime", "sleep("] {
            assert!(!code.rust.contains(native), "{native}");
        }

        let script = adapter(&modules);
        for module in &modules {
            let name = module.name;
            let host = format!("async function host_{name}(");
            assert_eq!(script.matches(&host).count(), 1, "{name}");
            assert!(script.contains(&format!("{name}: host_{name}")), "{name}");
        }
        for call in [
            "env?.[name]",
            "new Date().toISOString()",
            "Date.parse(text)",
            "JSON.parse(json)",
            "new RegExp(pattern, 'gu')",
            "new URL(relative, new URL(url))",
            "new CompressionStream('gzip')",
            "new DecompressionStream('gzip')",
        ] {
            assert_eq!(script.matches(call).count(), 1, "{call}");
        }
        assert!(!script.contains("fetch("));
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }

    #[test]
    fn a_worker_answers_crypto_calls_with_web_crypto() {
        let source = r#"import { decrypt, encrypt, randomUuid } from "blasto:crypto";
            @GET("/ticket")
            function ticket(): string {
                const sealed = encrypt(randomUuid(), { keyEnv: "TICKET_KEY" }) ?? "";
                return decrypt(sealed, { keyEnv: "TICKET_KEY" }) ?? "";
            }
            function main(): void {}"#;
        let path = std::path::Path::new("main.blasto");
        let project =
            crate::modules::Project::load_with(path, source.into(), |_| unreachable!()).unwrap();
        let mode = crate::frontend::Mode::Server;
        let mut code = crate::frontend::translate_project(&project, mode, false).unwrap();
        let routes = std::mem::take(&mut code.routes);
        let modules = stdlib::link(&mut code, Host::Worker);
        dispatch(&mut code, &routes);
        assert_eq!(code.rust.lines().count(), code.lines.len());
        assert!(code.rust.contains("Some(\"TICKET_KEY\")"));
        for native in ["aes_gcm::", "argon2::", "rand::", "std::env::var("] {
            assert!(!code.rust.contains(native), "{native}");
        }

        let script = adapter(&modules);
        assert!(script.contains("const hosts = { crypto: host_crypto }"));
        assert!(script.contains("env?.[keyEnv]"));
        for call in [
            "crypto.subtle.digest('SHA-256', data)",
            "crypto.subtle.digest('SHA-512', data)",
            "crypto.subtle.sign('HMAC', ",
            "crypto.subtle.verify('HMAC', ",
            "crypto.subtle.encrypt({ name: 'AES-GCM', iv }, ",
            "crypto.subtle.decrypt({ name: 'AES-GCM', iv }, ",
            "crypto.getRandomValues(new Uint8Array(12))",
            "crypto.randomUUID()",
        ] {
            assert_eq!(script.matches(call).count(), 1, "{call}");
        }
        assert!(!script.contains("fetch("));
        assert_eq!(script.matches("__BLASTO").count(), 1);
    }
}
