//! Typed GET handlers. Only the standalone HTTP server needs Hyper and Tokio.
use crate::backend::{quoted, Failure, Scratch};
use crate::frontend::Translation;
use std::fs;
use std::path::PathBuf;

/// Source limits are read before the parameter type determines the default maximum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub name: String,
    pub min: u32,
    pub max: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryParam {
    pub name: String,
    pub min: u32,
    pub max: u32,
}

impl QueryParam {
    // Keep existing route metadata and browser signatures byte-for-byte stable.
    pub fn limits_json(&self) -> String {
        if self.min == 0 {
            format!(r#""max":{}"#, self.max)
        } else {
            format!(r#""min":{},"max":{}"#, self.min, self.max)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub path: String,
    pub field: String,
    pub params: Vec<QueryParam>,
    pub bound: Option<Bound>,
    pub(crate) helper: String,
    result: String,
    pub(crate) line: usize,
}

// Use the same route rules when compiling source and handling requests.
#[allow(dead_code)]
mod query {
    include!("query.rs.template");
}
pub use query::valid_path;

// Compare the parsed routes before creating output or starting a listener.
// Paths are literal and unique in both the source and the command line.
pub fn check_paths(
    program: &Translation,
    expected: &std::collections::BTreeSet<String>,
) -> Result<(), Failure> {
    if expected.is_empty() {
        return Ok(());
    }
    let mut missing = expected.clone();
    for (i, route) in program.routes.iter().enumerate() {
        if !missing.remove(&route.path) {
            let (line, column) = program.route_locations[i];
            return Err(Failure::new(
                "route",
                format!(
                    "unexpected public GET {}. Review this route before adding it to --expect-get",
                    route.path
                ),
            )
            .at_line(line)
            .at_column(column));
        }
    }
    if let Some(path) = missing.first() {
        return Err(Failure::new(
            "route",
            format!("missing expected public GET {path}"),
        ));
    }
    Ok(())
}

impl Route {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.into(),
            field: "result".into(),
            params: Vec::new(),
            bound: None,
            helper: String::new(),
            result: String::new(),
            line: 0,
        }
    }

    fn integer_max(ty: &str) -> Option<u32> {
        match ty {
            "u8" => Some(u8::MAX as u32),
            "u16" => Some(u16::MAX as u32),
            "u32" => Some(u32::MAX),
            _ => None,
        }
    }

    pub fn result_max(&self) -> Option<u32> {
        Self::integer_max(&self.result)
    }

    pub fn add_param(&mut self, name: &str, ty: &str) -> Result<(), &'static str> {
        let max = Self::integer_max(ty).ok_or("GET query parameters must be u8, u16 or u32")?;
        if self.params.iter().any(|param| param.name == name) {
            return Err("duplicate GET query parameter");
        }
        self.params.push(QueryParam {
            name: name.into(),
            min: 0,
            max,
        });
        Ok(())
    }

    pub fn finish(&mut self, name: &str, result: &str, line: usize) -> Result<(), &'static str> {
        if result != "str" && Self::integer_max(result).is_none() {
            return Err("GET handlers must return u8, u16, u32 or string");
        }
        if let Some(bound) = &self.bound {
            let Some(param) = self.params.iter_mut().find(|p| p.name == bound.name) else {
                return Err("GET bound names an unknown parameter");
            };
            let max = bound.max.unwrap_or(param.max);
            if max > param.max || bound.min > param.max {
                return Err("GET bound exceeds the parameter type");
            }
            if bound.min > max {
                return Err("GET minimum exceeds the maximum");
            }
            param.min = bound.min;
            param.max = max;
        }
        self.helper = name.into();
        self.result = if result == "str" { "string" } else { result }.into();
        self.line = line;
        Ok(())
    }

