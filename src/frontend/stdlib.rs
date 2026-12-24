//! Calls to functions imported from `blasto:` modules. The registry in
//! `crate::stdlib` decides what exists. Nothing here loads a crate by name.
use super::{Hint, Mode, Parsed, Parser, Translation};
use crate::interop;
use crate::stdlib::{self, Function, Input, Module, OptionField, OptionKind};

pub(super) type StdFunction = (&'static Module, &'static Function);

/// The host sets these itself. Changing one could alter where a request goes.
const HOST_HEADERS: &[&str] = &[
    "connection",
    "content-length",
    "expect",
    "host",
    "keep-alive",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// Header names that usually hold a secret. Their values come from the
/// environment, so a key never needs to appear in a source file.
const SECRET_WORDS: &[&str] = &[
    "access-key",
    "api-key",
    "apikey",
    "authorization",
    "cookie",
    "credential",
    "password",
    "secret",
    "subscription-key",
    "token",
];

const SECRET_HELP: &str = "this header can hold a secret. Put the name of an environment variable in `headersEnv` or use `bearerEnv`";
const ENV_HELP: &str = "write the name of an environment variable in quotes, such as \"API_TOKEN\". Keep the secret itself out of the source";
const NAME_HELP: &str =
    "write a fixed name in quotes, using letters, digits and _. An address belongs in an environment variable";

fn secret_header(name: &str) -> bool {
    let name = name.to_ascii_lowercase().replace('_', "-");
    // Match the whole word here, so `X-Author` stays an ordinary header.
    name.split('-').any(|part| part == "auth") || SECRET_WORDS.iter().any(|w| name.contains(w))
}

fn header_name(name: &str) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_');
    !name.is_empty() && name.bytes().all(allowed)
}

fn env_name(name: &str) -> bool {
    let allowed = |b: u8| b == b'_' || b.is_ascii_uppercase() || b.is_ascii_digit();
    let digit = name.starts_with(|c: char| c.is_ascii_digit());
    // An access key ID from AWS or DigitalOcean also uses only capital letters
    // and digits.
    let starts = ["AKIA", "ASIA", "DO00", "DO80"];
    let key = name.len() == 20 && starts.iter().any(|start| name.starts_with(start));
    !name.is_empty() && name.len() <= 128 && !digit && !key && name.bytes().all(allowed)
}

fn fixed_name(name: &str, dash: bool) -> bool {
    let allowed = |b: u8| b == b'_' || b.is_ascii_alphanumeric() || (dash && b == b'-');
    let digit = name.starts_with(|c: char| c.is_ascii_digit());
    !name.is_empty() && name.len() <= 63 && !digit && name.bytes().all(allowed)
}

fn usage(module: &Module, function: &Function) -> String {
    let name = function.name;
    let mut inputs: Vec<_> = function.inputs.iter().map(Input::name).collect();
    if let Some(key) = module.key_option(function) {
        let inputs = inputs.join(", ");
        return format!(
            "use `{name}({inputs}, {{ {key}: \"SECRET_KEY\" }})` from `{module:?}`. \
             `{key}` names the environment variable that holds the key"
        );
    }
    // A module that only has options for keys has none for this function.
    let only_keys = |option: &OptionField| matches!(option.kind, OptionKind::KeyEnv { .. });
    if module.options.is_empty() || module.options.iter().all(only_keys) {
        let inputs = inputs.join(", ");
        return format!("use `{name}({inputs})` from `{module:?}`");
    }
    inputs.push("{ options }");
    let inputs = inputs.join(", ");
    let optional = |input: &&Input| matches!(input, Input::Optional(..));
    let optional = match function.inputs.iter().find(optional) {
        Some(input) => format!("`{}` and options are optional", input.name()),
        None => "Options are optional".into(),
    };
    let call = format!("use `{name}({inputs})` from `{module:?}`");
    format!("{call}. {optional}")
}

impl<'a> Parser<'a> {
    /// Each file sees only the names in its own imports.
    pub(super) fn std_function(&self, name: &str) -> Option<StdFunction> {
        let mut imports = self.unit?.std_imports.iter();
        let import = imports.find(|import| import.names.iter().any(|other| other == name))?;
        let module = stdlib::module(&import.path)?;
        let original = import.aliases.get(name).map_or(name, String::as_str);
        Some((module, module.function(original)?))
    }

    pub(super) fn at_std_call(&self) -> bool {
        if self.at_rust_call() {
            return true;
        }
        if self.unit.is_none_or(|unit| unit.std_imports.is_empty()) {
            return false;
        }
        let mut probe = self.look_ahead();
        let Ok(name) = probe.ident() else {
            return false;
        };
        probe.rest.starts_with('(') && self.std_function(name).is_some()
    }

    fn need_std_module(&mut self, name: &str, location: (usize, usize)) {
        if self.std_modules.iter().any(|module| module.name == name) {
            return;
        }
        let module = stdlib::module(&format!("{}{name}", stdlib::PREFIX))
            .expect("a Hybrid SDK depends on a registered module");
        self.std_modules.push(module);
        self.std_at.push(location);
    }

    /// Parse the arguments after `name(`. Keep the unchecked result for a
    /// guard or a fallback, and return a call that stops on failure.
    pub(super) fn std_call(
        &mut self,
        (module, function): StdFunction,
        offset: usize,
        depth: usize,
    ) -> Parsed<String> {
        self.needs_text = true;
        if !self.std_modules.iter().any(|m| m.name == module.name) {
            let location = self.location(offset);
            // Hybrid SDKs reuse the portable HTTP client and read a base URL
            // from the environment, so those modules load with the SDK.
            if module.uses_http {
                self.need_std_module("http", location);
                self.need_std_module("env", location);
            }
            self.std_modules.push(module);
            self.std_at.push(location);
        }
        let mut args = Vec::new();
        for (index, input) in function.inputs.iter().enumerate() {
            if let Input::Optional(_, default) = input {
                // A brace after the comma starts the options, never this text.
                let mut probe = self.look_ahead();
                if !probe.take(",") || probe.rest.starts_with([',', ')', '{']) {
                    args.push(format!("String::from({default:?})"));
                    continue;
                }
            }
            if (index > 0 && !self.take(",")) || self.rest.starts_with([',', ')', '{']) {
                return self.error_with_hint(usage(module, function), Hint::ArgumentCount);
            }
            args.push(match input {
                Input::Text(_) | Input::Bytes(_) | Input::Count(_) | Input::Optional(..) => {
                    self.expression(depth + 1)?
                }
                Input::Choice(name, choices) => self.std_choice(name, choices)?,
            });
        }
        // Options come first in a call that takes no inputs, and always start
        // with a brace. A stray comma is a mistake, not the start of options.
        let options = if args.is_empty() {
            self.rest.starts_with('{')
        } else {
            self.take(",") && !self.rest.starts_with(')')
        };
        if options && module.options.is_empty() {
            return self.error_with_hint(usage(module, function), Hint::ArgumentCount);
        }
        if !options && module.key_option(function).is_some() {
            return self.error_with_hint(usage(module, function), Hint::ArgumentCount);
        }
        if options {
            args.push(self.std_options((module, function), depth)?);
        } else if !module.options.is_empty() {
            args.push(format!("{}::default()", module.options_type));
        }
        if options {
            self.take(",");
        }
        if !self.take(")") {
            return self.error_with_hint(usage(module, function), Hint::ArgumentCount);
        }
        let call = format!("{}({})", function.rust, args.join(", "));
        let name = format!("{module:?}");
        let required = format!("blasto_std_require({name:?}, {call})");
        self.std_result = Some(call);
        Ok(self.mark_operator(offset, required))
    }

