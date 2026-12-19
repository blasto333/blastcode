//! Build a local Worker from parsed GET routes. The JS host handles HTTP, while
//! a single WASI command dispatches to the same typed helpers as the native server.
use crate::backend::{self, Failure, Scratch};
use crate::frontend::Translation;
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
    code.emit(1, "fn main() {");
    code.emit(1, "let mut args = std::env::args().skip(1);");
    code.emit(1, "match args.next().as_deref() {");
    for (index, route) in routes.iter().enumerate() {
        let line = route.line;
        code.emit(line, &format!(r#"Some("{index}") => {{"#));
        let mut args = Vec::new();
        for (i, (_, max)) in route.params.iter().enumerate() {
            code.emit(line, &format!(
                "let p{i} = args.next().and_then(|s| s.parse::<u32>().ok()).filter(|v| *v <= {max}).unwrap_or_else(|| std::process::exit(2));"
            ));
            // Route::add_param ensures the checked bound fits the helper's argument type.
            args.push(format!("p{i}.try_into().unwrap()"));
        }
        code.emit(line, "if args.next().is_some() { std::process::exit(2); }");
        code.emit(
            line,
            &format!(
                r#"println!("{{}}", f_{}({}));"#,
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

pub fn compile(
    scratch: &Scratch,
    mut code: Translation,
    opt: &Options,
) -> Result<PathBuf, Failure> {
    let routes = std::mem::take(&mut code.routes);
    dispatch(&mut code, &routes);
    let program = backend::compile(scratch, &code, opt, false)?;
    let metadata = format!(
        "[{}]",
        routes.iter().map(Route::json).collect::<Vec<_>>().join(",")
    );
    let directory = scratch.0.join("worker");
    fs::create_dir(&directory)?;
    fs::rename(program, directory.join("program.wasm"))?;
    fs::write(
        directory.join("worker.mjs"),
        ADAPTER.replace("__BLASTO_ROUTES__", &metadata),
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
            fn main(n: u16) { print(n) }
            @GET "/hi" -> message
            fn greeting() -> str !pure { "Hello" }
            @GET "/items" (count <= 5) -> items
            fn items(count: u8) -> u8 !pure { count }
        "#;
        let mut code = crate::frontend::translate_server(source).unwrap();
        let routes = std::mem::take(&mut code.routes);
        dispatch(&mut code, &routes);
        assert_eq!(ADAPTER.matches("__BLASTO_ROUTES__").count(), 1);
        assert_eq!(code.rust.matches("fn main()").count(), 1);
        let entry = code.rust.split_once("fn main()").unwrap().1;
        assert!(entry.contains("f_greeting()"));
        assert!(entry.contains("f_items(p0.try_into().unwrap())"));
        assert!(entry.contains("*v <= 5"));
        assert_eq!(code.rust.lines().count(), code.lines.len());
    }
}