    pub fn json(&self) -> String {
        let params = self
            .params
            .iter()
            .map(|p| format!(r#"{{"name":{},{}}}"#, quoted(&p.name), p.limits_json()))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"method":"GET","path":{},"field":{},"result":{},"params":[{params}]}}"#,
            quoted(&self.path),
            quoted(&self.field),
            quoted(&self.result)
        )
    }

    // Generate statically typed calls, independent of the order of query fields.
    fn handler(&self) -> String {
        let fields = self
            .params
            .iter()
            .map(|p| format!("({:?},{},{})", p.name, p.min, p.max))
            .collect::<Vec<_>>()
            .join(",");
        let args = (0..self.params.len())
            .map(|i| format!("values[{i}].try_into().map_err(|_| 400u16)?"))
            .collect::<Vec<_>>()
            .join(",");
        let encode = if self.result == "string" {
            "crate::quoted(&value)"
        } else {
            "value.to_string()"
        };
        let prefix = format!("{{\"{}\":", self.field);
        format!("{:?} => {{ let values = crate::parse_query(query,[{fields}])?; let value = f_{}({args}); Ok(String::from({prefix:?}) + &{encode} + \"}}\") }},",
            self.path, self.helper)
    }
}

fn dispatch(program: &mut Translation, signature: &str) {
    // Each handler runs synchronously on one thread. A new request starts
    // with a full budget even after the previous handler panicked.
    let reset = if program.uses_loop_budget {
        "BLASTO_REMAINING.set(BLASTO_LIMIT); "
    } else {
        ""
    };
    program.emit(
        1,
        &format!(
            "{signature}(path: &str, query: &str) -> Result<String, u16> {{ {reset}match path {{"
        ),
    );
    for route in std::mem::take(&mut program.routes) {
        program.emit(route.line, &route.handler());
    }
    program.emit(1, "_ => Err(404), } }");
}

pub fn add_cgi(program: &mut Translation) {
    dispatch(program, "fn dispatch");
    program.rust.push_str(include_str!("json.rs"));
    program.rust.push_str(include_str!("query.rs.template"));
    program.rust.push_str(include_str!("cgi.rs.template"));
}

pub fn compile(
    scratch: &Scratch,
    mut program: Translation,
    opt: &crate::Options,
    trial: Option<crate::hotfix::Trial>,
) -> Result<PathBuf, Failure> {
    let modules = crate::stdlib::link(&mut program, crate::stdlib::Host::Server);
    crate::stdlib::require_crates(&modules)?;
    // Resolve only known routes to static handler names for local monitoring.
    program.emit(
        1,
        "fn watch_handler(path: &str) -> Option<&'static str> { match path {",
    );
    for route in &program.routes {
        program
            .rust
            .push_str(&format!("{:?} => Some({:?}),", route.path, route.helper));
    }
    program.emit(1, "_ => None, } }");
    program.emit(
        1,
        &format!("const LIVE_HOTFIX: bool = {};", trial.is_some()),
    );
    if let Some(mut trial) = trial {
        dispatch(&mut program, "fn original");
        dispatch(&mut trial.candidate, "pub(super) fn dispatch");
        program.rust.push_str(&format!(
            "mod candidate {{\n{}\n}}\nconst HOTFIX_PATH: &str = {:?};\nconst HOTFIX_DESCRIPTION: &str = {:?};\n",
            trial.candidate.rust, trial.path, trial.description
        ));
        program.rust.push_str(include_str!("hotfix.rs.template"));
    } else {
        dispatch(&mut program, "fn dispatch");
        program.emit(1, "fn start_hotfix() {}");
    }
    program.rust.push_str(include_str!("json.rs"));
    program.rust.push_str("mod watch {\n");
    program.rust.push_str(include_str!("watch.rs"));
    program.rust.push_str("}\n");
    program.rust.push_str(include_str!("query.rs.template"));
    let host = include_str!("http.rs.template");
    if program.interop.shares_top_level() {
        // Names from the program must not clash with the server's own imports.
        program
            .rust
            .push_str("mod blasto_server {\nuse super::*;\n");
        let host = host.replacen("fn main()", "pub(super) fn main()", 1);
        program.rust.push_str(&host);
        let entry = "}\nfn main() -> std::process::ExitCode { blasto_server::main() }\n";
        program.rust.push_str(entry);
    } else {
        program.rust.push_str(host);
    }
    if cfg!(feature = "bundled-sdk") {
        return crate::backend::compile(scratch, &program, opt, false);
    }
    let dir = &scratch.0;
    fs::create_dir(dir.join("src"))?;
    fs::write(dir.join("src/main.rs"), &program.rust)?;
    let manifest = crate::stdlib::manifest(include_str!("http.toml.template"), &modules);
    let manifest = crate::interop::manifest(&manifest, &program.interop.crates);
    let link = crate::interop::link_args(&crate::interop::libraries(&program, opt)?);
    fs::write(dir.join("Cargo.toml"), manifest)?;
    fs::write(dir.join("Cargo.lock"), include_str!("http.lock.template"))?;

    // Add the module's crates and Rust crates to the reviewed lock instead of replacing it.
    let locked = !crate::stdlib::needs_crates(&modules) && !program.interop.needs_cargo();
    crate::backend::cargo_build(dir, "server", locked, opt.release, &link)
}

#[cfg(test)]
mod tests {
    use crate::frontend::{translate, translate_docs};

