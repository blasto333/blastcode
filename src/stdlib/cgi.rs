//! Bounded URL-encoded form input for a single native CGI process.
use super::{Function, Input, Module};

pub(super) static MODULE: Module = Module {
    name: "cgi",
    uses_http: false,
    functions: &[Function {
        name: "formField",
        rust: "blasto_cgi_form_field",
        inputs: &[Input::Text("name")],
    }],
    options: &[],
    options_type: "",
    renamed: &[],
    runtime: "fn blasto_cgi_form_field(name: String) -> Result<String, String> { blasto_cgi_read(&name) }\n",
    offline: "fn blasto_cgi_read(_: &str) -> Result<String, String> { Err(\"CGI input is off in tests\".into()) }\n",
    native: include_str!("cgi_native.rs.template"),
    crates: "",
    worker: None,
};