    fn std_choice(&mut self, name: &str, choices: &[&str]) -> Parsed<String> {
        let start = self.rest;
        if self.rest.starts_with(['"', '\'']) {
            let value = self.string_value()?;
            if choices.contains(&value.as_str()) && self.rest.starts_with(',') {
                return Ok(format!("{value:?}"));
            }
        }
        self.rest = start;
        let choices = choices.join(", ");
        self.error(format!("put the {name} in quotes. Choose from {choices}"))
    }

    fn std_options(&mut self, (module, function): StdFunction, depth: usize) -> Parsed<String> {
        let known = module.options.iter().map(|option| option.name);
        let known = known.collect::<Vec<_>>().join(", ");
        if !self.take("{") {
            return self.error(format!("write options in braces. Choose from {known}"));
        }
        let mut seen = Vec::new();
        let mut headers = Vec::new();
        let mut fields = String::new();
        while !self.rest.starts_with('}') {
            let start = self.rest;
            let name = self.ident()?;
            let Some(option) = module.options.iter().find(|o| o.name == name) else {
                self.rest = start;
                return self.error(format!("unknown option `{name}`. Choose from {known}"));
            };
            if seen.contains(&name) {
                self.rest = start;
                return self.error(format!("duplicate option `{name}`"));
            }
            seen.push(name);
            self.expect(":")?;
            let only = option.kind.only();
            if !only.is_empty() && !only.contains(&function.name) {
                self.rest = start;
                let only: Vec<_> = only.iter().map(|name| format!("`{name}`")).collect();
                return self.error(format!("use `{name}` only with {}", only.join(", ")));
            }
            let value = match option.kind {
                OptionKind::Env | OptionKind::EnvFor(_) => {
                    if name == "bearerEnv" {
                        self.std_header_name("Authorization".into(), start, &mut headers)?;
                    }
                    format!("Some({:?})", self.std_env()?)
                }
                OptionKind::KeyEnv { only } if !only.contains(&function.name) => {
                    self.rest = start;
                    let only = only.join("`, `");
                    return self.error(format!("use `{name}` only with `{only}`"));
                }
                OptionKind::KeyEnv { .. } => format!("Some({:?})", self.std_key_env()?),
                OptionKind::Headers => self.std_headers(false, &mut headers, depth)?,
                OptionKind::HeadersEnv => self.std_headers(true, &mut headers, depth)?,
                OptionKind::Name { dash } => format!("Some({:?})", self.std_name(dash)?),
                OptionKind::BindingFor(_) => format!("Some({:?})", self.std_name(false)?),
                OptionKind::Seconds { .. } | OptionKind::Count | OptionKind::Flag => {
                    format!("Some({})", self.expression(depth + 1)?)
                }
                OptionKind::Header(header) => {
                    self.std_header_name(header.into(), start, &mut headers)?;
                    format!("Some({})", self.expression(depth + 1)?)
                }
            };
            fields.push_str(&format!("{}: {value}, ", option.rust));
            if !self.take(",") {
                break;
            }
        }
        if module
            .key_option(function)
            .is_some_and(|key| !seen.contains(&key))
        {
            return self.error(usage(module, function));
        }
        self.expect("}")?;
        let name = module.options_type;
        Ok(format!("{name} {{ {fields}..{name}::default() }}"))
    }

    fn std_headers(
        &mut self,
        env: bool,
        headers: &mut Vec<String>,
        depth: usize,
    ) -> Parsed<String> {
        if !self.take("{") {
            return self.error("write headers in braces, as in `{ Accept: \"text/plain\" }`");
        }
        let mut values = Vec::new();
        while !self.rest.starts_with('}') {
            let start = self.rest;
            let name = if self.rest.starts_with(['"', '\'']) {
                self.string_value()?
            } else {
                self.ident()?.to_owned()
            };
            if !env && secret_header(&name) {
                self.rest = start;
                return self.error(SECRET_HELP);
            }
            let name = self.std_header_name(name, start, headers)?;
            self.expect(":")?;
            let value = if env {
                format!("{:?}", self.std_env()?)
            } else {
                self.expression(depth + 1)?
            };
            values.push(format!("({name:?}, {value})"));
            if !self.take(",") {
                break;
            }
        }
        self.expect("}")?;
        Ok(format!("vec![{}]", values.join(", ")))
    }

    /// Header names ignore letter case. Each one appears once per request.
    fn std_header_name(
        &mut self,
        name: String,
        start: &'a str,
        headers: &mut Vec<String>,
    ) -> Parsed<String> {
        let key = name.to_ascii_lowercase();
        let problem = if !header_name(&name) {
            "use letters, digits, - and _ in a header name"
        } else if HOST_HEADERS.contains(&key.as_str()) {
            "the HTTP client sets this header. Remove it here"
        } else if headers.contains(&key) {
            "set each header once"
        } else {
            headers.push(key);
            return Ok(name);
        };
        self.rest = start;
        self.error(problem)
    }

    /// Accept only the name of a variable.
    fn std_env(&mut self) -> Parsed<String> {
        self.std_fixed(env_name, ENV_HELP)
    }

    /// A key written in hex can pass for a variable name, so reject that too.
    fn std_key_env(&mut self) -> Parsed<String> {
        let hex = |name: &str| name.len() >= 32 && name.bytes().all(|b| b.is_ascii_hexdigit());
        self.std_fixed(|name| env_name(name) && !hex(name), ENV_HELP)
    }

    fn std_name(&mut self, dash: bool) -> Parsed<String> {
        self.std_fixed(|name| fixed_name(name, dash), NAME_HELP)
    }

    /// An error never repeats the text, since someone may have pasted a real
    /// key or a database address here.
    fn std_fixed(&mut self, valid: impl Fn(&str) -> bool, help: &str) -> Parsed<String> {
        let start = self.rest;
        if self.rest.starts_with(['"', '\'']) {
            let name = self.string_value()?;
            if valid(&name) && self.rest.starts_with([',', '}']) {
                return Ok(name);
            }
        }
        self.rest = start;
        self.error(help)
    }

