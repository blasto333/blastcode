//! A browser bundle exposes one checked Blasto helper through a generated JS module.
use crate::backend::{self, quoted, Failure, Scratch};
use crate::frontend::Translation;
use crate::Options;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const ADAPTER: &str = include_str!("browser.mjs.template");
const SECTION: &str = "blasto.browser.v1";

pub fn public_get_index(code: &Translation, name: &str) -> Result<usize, Failure> {
    if !code.records.is_empty() {
        return Err(Failure::new(
            "browser",
            "keep interfaces out of a --public-get file",
        ));
    }
    code.declarations
        .iter()
        .position(|item| item.name == name && item.pure && item.route.is_some())
        .ok_or_else(|| Failure::new("browser", "--public-get requires an @GET function"))
}

fn dispatch(code: &mut Translation, name: &str) -> Result<String, Failure> {
    if !code.routes.is_empty() {
        return Err(Failure::new(
            "browser",
            "keep @GET routes in a separate server file",
        ));
    }
    if name.contains('.') {
        return Err(Failure::new(
            "browser",
            "export a plain helper that calls the namespaced function",
        ));
    }
    // An async loader would treat a callable named 'then' as a Promise.
    if name == "then" {
        return Err(Failure::new(
            "browser",
            "JavaScript reserves then for promises. Choose a different helper name.",
        ));
    }
    let helper = code
        .declarations
        .iter()
        .find(|item| item.name == name && item.pure)
        .ok_or_else(|| Failure::new("browser", "select a pure helper with --function"))?;
    if !helper.has_scalar_signature() {
        return Err(Failure::new(
            "browser",
            "use only integers, strings or booleans for browser inputs and results. Use `JSON.stringify` to return an object as text.",
        ));
    }
    let line = helper.line;
    let params = &helper.parameter_types;
    if params.len() > 32 {
        return Err(Failure::new(
            "browser",
            "browser helpers accept at most 32 arguments",
        ));
    }
    // Generate both sides from the parsed declaration. Never paste CLI text into code.
    let metadata = format!(
        r#"{{"name":{},"params":[{}],"result":{}}}"#,
        quoted(&helper.name),
        params
            .iter()
            .map(|ty| quoted(ty))
            .collect::<Vec<_>>()
            .join(","),
        quoted(helper.result_type.as_deref().expect("pure helper")),
    );
    let mut body = vec![
        "fn main() {".to_owned(),
        "let mut args = std::env::args().skip(1);".to_owned(),
    ];
    let mut args = Vec::new();
    for (i, ty) in params.iter().enumerate() {
        let parse = if ty == "string" {
            String::new()
        } else {
            let ty = if ty == "boolean" { "bool" } else { ty.as_str() };
            format!(".parse::<{ty}>().expect(\"invalid argument\")")
        };
        body.push(format!(
            r#"let p{i} = args.next().expect("missing argument"){parse};"#
        ));
        if let Some(route) = &helper.route {
            if let Some((param, limit)) = &route.bound {
                if route.params[i].0 == *param {
                    body.push(format!("assert!(p{i} <= {limit});"));
                }
            }
        }
        args.push(if ty == "string" && !code.owned_text {
            format!("p{i}.as_str()")
        } else {
            format!("p{i}")
        });
    }
    body.push("assert!(args.next().is_none());".into());
    body.push(format!(
        r#"println!("{{}}", f_{}({}));"#,
        helper.name,
        args.join(", ")
    ));
    body.push("}".into());
    for statement in body {
        code.emit(line, &statement);
    }
    Ok(metadata)
}

// WebAssembly uses unsigned LEB128 for section and string lengths.
fn length(bytes: &mut Vec<u8>, mut value: usize) {
    while value >= 128 {
        bytes.push((value as u8 & 0x7f) | 0x80);
        value >>= 7;
    }
    bytes.push(value as u8);
}

fn signature_section(metadata: &str) -> Vec<u8> {
    let mut payload = Vec::new();
    length(&mut payload, SECTION.len());
    payload.extend_from_slice(SECTION.as_bytes());
    payload.extend_from_slice(metadata.as_bytes());
    let mut section = vec![0]; // Custom section
    length(&mut section, payload.len());
    section.extend(payload);
    section
}

pub fn compile(
    scratch: &Scratch,
    mut code: Translation,
    opt: &Options,
) -> Result<PathBuf, Failure> {
    let name = opt
        .function
        .as_deref()
        .expect("browser build requires --function");
    let metadata = dispatch(&mut code, name)?;
    let program = backend::compile(scratch, &code, opt, false)?;
    fs::OpenOptions::new()
        .append(true)
        .open(&program)?
        .write_all(&signature_section(&metadata))?;
    let directory = scratch.0.join("browser");
    fs::create_dir(&directory)?;
    fs::rename(program, directory.join("program.wasm"))?;
    fs::write(
        directory.join("blasto.mjs"),
        ADAPTER
            .replace("__BLASTO_WASI__", include_str!("wasi.mjs.template"))
            .replace("__BLASTO_EXPORT__", &metadata),
    )?;
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_get_omits_private_code_before_linking() {
        let source = r#"function privateValue(): string { return "private-marker"; }
            @GET("/staff") function staff(): string { return privateValue(); }
            @GET("/count", "left", guests <= 5)
            function seats(guests: u32): u32 { return 5 - guests; }
            test(privateValue() === "test-marker");
            function main(): void { console.log("main-marker"); }"#;
        let full = crate::frontend::translate_docs(source).unwrap();
        assert!(public_get_index(&full, "privateValue").is_err());
        let index = public_get_index(&full, "seats").unwrap();
        let mut code = crate::frontend::translate_public_get(source, index).unwrap();
        dispatch(&mut code, "seats").unwrap();
        assert!(code.rust.contains("fn f_seats("));
        assert!(code.rust.contains("assert!(p0 <= 5);"));
        assert!(!code.rust.contains("-marker"));
        assert!(!code.rust.contains("f_privateValue"));
        assert!(!code.rust.contains("f_staff"));
        assert_eq!(code.rust.lines().count(), code.lines.len());

        let staff = public_get_index(&full, "staff").unwrap();
        let error = crate::frontend::translate_public_get(source, staff).unwrap_err();
        assert_eq!(error.line, 2);
        assert!(error.message.contains("cannot call `privateValue`"));
    }

    #[test]
    fn dispatch_exposes_only_the_requested_helper() {
        let mut code = crate::frontend::translate_browser(
            r#"function main(): void { console.log("ignored"); }
            function seating(n: u8): string { return n <= 4 ? "One row" : "Two rows"; }
            function other(): boolean { return true; }"#,
        )
        .unwrap();
        assert_eq!(
            dispatch(&mut code, "seating").unwrap(),
            r#"{"name":"seating","params":["u8"],"result":"string"}"#
        );
        assert_eq!(code.rust.matches("fn main()").count(), 1);
        let entry = code.rust.split_once("fn main()").unwrap().1;
        assert!(entry.contains("f_seating(p0)"));
        assert!(!entry.contains("ignored") && !entry.contains("f_other"));
        assert_eq!(code.rust.lines().count(), code.lines.len());
    }
}