    #[test]
    fn route_descriptions_and_bounds_come_from_source() {
        let text = include_str!("../examples/web.blasto");
        let code = translate_docs(text).unwrap();
        assert_eq!(code.routes.len(), 2);
        let price = &code.declarations[1];
        assert!(price.description.starts_with("Round the discounted price"));
        let route = price.route.as_ref().unwrap();
        assert_eq!(
            route
                .params
                .iter()
                .map(|p| (p.name.as_str(), p.min, p.max))
                .collect::<Vec<_>>(),
            [("cents", 0, u32::MAX), ("pct", 0, 100)]
        );
        assert_eq!(route.field, "cents");
        assert_eq!(route.path, "/price");
        assert_eq!(price.line, 10);
    }

    #[test]
    fn editing_a_calculation_can_move_a_route_without_changing_its_contract() {
        let before = r#"@GET("/") function price(): u8 { return 2; } @GET("/menu") function menu(): u8 { return price(); } function main(): void {}"#;
        let after = before.replace("return 2;", "return 1 + 1;");
        let old = crate::frontend::translate_tests(before).unwrap();
        let new = crate::frontend::translate_server(&after).unwrap();
        assert_ne!(old.route_locations[1], new.route_locations[1]);
        assert_eq!(old.routes, new.routes);
        assert_ne!(
            old.routes,
            translate(&after.replace("/menu", "/other")).unwrap().routes
        );
    }

    #[test]
    fn range_errors_point_to_the_annotation() {
        for (limits, diagnostic) in [
            ("x >= 7 && x <= 6", "minimum exceeds"),
            ("x >= 256", "parameter type"),
            ("x >= 4294967296", "unsigned GET bound"),
            ("x <= 5 && x <= 4", "at most one"),
            ("x >= 2 && y <= 5", "same parameter"),
            ("x >= 2 || x <= 5", "expected"),
            ("x >= -1", "unsigned GET bound"),
        ] {
            let source = format!(
                "// prices\n@GET(\"/items\", \"id\", {limits})\nfunction item(x: u8, y: u8): u8 {{ return x; }}\nfunction main(): void {{}}"
            );
            let error = translate(&source).unwrap_err();
            assert_eq!(error.line, 2, "{limits}");
            assert!(error.message.contains(diagnostic), "{error:?}");
        }
    }

    #[test]
    fn reject_ambiguous_or_unsupported_routes() {
        let helper = "function f(x:u8): u8 { return x; }";
        for prefix in [
            r#"@GET(" /a")"#,
            r#"@GET("/a/")"#,
            r#"@GET("//a")"#,
            r#"@GET("/a.b")"#,
            r#"@GET("/a?x")"#,
            r#"@GET("/a", "value", y <= 1)"#,
            r#"@GET("/a", "value", x <= 256)"#,
            r#"@GET("/a") function g():u8 { return 1; } @GET("/a")"#,
            r#"@POST("/a")"#,
        ] {
            assert!(
                translate(&format!("{prefix} {helper} function main(): void {{}}")).is_err(),
                "{prefix}"
            );
        }
        for bad in [
            "function f(x:u8): void { console.log(x); }",
            "function f(x:u8,x:u8):u8 { return x; }",
            "function f(x:string):string { return x; }",
            "function f():i8 { return 0; }",
            "function f(x:u64):u8 { return 0; }",
            "",
        ] {
            assert!(
                translate(&format!("@GET(\"/\") {bad} function main(): void {{}}")).is_err(),
                "{bad}"
            );
        }
    }
}