    /// Add the runtime last. A host replaces only the offline transport.
    pub(super) fn emit_std(&self, output: &mut Translation) {
        if self.std_modules.is_empty() && !self.rust_calls {
            return;
        }
        output.runtime(stdlib::RUNTIME);
        if self.rust_calls {
            output.runtime(interop::RUNTIME);
        }
        if self.std_modules.iter().any(|module| module.uses_http) {
            output.runtime(stdlib::SDKREST);
        }
        if self.std_modules.iter().any(|module| module.portable()) {
            output.runtime(stdlib::VALUES);
        }
        if stdlib::uses_rest(&self.std_modules) {
            output.runtime(stdlib::REST_RUNTIME);
        }
        for module in &self.std_modules {
            output.runtime(module.runtime);
        }
        let transport = (output.rust.len(), output.lines.len());
        if stdlib::uses_rest(&self.std_modules) {
            output.runtime(stdlib::REST_OFFLINE);
        }
        for module in &self.std_modules {
            output.runtime(module.offline);
        }
        if !self.std_modules.is_empty() && !matches!(self.mode, Mode::Tests { .. }) {
            output.stdlib = Some(stdlib::Usage {
                modules: self.std_modules.clone(),
                at: self.std_at.clone(),
                transport,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{translate_project, Mode, Translation};
    use crate::backend::Failure;
    use crate::modules::Project;
    use std::path::Path;

    const IMPORT: &str = "import { get, post, put, patch, del, request, requestFull, postForm } from \"blasto:http\";\n";

    fn project(entry: &str, library: &str) -> Result<Translation, Failure> {
        let path = Path::new("main.blasto");
        let project = Project::load_with(path, entry.into(), |_| Ok(library.into()))?;
        translate_project(&project, Mode::Program, false)
    }

    fn body(code: &str) -> Result<Translation, Failure> {
        let main = format!("{IMPORT}function main(url: string): void {{ {code} }}");
        project(&main, "")
    }

    #[test]
    fn each_function_becomes_one_checked_call() {
        for (call, rust) in [
            ("get(url)", "blasto_http_get("),
            ("post(url, \"{}\")", "blasto_http_post("),
            ("put(url, \"{}\",)", "blasto_http_put("),
            ("patch(url, \"{}\")", "blasto_http_patch("),
            ("del(url)", "blasto_http_del("),
            (
                "request(\"OPTIONS\", url, \"\")",
                "blasto_http_request(\"OPTIONS\", ",
            ),
        ] {
            let code = body(&format!("console.log({call});")).unwrap();
            let start = format!("blasto_std_require(\"blasto:http\", {rust}");
            assert_eq!(code.rust.matches(&start).count(), 1, "{call}");
            assert!(code.rust.contains("BlastoHttpOptions::default()))"));
            assert_eq!(code.stdlib.unwrap().at[0].0, 2);
        }
        let statement = body("post(url, \"{}\");").unwrap().rust;
        assert!(statement.contains("let _ = ({"));
    }

    #[test]
    fn options_name_secrets_without_reading_them() {
        let code = body(
            r#"console.log(get(url, {
                headers: { Accept: "text/plain", "X-Author": url },
                bearerEnv: "MENU_TOKEN",
                headersEnv: { "X-Api-Key": 'MENU_KEY', },
            }));"#,
        )
        .unwrap()
        .rust;
        assert!(code.contains("headers: vec![(\"Accept\", "));
        assert!(code.contains("(\"X-Author\", "));
        assert!(code.contains("bearer_env: Some(\"MENU_TOKEN\")"));
        assert!(code.contains("headers_env: vec![(\"X-Api-Key\", \"MENU_KEY\")]"));
        assert!(!code.contains("std::env::var("));
    }

    #[test]
    fn numbers_switches_and_plain_headers_are_options_too() {
        let code = body(
            r#"let tries = 2;
            console.log(requestFull("PUT", url, "{}", {
                idempotencyKey: `order-${tries}`,
                followRedirects: tries === 2,
                maxRedirects: 3,
                maxRetries: tries,
                retryDelayMs: 250,
                timeoutMs: 9000,
            }));"#,
        )
        .unwrap()
        .rust;
        assert!(code.contains("blasto_http_request_full(\"PUT\", "));
        for option in [
            "idempotency_key: Some(",
            "follow_redirects: Some(",
            "max_redirects: Some(3",
            "max_retries: Some(",
            "retry_delay_ms: Some(250",
            "timeout_ms: Some(9000",
        ] {
            assert!(code.contains(option), "{option}");
        }
    }

    #[test]
    fn failures_use_the_existing_guard_and_fallback() {
        let strict = "blasto_std_require(\"";
        for annotation in ["", ": string"] {
            let guard = body(&format!(
                "if (const page{annotation} = get(url)) {{ console.log(page); }} \
                 else (const reason) {{ console.log(reason); }}"
            ))
            .unwrap();
            assert!(guard.handles_failure);
            let prefix = if annotation.is_empty() {
                "match "
            } else {
                "Result<String, String> = "
            };
            assert!(guard.rust.contains(&format!("{prefix}blasto_http_get(")));
            assert!(guard.rust.contains("Ok(v_page) =>"));
            assert!(guard.rust.contains("Err(v_reason) =>"));
            assert!(!guard.rust.contains(strict));
        }
        let fallback = body("console.log(get(url) ?? \"closed\");").unwrap();
        assert!(fallback.handles_failure);
        assert!(fallback.rust.contains(".ok().unwrap_or_else(|| "));
        assert!(!fallback.rust.contains(strict));

        // Only the outer call has a fallback. The inner one stays strict.
        let nested = body("console.log(post(url, get(url)) ?? \"closed\");").unwrap();
        assert_eq!(nested.rust.matches(strict).count(), 1);
    }

    #[test]
    fn mistakes_stop_at_compile_time() {
        for (call, problem) in [
            ("get()", "use `get(url, { options })` from `blasto:http`"),
            ("post(url)", "use `post(url, body, { options })`"),
            ("get(url, url)", "write options in braces"),
            ("get(url, { retry: 3 })", "unknown option `retry`"),
            (
                "postForm(url)",
                "use `postForm(url, fields, { options })` from `blasto:http`",
            ),
            (
                "requestFull(url, url, \"\")",
                "put the method in quotes. Choose from GET",
            ),
            (
                "get(url, { maxRetries: 1, maxRetries: 2 })",
                "duplicate option",
            ),
            (
                "get(url, { idempotencyKey: url, headers: { \"idempotency-key\": url } })",
                "set each header once",
            ),
            (
                "get(url, { bearerEnv: \"A\", bearerEnv: \"B\" })",
                "duplicate option",
            ),
            ("get(url, { headers: url })", "write headers in braces"),
            ("get(url, { headers: { Host: url } })", "sets this header"),
            (
                "get(url, { headers: { Accept: url, \"accept\": url } })",
                "set each header once",
            ),
            (
                "get(url, { bearerEnv: \"A\", headersEnv: { Authorization: \"B\" } })",
                "set each header once",
            ),
            (
                "get(url, { headers: { \"X Team\": url } })",
                "in a header name",
            ),
            ("request(\"FETCH\", url, \"\")", "Choose from GET, POST"),
            ("request(url, url, \"\")", "put the method in quotes"),
        ] {
            let error = body(&format!("console.log({call});")).unwrap_err();
            assert_eq!(error.line(), Some(2), "{call}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    #[test]
    fn a_pasted_secret_is_rejected_and_never_repeated() {
        for options in [
            "bearerEnv: \"sample-Key-123\"",
            "bearerEnv: \"API_TOKEN\" + \"sample-Key-123\"",
            "headersEnv: { \"X-Api-Key\": \"sample-Key-123\" }",
            "headers: { Authorization: \"Bearer sample-Key-123\" }",
            "headers: { \"X-Api-Key\": \"sample-Key-123\" }",
            "headers: { \"x_auth\": \"sample-Key-123\" }",
            "headers: { Cookie: \"id=sample-Key-123\" }",
        ] {
            let error = body(&format!("console.log(get(url, {{ {options} }}));")).unwrap_err();
            assert!(error.message().contains("environment variable"));
            assert!(!error.message().contains("sample-Key"), "{options}");
        }
    }

    #[test]
    fn imported_names_belong_to_one_file() {
        let library = "export function page(): string { return get(\"https://a.test\"); }";
        let main = "import { page } from \"./page.blasto\";\n\
                    import { get } from \"blasto:http\";\n\
                    function main(): void { console.log(get(page())); }";
        let error = project(main, library).unwrap_err();
        assert!(error.message().contains("unknown function `get`"));
        assert_eq!(error.file(), Some(Path::new("page.blasto")));

        let library = format!("import {{ get }} from \"blasto:http\";\n{library}");
        let code = project(main, &library).unwrap();
        assert_eq!(code.rust.matches("blasto_std_require(\"").count(), 2);
        assert_eq!(code.stdlib.unwrap().modules.len(), 1);

        let twice = format!("{IMPORT}function get(): u8 {{ return 1; }}");
        let error = project(&twice, "").unwrap_err();
        assert!(error.message().contains("`get` is already imported"));

        // Without the import, `get` is an ordinary helper name.
        let local =
            "function get(): u8 { return 1; } function main(): void { console.log(get()); }";
        assert!(project(local, "").unwrap().stdlib.is_none());
    }

    #[test]
    fn unknown_imports_list_the_choices() {
        for (import, line, problem) in [
            (
                "import { get }\nfrom \"blasto:web\";",
                2,
                "unknown standard library module `blasto:web`. Choose from `blasto:http`",
            ),
            (
                "import { get,\n  head } from \"blasto:http\";",
                2,
                "does not export `head`. Choose from `get`",
            ),
            (
                "import { delete } from \"blasto:http\";",
                1,
                "does not export `delete`. Use `del`",
            ),
            (
                "import { fetch } from \"blasto:http\";",
                1,
                "does not export `fetch`. Use `request`",
            ),
        ] {
            let source = format!("{import}\nfunction main(): void {{}}");
            let error = project(&source, "").unwrap_err();
            assert_eq!(error.line(), Some(line), "{import}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    fn database(call: &str) -> Result<Translation, Failure> {
        let source = format!(
            "import {{ query, queryOne, execute, transaction }} from \"blasto:sql\";\n\
             import {{ find, findOne, insertOne, updateOne, deleteOne }} from \"blasto:mongodb\";\n\
             function main(text: string): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    #[test]
    fn an_optional_input_has_a_default_before_the_options() {
        let sql = "BlastoSqlOptions";
        let mongo = "BlastoMongodbOptions";
        for (call, function, middle, options) in [
            (
                "query(text)",
                "blasto_sql_query(",
                "String::from(\"[]\"), ",
                format!("{sql}::default()"),
            ),
            (
                "queryOne(text, { binding: \"MENU_DB\" })",
                "blasto_sql_query_one(",
                "String::from(\"[]\"), ",
                format!("{sql} {{ binding: Some(\"MENU_DB\"), .."),
            ),
            (
                "execute(text, \"[5]\", { urlEnv: \"MENU_URL\", },)",
                "blasto_sql_execute(",
                "String::from(\"[5]\"), ",
                format!("{sql} {{ url_env: Some(\"MENU_URL\"), .."),
            ),
            (
                "transaction(text, { binding: \"MENU_DB\" })",
                "blasto_sql_transaction(",
                "",
                format!("{sql} {{ binding: Some(\"MENU_DB\"), .."),
            ),
            (
                "find(text,)",
                "blasto_mongodb_find(",
                "String::from(\"{}\"), ",
                format!("{mongo}::default()"),
            ),
            (
                "findOne(text, { database: \"cafe-menu\" })",
                "blasto_mongodb_find_one(",
                "String::from(\"{}\"), ",
                format!("{mongo} {{ database: Some(\"cafe-menu\"), .."),
            ),
            (
                "insertOne(text, \"{}\", { uriEnv: \"CAFE_URI\" })",
                "blasto_mongodb_insert_one(",
                "String::from(\"{}\"), ",
                format!("{mongo} {{ uri_env: Some(\"CAFE_URI\"), .."),
            ),
            (
                "updateOne(text, \"{}\", \"{1}\")",
                "blasto_mongodb_update_one(",
                "String::from(\"{}\"), String::from(\"{1}\"), ",
                format!("{mongo}::default()"),
            ),
            (
                "deleteOne(text, \"{}\", { databaseEnv: \"CAFE_DATABASE\" })",
                "blasto_mongodb_delete_one(",
                "String::from(\"{}\"), ",
                format!("{mongo} {{ database_env: Some(\"CAFE_DATABASE\"), .."),
            ),
        ] {
            let rust = database(call).unwrap().rust;
            assert!(rust.contains(&format!(", {function}")), "{call}");
            assert!(rust.contains(&format!("{middle}{options}")), "{call}");
        }
    }

    #[test]
    fn database_mistakes_stop_at_compile_time() {
        for (call, problem) in [
            (
                "query()",
                "use `query(sql, params, { options })` from `blasto:sql`. `params` and options are optional",
            ),
            ("query(text, text, text)", "write options in braces"),
            (
                "deleteOne(text)",
                "use `deleteOne(collection, filter, { options })` from `blasto:mongodb`",
            ),
            (
                "updateOne(text, text)",
                "use `updateOne(collection, filter, update, { options })`",
            ),
            (
                "query(text, { url: text })",
                "unknown option `url`. Choose from urlEnv, binding",
            ),
            (
                "find(text, { uri: text })",
                "unknown option `uri`. Choose from uriEnv, databaseEnv, database, restEnv",
            ),
            (
                "query(text, { binding: text })",
                "write a fixed name in quotes",
            ),
            (
                "query(text, { binding: \"MENU-DB\" })",
                "write a fixed name in quotes",
            ),
            (
                "find(text, { database: \"\" })",
                "write a fixed name in quotes",
            ),
        ] {
            let error = database(call).unwrap_err();
            assert_eq!(error.line(), Some(3), "{call}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    #[test]
    fn a_pasted_database_address_is_rejected_and_never_repeated() {
        for call in [
            "query(text, { urlEnv: \"postgres://sam:sample-pw@db.test/menu\" })",
            "query(text, { binding: \"mysql://sam:sample-pw@db.test/menu\" })",
            "find(text, { uriEnv: \"mongodb://sam:sample-pw@db.test\" })",
            "find(text, { databaseEnv: \"mongodb://sam:sample-pw@db.test\" })",
            "find(text, { database: \"mongodb://sam:sample-pw@db.test\" })",
        ] {
            let error = database(call).unwrap_err();
            assert!(error.message().contains("environment variable"), "{call}");
            assert!(!error.message().contains("sample-pw"), "{call}");
        }
    }

    fn cache(module: &str, call: &str) -> Result<Translation, Failure> {
        let exists = if module == "redis" { ", exists" } else { "" };
        let source = format!(
            "import {{ get, set, del, incr{exists} }} from \"blasto:{module}\";\n\
             function main(key: string, seconds: u32): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    #[test]
    fn cache_calls_accept_a_time_limit_only_when_saving() {
        for (module, options) in [
            ("redis", "BlastoRedisOptions"),
            ("memcached", "BlastoMemcachedOptions"),
        ] {
            for name in ["get", "del", "incr"] {
                let rust = cache(module, &format!("{name}(key)")).unwrap().rust;
                let start = format!("\"blasto:{module}\", blasto_{module}_{name}(");
                assert!(rust.contains(&start), "{module} {name}");
                assert!(rust.contains(&format!("{options}::default()")));

                let call = format!("{name}(key, {{ ttlSeconds: 60 }})");
                let error = cache(module, &call).unwrap_err();
                assert_eq!(error.line(), Some(2), "{call}");
                let problem = "use `ttlSeconds` only with `set`";
                assert!(error.message().contains(problem), "{}", error.message());
            }
            for (seconds, rust) in [
                ("60", "Some(60)"),
                ("seconds", "Some(v_seconds.blasto_read())"),
            ] {
                let call = format!(
                    "set(key, \"Tea\", {{ urlEnv: \"CAFE_CACHE\", ttlSeconds: {seconds} }})"
                );
                let code = cache(module, &call).unwrap().rust;
                assert!(code.contains("url_env: Some(\"CAFE_CACHE\")"), "{call}");
                assert!(code.contains(&format!("ttl_seconds: {rust}")), "{call}");
            }
        }
        let code = cache("redis", "exists(key, { binding: \"MENU_KV\" })").unwrap();
        assert!(code.rust.contains("binding: Some(\"MENU_KV\")"));
    }

    #[test]
    fn cache_mistakes_stop_at_compile_time() {
        for (module, call, problem) in [
            (
                "redis",
                "set(key)",
                "use `set(key, value, { options })` from `blasto:redis`",
            ),
            (
                "redis",
                "get(key, { url: key })",
                "unknown option `url`. Choose from urlEnv, binding, ttlSeconds",
            ),
            (
                "redis",
                "get(key, { binding: \"MENU-KV\" })",
                "write a fixed name in quotes",
            ),
            (
                "memcached",
                "get()",
                "use `get(key, { options })` from `blasto:memcached`",
            ),
            (
                "memcached",
                "get(key, { binding: \"CACHE\" })",
                "unknown option `binding`. Choose from urlEnv, ttlSeconds",
            ),
        ] {
            let error = cache(module, call).unwrap_err();
            assert_eq!(error.line(), Some(2), "{call}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    #[test]
    fn a_pasted_cache_address_is_rejected_and_never_repeated() {
        for (module, options) in [
            ("redis", "urlEnv: \"redis://sam:sample-pw@cache.test\""),
            ("redis", "binding: \"rediss://sam:sample-pw@cache.test\""),
            (
                "memcached",
                "urlEnv: \"memcache://sam:sample-pw@cache.test\"",
            ),
        ] {
            let error = cache(module, &format!("get(key, {{ {options} }})")).unwrap_err();
            assert!(error.message().contains("environment variable"), "{module}");
            assert!(!error.message().contains("sample-pw"), "{module}");
        }
    }

    fn cloud(module: &str, call: &str) -> Result<Translation, Failure> {
        let names = if module == "aws" {
            "s3Get, s3Put, s3Delete, sqsSend, getSecret"
        } else {
            "storageGet, storagePut, storageDelete, pubsubPublish, getSecret"
        };
        let source = format!(
            "import {{ {names} }} from \"blasto:{module}\";\n\
             function main(name: string, text: string): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    fn crypto(call: &str) -> Result<Translation, Failure> {
        let source = format!(
            "import {{ sha256, hmacSha256, verifyHmacSha256, encrypt, decrypt, hashPassword, \
             verifyPassword, randomBytes, randomUuid }} from \"blasto:crypto\";\n\
             function main(text: string, count: u32): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    #[test]
    fn each_cloud_function_becomes_one_checked_call() {
        for (module, call, rust) in [
            ("aws", "s3Get(name, text)", "s3_get"),
            ("aws", "s3Put(name, text, \"Tea\")", "s3_put"),
            ("aws", "s3Delete(name, text)", "s3_delete"),
            ("aws", "sqsSend(name, text)", "sqs_send"),
            ("aws", "getSecret(name)", "get_secret"),
            ("gcp", "storageGet(name, text)", "storage_get"),
            ("gcp", "storagePut(name, text, \"Tea\")", "storage_put"),
            ("gcp", "storageDelete(name, text)", "storage_delete"),
            ("gcp", "pubsubPublish(name, text)", "pubsub_publish"),
            ("gcp", "getSecret(name)", "get_secret"),
        ] {
            let code = cloud(module, call).unwrap();
            let start = format!("\"blasto:{module}\", blasto_{module}_{rust}(");
            assert_eq!(code.rust.matches(&start).count(), 1, "{call}");
            assert_eq!(code.stdlib.unwrap().at[0].0, 2);
        }
        let aws = cloud("aws", "getSecret(name, { regionEnv: \"CAFE_REGION\" })");
        let aws = aws.unwrap().rust;
        assert!(aws.contains("region_env: Some(\"CAFE_REGION\")"));
        let gcp = cloud("gcp", "getSecret(name, { projectEnv: \"CAFE_PROJECT\" })");
        let gcp = gcp.unwrap().rust;
        assert!(gcp.contains("project_env: Some(\"CAFE_PROJECT\")"));
    }

    #[test]
    fn cloud_credentials_are_rejected_and_never_repeated() {
        for (module, options, problem) in [
            (
                "aws",
                "regionEnv: \"us-east-1\"",
                "name of an environment variable",
            ),
            (
                "aws",
                "regionEnv: \"AKIASAMPLEKEY1234567\"",
                "name of an environment variable",
            ),
            (
                "aws",
                "accessKeyId: \"AKIASAMPLEKEY1234567\"",
                "unknown option `accessKeyId`. Choose from regionEnv",
            ),
            (
                "aws",
                "secretAccessKey: \"SAMPLEKEY\"",
                "unknown option `secretAccessKey`. Choose from regionEnv",
            ),
            (
                "gcp",
                "projectEnv: \"{ private_key: SAMPLEKEY }\"",
                "name of an environment variable",
            ),
            (
                "gcp",
                "credentials: \"SAMPLEKEY\"",
                "unknown option `credentials`. Choose from projectEnv",
            ),
        ] {
            let error = cloud(module, &format!("getSecret(name, {{ {options} }})")).unwrap_err();
            assert_eq!(error.line(), Some(2), "{options}");
            assert!(error.message().contains(problem), "{}", error.message());
            assert!(!error.message().contains("SAMPLEKEY"), "{options}");
        }
    }

    fn storage(module: &str, call: &str) -> Result<Translation, Failure> {
        let names = match module {
            "bunny" => "getFile, putFile, deleteFile, listFiles, purgeCache",
            "dropbox" => "download, upload, deleteFile, listFolder",
            _ => "download, upload, deleteFile, listFiles",
        };
        let source = format!(
            "import {{ {names} }} from \"blasto:{module}\";\n\
             function main(name: string, text: string): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    fn provider(module: &str, call: &str) -> Result<Translation, Failure> {
        let names = match module {
            "azure" => "blobGet, blobPut, blobDelete, queueSend, getSecret",
            "digitalocean" => "spacesGet, spacesPut, spacesDelete, apiGet, apiPost, apiDelete",
            _ => "r2Get, r2Put, r2Delete, kvGet, kvPut, kvDelete, apiGet, apiPost",
        };
        let source = format!(
            "import {{ {names} }} from \"blasto:{module}\";\n\
             function main(name: string, text: string): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    #[test]
    fn each_storage_function_becomes_one_checked_call() {
        for (module, call, rust) in [
            ("bunny", "getFile(name)", "get_file"),
            ("bunny", "putFile(name, text)", "put_file"),
            ("bunny", "deleteFile(name)", "delete_file"),
            ("bunny", "listFiles(name)", "list_files"),
            ("bunny", "purgeCache(name)", "purge_cache"),
            ("dropbox", "download(name)", "download"),
            ("dropbox", "upload(name, text)", "upload"),
            ("dropbox", "deleteFile(name)", "delete_file"),
            ("dropbox", "listFolder(name)", "list_folder"),
            ("gdrive", "download(name)", "download"),
            ("gdrive", "upload(name, text)", "upload"),
            ("gdrive", "deleteFile(name)", "delete_file"),
            ("gdrive", "listFiles(name)", "list_files"),
        ] {
            let code = storage(module, call).unwrap();
            let start = format!("\"blasto:{module}\", blasto_{module}_{rust}(");
            assert_eq!(code.rust.matches(&start).count(), 1, "{call}");
            assert_eq!(code.stdlib.unwrap().at[0].0, 2);
        }
    }

    #[test]
    fn each_provider_function_becomes_one_checked_call() {
        for (module, call, rust) in [
            ("azure", "blobGet(name, text)", "blob_get"),
            ("azure", "blobPut(name, text, \"Tea\")", "blob_put"),
            ("azure", "blobDelete(name, text)", "blob_delete"),
            ("azure", "queueSend(name, text)", "queue_send"),
            ("azure", "getSecret(name)", "get_secret"),
            ("digitalocean", "spacesGet(name, text)", "spaces_get"),
            ("digitalocean", "spacesPut(name, text, text)", "spaces_put"),
            ("digitalocean", "spacesDelete(name, text)", "spaces_delete"),
            ("digitalocean", "apiGet(name)", "api_get"),
            ("digitalocean", "apiPost(name, text)", "api_post"),
            ("digitalocean", "apiDelete(name)", "api_delete"),
            ("cloudflare", "r2Get(name)", "r2_get"),
            ("cloudflare", "r2Put(name, text)", "r2_put"),
            ("cloudflare", "r2Delete(name)", "r2_delete"),
            ("cloudflare", "kvGet(name)", "kv_get"),
            ("cloudflare", "kvPut(name, text)", "kv_put"),
            ("cloudflare", "kvDelete(name)", "kv_delete"),
            ("cloudflare", "apiGet(name)", "api_get"),
            ("cloudflare", "apiPost(name, text)", "api_post"),
        ] {
            let code = provider(module, call).unwrap();
            let start = format!("\"blasto:{module}\", blasto_{module}_{rust}(");
            assert_eq!(code.rust.matches(&start).count(), 1, "{call}");
            assert_eq!(code.stdlib.unwrap().at[0].0, 2);
        }
    }

    #[test]
    fn storage_options_name_variables() {
        for (module, call, option, rust) in [
            ("bunny", "getFile", "accessKeyEnv", "access_key_env"),
            ("bunny", "purgeCache", "apiKeyEnv", "api_key_env"),
            ("bunny", "listFiles", "zoneEnv", "zone_env"),
            ("bunny", "deleteFile", "regionEnv", "region_env"),
            ("dropbox", "download", "tokenEnv", "token_env"),
            ("gdrive", "download", "tokenEnv", "token_env"),
        ] {
            let call = format!("{call}(name, {{ {option}: \"CAFE_NAME\" }})");
            let code = storage(module, &call).unwrap().rust;
            assert!(code.contains(&format!("{rust}: Some(\"CAFE_NAME\")")));
            assert!(!code.contains("std::env::var("));
        }
    }

    #[test]
    fn storage_keys_are_rejected_and_never_repeated() {
        for (module, options, problem) in [
            (
                "bunny",
                "accessKeyEnv: \"sample-pw\"",
                "name of an environment variable",
            ),
            (
                "bunny",
                "apiKeyEnv: \"sample-pw\"",
                "name of an environment variable",
            ),
            (
                "bunny",
                "accessKey: \"sample-pw\"",
                "unknown option `accessKey`. Choose from accessKeyEnv, apiKeyEnv, zoneEnv, regionEnv",
            ),
            (
                "dropbox",
                "tokenEnv: \"sl.sample-pw\"",
                "name of an environment variable",
            ),
            (
                "dropbox",
                "tokenEnv: text",
                "name of an environment variable",
            ),
            (
                "dropbox",
                "token: \"sl.sample-pw\"",
                "unknown option `token`. Choose from tokenEnv",
            ),
            (
                "gdrive",
                "tokenEnv: \"ya29.sample-pw\"",
                "name of an environment variable",
            ),
            (
                "gdrive",
                "credentials: \"sample-pw\"",
                "unknown option `credentials`. Choose from tokenEnv",
            ),
        ] {
            let call = format!("deleteFile(name, {{ {options} }})");
            let error = storage(module, &call).unwrap_err();
            assert_eq!(error.line(), Some(2), "{options}");
            assert!(error.message().contains(problem), "{}", error.message());
            assert!(!error.message().contains("sample-pw"), "{options}");
        }
    }

    #[test]
    fn storage_mistakes_stop_at_compile_time() {
        for (module, call, problem) in [
            (
                "bunny",
                "putFile(name)",
                "use `putFile(path, body, { options })` from `blasto:bunny`",
            ),
            (
                "dropbox",
                "upload(name)",
                "use `upload(path, body, { options })` from `blasto:dropbox`",
            ),
            (
                "gdrive",
                "download()",
                "use `download(fileId, { options })` from `blasto:gdrive`",
            ),
        ] {
            let error = storage(module, call).unwrap_err();
            assert!(error.message().contains(problem), "{}", error.message());
        }
        let source = "import { purge } from \"blasto:bunny\";\nfunction main(): void {}";
        let error = project(source, "").unwrap_err();
        assert!(error.message().contains("Use `purgeCache`"));
    }

    #[test]
    fn a_provider_option_works_only_where_it_has_a_use() {
        for (module, call, rust) in [
            (
                "azure",
                "queueSend(name, text, { accountEnv: \"CAFE_ACCOUNT\" })",
                "account_env: Some(\"CAFE_ACCOUNT\")",
            ),
            (
                "azure",
                "getSecret(name, { vaultUrlEnv: \"CAFE_VAULT\" })",
                "vault_url_env: Some(\"CAFE_VAULT\")",
            ),
            (
                "digitalocean",
                "spacesGet(name, text, { regionEnv: \"CAFE_REGION\" })",
                "region_env: Some(\"CAFE_REGION\")",
            ),
            (
                "digitalocean",
                "apiGet(name, { tokenEnv: \"CAFE_TOKEN\" })",
                "token_env: Some(\"CAFE_TOKEN\")",
            ),
            (
                "cloudflare",
                "r2Get(name, { bucketEnv: \"CAFE_BUCKET\", binding: \"MENU\" })",
                "bucket_env: Some(\"CAFE_BUCKET\"), binding: Some(\"MENU\")",
            ),
            (
                "cloudflare",
                "kvGet(name, { namespaceEnv: \"CAFE_KV\", accountIdEnv: \"CAFE_ID\" })",
                "namespace_env: Some(\"CAFE_KV\"), account_id_env: Some(\"CAFE_ID\")",
            ),
        ] {
            let code = provider(module, call).unwrap().rust;
            assert!(code.contains(rust), "{call}");
        }
        for (module, call, problem) in [
            (
                "azure",
                "getSecret(name, { accountEnv: \"CAFE_ACCOUNT\" })",
                "use `accountEnv` only with `blobGet`, `blobPut`, `blobDelete`, `queueSend`",
            ),
            (
                "azure",
                "blobGet(name, text, { vaultUrlEnv: \"CAFE_VAULT\" })",
                "use `vaultUrlEnv` only with `getSecret`",
            ),
            (
                "digitalocean",
                "apiGet(name, { regionEnv: \"CAFE_REGION\" })",
                "use `regionEnv` only with `spacesGet`, `spacesPut`, `spacesDelete`",
            ),
            (
                "cloudflare",
                "kvGet(name, { bucketEnv: \"CAFE_BUCKET\" })",
                "use `bucketEnv` only with `r2Get`, `r2Put`, `r2Delete`",
            ),
            (
                "cloudflare",
                "r2Get(name, { tokenEnv: \"CAFE_TOKEN\" })",
                "use `tokenEnv` only with `kvGet`",
            ),
            (
                "cloudflare",
                "apiGet(name, { binding: \"MENU\" })",
                "use `binding` only with `r2Get`",
            ),
            (
                "cloudflare",
                "r2Get(name, { binding: \"cafe-menu\" })",
                "write a fixed name in quotes",
            ),
            (
                "digitalocean",
                "apiPost(name)",
                "use `apiPost(path, bodyJson, { options })` from `blasto:digitalocean`",
            ),
        ] {
            let error = provider(module, call).unwrap_err();
            assert_eq!(error.line(), Some(2), "{call}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    #[test]
    fn provider_credentials_are_rejected_and_never_repeated() {
        for (module, call) in [
            ("azure", "getSecret(name, { vaultUrlEnv: \"sample-Key\" })"),
            (
                "azure",
                "blobGet(name, text, { accountKey: \"sample-Key\" })",
            ),
            ("digitalocean", "apiGet(name, { tokenEnv: \"sample-Key\" })"),
            ("digitalocean", "apiGet(name, { token: \"sample-Key\" })"),
            (
                "digitalocean",
                "spacesGet(name, text, { regionEnv: \"DO00SAMPLEKEY1234567\" })",
            ),
            ("cloudflare", "apiGet(name, { tokenEnv: \"sample-Key\" })"),
            ("cloudflare", "kvGet(name, { apiToken: \"sample-Key\" })"),
            ("cloudflare", "r2Get(name, { binding: \"sample-Key\" })"),
        ] {
            let error = provider(module, call).unwrap_err();
            let text = error.message();
            let known = text.contains("environment variable") || text.contains("unknown option");
            assert!(known, "{text}");
            assert!(!text.contains("sample-Key"), "{call}");
            assert!(!text.contains("SAMPLEKEY"), "{call}");
        }
    }

    fn core(module: &str, call: &str) -> Result<Translation, Failure> {
        let names = match module {
            "fs" => "readText, writeText, appendText, exists, removeFile, createDir, listDir",
            "path" => "join, dirname, basename, extension, normalize",
            "env" => "get, has, currentDir",
            "time" => "nowIso, nowUnixMs, formatUtc, parseIso, sleepMs",
            "json" => "get, pretty, minify, validate",
            "regex" => "isMatch, find, replaceAll",
            "url" => "parse, encode, decode, join",
            "process" => "args, run, exit",
            "sync" => "set, get, has, remove, add, swap",
            "csv" => "parse, parseRecords, stringify, stringifyRecords",
            "yaml" | "toml" => "parse, stringify",
            _ => "gzip, gunzip",
        };
        let source = format!(
            "import {{ {names} }} from \"blasto:{module}\";\n\
             function main(text: string, ms: u32): void {{ console.log({call}); }}"
        );
        project(&source, "")
    }

    #[test]
    fn each_core_function_becomes_one_call_without_options() {
        for (module, call, rust) in [
            ("fs", "readText(text)", "read_text"),
            ("fs", "writeText(text, \"Tea\")", "write_text"),
            ("fs", "appendText(text, \"Tea\",)", "append_text"),
            ("fs", "exists(text)", "exists"),
            ("fs", "removeFile(text)", "remove_file"),
            ("fs", "createDir(text)", "create_dir"),
            ("fs", "listDir(text)", "list_dir"),
            ("path", "join(text, \"menu\")", "join"),
            ("path", "dirname(text)", "dirname"),
            ("path", "basename(text)", "basename"),
            ("path", "extension(text)", "extension"),
            ("path", "normalize(text)", "normalize"),
            ("env", "get(text)", "get"),
            ("env", "has(text)", "has"),
            ("env", "currentDir()", "current_dir"),
            ("time", "nowIso()", "now_iso"),
            ("time", "nowUnixMs()", "now_unix_ms"),
            ("time", "formatUtc(text, \"%Y\")", "format_utc"),
            ("time", "parseIso(text)", "parse_iso"),
            ("time", "sleepMs(ms)", "sleep_ms"),
            ("json", "get(text, \"/name\")", "get"),
            ("json", "pretty(text)", "pretty"),
            ("json", "minify(text)", "minify"),
            ("json", "validate(text)", "validate"),
            ("regex", "isMatch(\"Tea\", text)", "is_match"),
            ("regex", "find(\"Tea\", text)", "find"),
            ("regex", "replaceAll(\"Tea\", text, \"\")", "replace_all"),
            ("url", "parse(text)", "parse"),
            ("url", "encode(text)", "encode"),
            ("url", "decode(text)", "decode"),
            ("url", "join(text, \"menu\")", "join"),
            ("compress", "gzip(text)", "gzip"),
            ("compress", "gunzip(text)", "gunzip"),
            ("process", "args()", "args"),
            ("process", "run(text, \"[]\")", "run"),
            ("process", "exit(ms)", "exit"),
            ("sync", "set(text, \"Tea\")", "set"),
            ("sync", "get(text)", "get"),
            ("sync", "has(text)", "has"),
            ("sync", "remove(text)", "remove"),
            ("sync", "add(text, -1)", "add"),
            ("sync", "swap(text, \"Tea\")", "swap"),
            ("csv", "parse(text)", "parse"),
            ("csv", "parseRecords(text,)", "parse_records"),
            ("csv", "stringify(text)", "stringify"),
            ("csv", "stringifyRecords(text)", "stringify_records"),
            ("yaml", "parse(text)", "parse"),
            ("yaml", "stringify(text)", "stringify"),
            ("toml", "parse(text)", "parse"),
            ("toml", "stringify(text)", "stringify"),
        ] {
            let code = core(module, call).unwrap();
            let start = format!("\"blasto:{module}\", blasto_{module}_{rust}(");
            assert_eq!(code.rust.matches(&start).count(), 1, "{call}");
            assert_eq!(code.stdlib.unwrap().at[0].0, 2);
        }
        let sleep = core("time", "sleepMs(ms)").unwrap().rust;
        assert!(sleep.contains("blasto_time_sleep_ms(v_ms.blasto_read())"));
    }

    #[test]
    fn core_mistakes_stop_at_compile_time() {
        for (module, call, problem) in [
            ("fs", "readText()", "use `readText(path)` from `blasto:fs`"),
            (
                "fs",
                "writeText(text)",
                "use `writeText(path, content)` from `blasto:fs`",
            ),
            (
                "path",
                "join(text, text, text)",
                "use `join(base, child)` from `blasto:path`",
            ),
            (
                "env",
                "get(text, { fallback: text })",
                "use `get(name)` from `blasto:env`",
            ),
            ("time", "nowIso(5)", "use `nowIso()` from `blasto:time`"),
            ("time", "nowIso(,)", "use `nowIso()` from `blasto:time`"),
            (
                "regex",
                "replaceAll(text, text)",
                "use `replaceAll(pattern, text, replacement)` from `blasto:regex`",
            ),
            (
                "process",
                "run(text)",
                "use `run(program, argsJson)` from `blasto:process`",
            ),
            (
                "process",
                "exit()",
                "use `exit(code)` from `blasto:process`",
            ),
            (
                "sync",
                "add(text)",
                "use `add(name, amount)` from `blasto:sync`",
            ),
            (
                "csv",
                "parseRecords(text, text)",
                "use `parseRecords(csvText)` from `blasto:csv`",
            ),
            (
                "yaml",
                "stringify()",
                "use `stringify(jsonText)` from `blasto:yaml`",
            ),
            (
                "toml",
                "parse(text, { strict: true })",
                "use `parse(tomlText)` from `blasto:toml`",
            ),
        ] {
            let error = core(module, call).unwrap_err();
            assert_eq!(error.line(), Some(2), "{call}");
            assert_eq!(error.message(), problem, "{call}");
        }
        for (module, name, better) in [
            ("fs", "readFile", "readText"),
            ("path", "extname", "extension"),
            ("env", "cwd", "currentDir"),
            ("time", "now", "nowUnixMs"),
            ("json", "stringify", "minify"),
            ("regex", "replace", "replaceAll"),
            ("url", "encodeURIComponent", "encode"),
            ("compress", "decompress", "gunzip"),
            ("process", "exec", "run"),
            ("sync", "increment", "add"),
            ("csv", "parseWithHeader", "parseRecords"),
            ("yaml", "load", "parse"),
            ("toml", "encode", "stringify"),
        ] {
            let source = format!(
                "import {{ {name} }} from \"blasto:{module}\";\nfunction main(): void {{}}"
            );
            let error = project(&source, "").unwrap_err();
            let problem = format!("does not export `{name}`. Use `{better}`");
            assert!(error.message().contains(&problem), "{}", error.message());
        }
    }

    #[test]
    fn crypto_calls_name_a_key_only_when_they_need_one() {
        let none = "BlastoCryptoOptions::default()";
        let key = "BlastoCryptoOptions { key_env: Some(\"CAFE_KEY\"), ..";
        for (call, function, options) in [
            ("sha256(text,)", "sha256", none),
            ("hashPassword(text)", "hash_password", none),
            ("verifyPassword(text, text)", "verify_password", none),
            ("randomBytes(16)", "random_bytes(16, ", none),
            (
                "randomBytes(count)",
                "random_bytes(v_count.blasto_read(), ",
                none,
            ),
            ("randomUuid()", "random_uuid(", none),
            (
                "hmacSha256(text, { keyEnv: \"CAFE_KEY\" })",
                "hmac_sha256(",
                key,
            ),
            (
                "verifyHmacSha256(text, text, { keyEnv: 'CAFE_KEY', },)",
                "verify_hmac_sha256(",
                key,
            ),
            ("encrypt(text, { keyEnv: \"CAFE_KEY\" })", "encrypt(", key),
            ("decrypt(text, { keyEnv: \"CAFE_KEY\" })", "decrypt(", key),
        ] {
            let rust = crypto(call).unwrap().rust;
            let start = format!("\"blasto:crypto\", blasto_crypto_{function}");
            assert!(rust.contains(&start), "{call}");
            assert!(rust.contains(options), "{call}");
        }
    }

    #[test]
    fn crypto_mistakes_stop_at_compile_time() {
        for (call, problem) in [
            ("sha256()", "use `sha256(text)` from `blasto:crypto`"),
            ("randomBytes()", "use `randomBytes(count)`"),
            ("randomUuid(text)", "use `randomUuid()`"),
            ("randomUuid(,)", "use `randomUuid()`"),
            ("encrypt(text)", "use `encrypt(plaintext, { keyEnv: "),
            ("encrypt(text,)", "use `encrypt(plaintext, { keyEnv: "),
            ("decrypt(text, {})", "use `decrypt(encrypted, { keyEnv: "),
            (
                "verifyHmacSha256(text, { keyEnv: \"CAFE_KEY\" })",
                "use `verifyHmacSha256(text, macHex, { keyEnv: ",
            ),
            (
                "sha256(text, { keyEnv: \"CAFE_KEY\" })",
                "use `keyEnv` only with `hmacSha256`, `verifyHmacSha256`, `encrypt`, `decrypt`",
            ),
            (
                "encrypt(text, { keyEnv: text })",
                "write the name of an environment variable",
            ),
        ] {
            let error = crypto(call).unwrap_err();
            assert_eq!(error.line(), Some(2), "{call}");
            assert!(error.message().contains(problem), "{}", error.message());
        }
    }

    #[test]
    fn a_pasted_key_is_rejected_and_never_repeated() {
        let hex = "ABCDEF0123456789".repeat(4);
        for options in [
            "\"sample-Key-123\"".to_owned(),
            "{ key: \"sample-Key-123\" }".to_owned(),
            "{ keyEnv: \"sample-Key-123\" }".to_owned(),
            "{ keyEnv: \"CAFE_KEY\" + \"sample-Key-123\" }".to_owned(),
            "{ keyEnv: `sample-Key-123` }".to_owned(),
            format!("{{ keyEnv: \"{hex}\" }}"),
        ] {
            for name in ["encrypt", "decrypt", "hmacSha256"] {
                let error = crypto(&format!("{name}(text, {options})")).unwrap_err();
                assert_eq!(error.line(), Some(2), "{options}");
                let message = error.message();
                assert!(message.contains("keyEnv") || message.contains("environment variable"));
                assert!(!message.contains("sample-Key"), "{message}");
                assert!(!message.contains(&hex), "{message}");
            }
        }
    }

    #[test]
    fn a_library_callback_needs_an_arrow() {
        let list = "const pages: string[] = [url];";
        let named = body(&format!("{list} const all: string[] = pages.map(get);")).unwrap_err();
        assert!(named.message().contains("in an arrow"));
        let arrow = format!("{list} const all: string[] = pages.map(page => get(page));");
        assert!(body(&arrow).unwrap().stdlib.is_some());
    }
}
