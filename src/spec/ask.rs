//! Answer a question about an app from its spec files. This stays offline.
use super::data::{require, Result};
use serde::de::IgnoredAny;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub(super) const USAGE: &str =
    "blasto spec ask [FOLDER | FILE ...] QUESTION [--question TEXT] [--language NAME] [--json]";
pub(super) const HELP: &str = "\
Ask a question about an app from its specs. This stays on your computer.

  blasto spec ask spec How many seats are left at the start?
  blasto spec ask spec/room.blastospec --question \"How many seats are left?\"
  blasto spec ask spec/signup.blastospec How many ways can someone sign up? --json
  blasto spec ask spec --language es ¿Cuántas formas hay de registrarse?

Without a path it reads the spec folder here. A folder means every .blastospec
file directly inside it. Files ending in .json still work. If a folder has both
cart.blastospec and cart.json, only cart.blastospec is used.
The question can be the remaining words, or --question. --json prints the
answer, the matching items and any count. --language (or --lang) takes a name
or code, such as Spanish or es. The default is English. Spanish answers use
formal usted.
The command reads the specs, finds matching rules, sign-in methods, routes and
examples, and writes an answer from those items only. It never calls a model
and never needs a network or an API key. Review the answer against the specs.
Exit 0 means an answer was written, including when nothing matched. Exit 1
means the question could not be read.";

pub(super) const LIMIT: usize = 512 * 1024;
const KEEP: usize = 12;

#[derive(Default)]
struct Request<'a> {
    paths: Vec<&'a str>,
    words: Vec<&'a str>,
    question: Option<&'a str>,
    language: Option<&'a str>,
    json: bool,
}

#[derive(Clone, Debug)]
struct Item {
    file: String,
    path: String,
    kind: String,
    id: String,
    module: String,
    text: String,
}

#[derive(Clone, Debug)]
struct Hit {
    item: Item,
    score: u32,
}

fn arguments(args: &[String]) -> Result<Request<'_>> {
    let usage = || format!("Usage: {USAGE}");
    let mut request = Request::default();
    let mut args = args.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .filter(|v| !v.trim().is_empty() && !v.starts_with('-'))
                .ok_or_else(|| format!("{arg} needs a value. {}", usage()))
        };
        match arg {
            "--json" if !request.json => request.json = true,
            "--question" if request.question.is_none() => request.question = Some(value()?),
            "--language" | "--lang" if request.language.is_none() => {
                let name = value()?;
                require(
                    name.chars().count() <= 40 && !name.chars().any(char::is_control),
                    "Give --language a short name or code, such as Spanish or es.",
                )?;
                request.language = Some(name);
            }
            _ if arg.is_empty() || arg.starts_with('-') => return Err(usage()),
            _ if looks_like_path(arg) && request.words.is_empty() && request.question.is_none() => {
                request.paths.push(arg);
            }
            _ => request.words.push(arg),
        }
    }
    require(
        request.question.is_none() || request.words.is_empty(),
        format!(
            "Give the question once, as words or with --question. {}",
            usage()
        ),
    )?;
    let question = request
        .question
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            let joined = request.words.join(" ");
            let trimmed = joined.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        });
    require(question.is_some(), format!("Ask a question. {}", usage()))?;
    Ok(request)
}

pub(super) fn looks_like_path(arg: &str) -> bool {
    let path = Path::new(arg);
    path.exists()
        || arg.ends_with(".blastospec")
        || arg.ends_with(".json")
        || arg.contains('/')
        || arg.contains('\\')
}

fn question_text(request: &Request<'_>) -> String {
    request
        .question
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| request.words.join(" "))
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
}

pub(super) fn spec_files(paths: &[&str], example: &str) -> Result<Vec<PathBuf>> {
    if paths.is_empty() {
        require(
            Path::new("spec").is_dir(),
            format!("There is no spec folder here. Name a folder or files, such as blasto spec {example}"),
        )?;
        return spec_files(&["spec"], example);
    }
    let mut files = Vec::new();
    for path in paths {
        let info = fs::metadata(path).map_err(|e| format!("Cannot open {path}: {e}"))?;
        if !info.is_dir() {
            require(info.is_file(), format!("{path} is not a regular file."))?;
            files.push(PathBuf::from(path));
            continue;
        }
        let unreadable = |e| format!("Cannot read the folder {path}: {e}");
        let mut found = Vec::new();
        for entry in fs::read_dir(path).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            let regular = entry.file_type().map_err(unreadable)?.is_file();
            let file = entry.path();
            if regular && (has_extension(&file, "blastospec") || has_extension(&file, "json")) {
                found.push(file);
            }
        }
        require(
            !found.is_empty(),
            format!("There are no .blastospec or .json spec files directly inside {path}."),
        )?;
        let renamed: Vec<_> = found
            .iter()
            .filter(|file| has_extension(file, "blastospec"))
            .map(|file| file.with_extension(""))
            .collect();
        found.retain(|file| {
            has_extension(file, "blastospec") || !renamed.contains(&file.with_extension(""))
        });
        found.sort();
        files.append(&mut found);
    }
    Ok(files)
}

pub(super) fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub(super) fn read_specs(files: &[PathBuf]) -> Result<Vec<(String, Value)>> {
    let mut total = 0usize;
    let mut specs = Vec::new();
    for path in files {
        let mut text = String::new();
        File::open(path)
            .and_then(|file| file.take(LIMIT as u64 + 1).read_to_string(&mut text))
            .map_err(|e| format!("Cannot read {} as UTF-8 text: {e}", path.display()))?;
        total += text.len();
        require(
            total <= LIMIT,
            "The specs are larger than 512 KiB together. Name fewer files.",
        )?;
        serde_json::from_str::<IgnoredAny>(&text)
            .map_err(|e| format!("{} is not valid JSON: {e}", path.display()))?;
        let value = serde_json::from_str(&text)
            .map_err(|e| format!("{} is not valid JSON: {e}", path.display()))?;
        specs.push((name(path), value));
    }
    Ok(specs)
}

fn module_name(file: &str, spec: &Value) -> String {
    spec["service"]
        .as_str()
        .or_else(|| spec["operation"].as_str())
        .unwrap_or(file)
        .to_owned()
}

fn kind_for(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.contains("invariant") {
        "invariant"
    } else if lower.contains("endpoint") || lower.contains("route") {
        "endpoint"
    } else if lower.contains("example") {
        "example"
    } else if lower.contains("auth")
        || lower.contains("sso")
        || lower.contains("provider")
        || lower.contains("mechanism")
        || lower.contains("mfa")
        || lower.contains("signup")
        || lower.contains("sign-up")
    {
        "auth"
    } else if lower.contains("capabilit") {
        "capability"
    } else if lower.contains("feature") || lower.contains("module") {
        "feature"
    } else if lower.contains("entit") {
        "entity"
    } else if lower.contains("state") {
        "state"
    } else if lower.contains("purpose") {
        "purpose"
    } else if lower.contains("architecture") {
        "architecture"
    } else {
        "field"
    }
}

pub(super) fn flatten(value: &Value, out: &mut String) {
    match value {
        Value::String(text) => {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(text);
        }
        Value::Number(number) => {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&number.to_string());
        }
        Value::Bool(flag) => {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(if *flag { "true" } else { "false" });
        }
        Value::Array(items) => {
            for item in items {
                flatten(item, out);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(key);
                flatten(item, out);
            }
        }
        Value::Null => {}
    }
}

fn item_id(path: &str, value: &Value) -> String {
    value["id"]
        .as_str()
        .or_else(|| value["name"].as_str())
        .or_else(|| value["service"].as_str())
        .map(str::to_owned)
        .or_else(|| {
            let method = value["method"].as_str()?;
            let route = value["path"].as_str()?;
            Some(format!("{method} {route}"))
        })
        .unwrap_or_else(|| path.to_owned())
}

fn walk(file: &str, module: &str, path: &str, value: &Value, items: &mut Vec<Item>) {
    match value {
        Value::Object(map) => {
            let mut text = String::new();
            flatten(value, &mut text);
            if !path.is_empty() && !text.trim().is_empty() {
                items.push(Item {
                    file: file.to_owned(),
                    path: path.to_owned(),
                    kind: kind_for(path).to_owned(),
                    id: item_id(path, value),
                    module: module.to_owned(),
                    text,
                });
            }
            for (key, child) in map {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                walk(file, module, &child_path, child, items);
            }
        }
        Value::Array(list) => {
            for (index, child) in list.iter().enumerate() {
                walk(file, module, &format!("{path}[{index}]"), child, items);
            }
        }
        Value::String(text) if !text.trim().is_empty() => items.push(Item {
            file: file.to_owned(),
            path: path.to_owned(),
            kind: kind_for(path).to_owned(),
            id: path.to_owned(),
            module: module.to_owned(),
            text: text.clone(),
        }),
        Value::Number(_) | Value::Bool(_) => {
            let mut text = String::new();
            flatten(value, &mut text);
            items.push(Item {
                file: file.to_owned(),
                path: path.to_owned(),
                kind: kind_for(path).to_owned(),
                id: path.to_owned(),
                module: module.to_owned(),
                text,
            });
        }
        _ => {}
    }
}

fn collect(specs: &[(String, Value)]) -> Vec<Item> {
    let mut items = Vec::new();
    for (file, spec) in specs {
        let module = module_name(file, spec);
        walk(file, &module, "", spec, &mut items);
    }
    items
}

fn fold(text: &str) -> String {
    text.to_lowercase()
        .replace("sign-up", "signup")
        .replace("sign up", "signup")
        .replace("log in", "login")
        .replace("log-in", "login")
        .replace("e-mail", "email")
}

fn tokens(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| token.len() > 1)
        .map(canon)
        .filter(|token| !stop(token))
        .map(str::to_owned)
        .collect()
}

fn stop(token: &str) -> bool {
    matches!(
        token,
        "the"
            | "and"
            | "for"
            | "are"
            | "was"
            | "how"
            | "many"
            | "what"
            | "does"
            | "this"
            | "that"
            | "with"
            | "from"
            | "into"
            | "about"
            | "there"
            | "their"
            | "have"
            | "has"
            | "can"
            | "you"
            | "your"
            | "app"
            | "please"
            | "tell"
            | "show"
            | "list"
            | "different"
            | "ways"
            | "way"
            | "terms"
            | "someone"
            | "people"
            | "did"
            | "who"
            | "why"
            | "when"
            | "where"
            | "which"
            | "will"
            | "una"
            | "uno"
            | "los"
            | "las"
            | "del"
            | "por"
            | "para"
            | "como"
            | "qué"
            | "que"
            | "hay"
            | "cuántas"
            | "cuantas"
            | "cuántos"
            | "cuantos"
            | "formas"
            | "forma"
    )
}

fn canon(token: &str) -> &str {
    match token {
        "signup" | "sign" | "register" | "registration" | "onboarding" | "registrar"
        | "registro" | "registrarse" | "alta" => "signup",
        "sso" | "oauth" | "oidc" | "saml" | "entra" | "federated" | "social" => "sso",
        "password" | "passwd" | "passwords" | "contraseña" | "contrasena" | "username"
        | "usuario" => "password",
        "email" | "mail" | "correo" => "email",
        "passkey" | "passkeys" | "webauthn" => "passkey",
        "google" => "google",
        "microsoft" | "azure" => "microsoft",
        "apple" => "apple",
        "facebook" | "meta" => "facebook",
        "github" => "github",
        "login" | "signin" | "auth" | "authentication" | "sesión" | "sesion" => "login",
        "seat" | "seats" | "asiento" | "asientos" => "seat",
        "book" | "booking" | "bookings" | "reserva" => "booking",
        other => other,
    }
}

fn asks_for_item_count(question: &str) -> bool {
    let folded = fold(question);
    [
        "way",
        "ways",
        "method",
        "methods",
        "rule",
        "rules",
        "example",
        "examples",
        "route",
        "routes",
        "endpoint",
        "endpoints",
        "provider",
        "providers",
        "forma",
        "formas",
        "regla",
        "reglas",
    ]
    .iter()
    .any(|word| folded.contains(word))
}

fn wants_count(question: &str) -> bool {
    let folded = fold(question);
    folded.contains("how many")
        || folded.contains("cuánt")
        || folded.contains("cuant")
        || folded.contains("count")
        || folded.contains("número")
        || folded.contains("numero")
}

fn about_signup(question: &str) -> bool {
    let tokens = tokens(question);
    tokens.iter().any(|token| {
        matches!(
            token.as_str(),
            "signup"
                | "sso"
                | "password"
                | "login"
                | "email"
                | "passkey"
                | "google"
                | "microsoft"
                | "apple"
                | "facebook"
                | "github"
        )
    })
}

fn score_item(item: &Item, query: &[String], signup: bool) -> u32 {
    let mut hay = tokens(&format!(
        "{} {} {} {} {}",
        item.kind, item.id, item.path, item.module, item.text
    ));
    hay.sort();
    hay.dedup();
    let mut score = 0u32;
    for token in query {
        if hay.iter().any(|found| found == token) {
            score += 10;
        } else if token.len() >= 4 && item.text.to_lowercase().contains(token) {
            score += 4;
        }
    }
    if signup && (item.kind == "auth" || about_signup(&item.text) || about_signup(&item.path)) {
        score += 8;
    }
    if query.iter().any(|token| token == "seat") && item.text.to_lowercase().contains("seat") {
        score += 6;
    }
    score
}

fn rank(items: &[Item], question: &str) -> Vec<Hit> {
    let query = tokens(question);
    let signup = about_signup(question);
    let mut hits: Vec<_> = items
        .iter()
        .filter_map(|item| {
            let score = score_item(item, &query, signup);
            (score > 0).then(|| Hit {
                item: item.clone(),
                score,
            })
        })
        .collect();
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.item.file.cmp(&b.item.file))
            .then(a.item.path.cmp(&b.item.path))
    });
    hits.dedup_by(|a, b| a.item.file == b.item.file && a.item.path == b.item.path);
    prune(hits)
}

fn prune(hits: Vec<Hit>) -> Vec<Hit> {
    hits.iter()
        .filter(|hit| {
            !hits.iter().any(|other| {
                other.item.file == hit.item.file
                    && other.score >= hit.score
                    && other.item.path != hit.item.path
                    && (other.item.path.starts_with(&format!("{}.", hit.item.path))
                        || other.item.path.starts_with(&format!("{}[", hit.item.path)))
            })
        })
        .cloned()
        .collect()
}

const METHODS: &[(&str, &str, &[&str])] = &[
    (
        "password",
        "password",
        &["password", "username", "contraseña", "contrasena"],
    ),
    ("email", "password", &["email", "correo"]),
    ("passkey", "passkey", &["passkey", "webauthn"]),
    ("google", "sso", &["google"]),
    ("microsoft", "sso", &["microsoft", "entra", "azure"]),
    ("apple", "sso", &["apple"]),
    ("facebook", "sso", &["facebook"]),
    ("github", "sso", &["github"]),
    ("gitlab", "sso", &["gitlab"]),
    ("bitbucket", "sso", &["bitbucket"]),
    ("linkedin", "sso", &["linkedin"]),
    ("slack", "sso", &["slack"]),
    ("discord", "sso", &["discord"]),
    ("x", "sso", &["twitter"]),
    ("instagram", "sso", &["instagram"]),
    ("tiktok", "sso", &["tiktok"]),
    ("oidc", "sso", &["oidc"]),
    ("saml", "sso", &["saml"]),
];

fn method_hits(items: &[Item], hits: &[Hit], signup: bool) -> Vec<(String, String, String)> {
    let source: Vec<&Item> = if signup {
        items
            .iter()
            .filter(|item| {
                item.kind == "auth"
                    || about_signup(&item.text)
                    || about_signup(&item.path)
                    || item.path.contains("provider")
                    || item.path.contains("mechanism")
            })
            .collect()
    } else {
        hits.iter().map(|hit| &hit.item).collect()
    };
    let mut found = BTreeMap::new();
    for item in source {
        let folded = fold(&format!("{} {} {}", item.id, item.path, item.text));
        for (name, kind, aliases) in METHODS {
            if aliases.iter().any(|alias| folded.contains(alias))
                || (*name == "x" && (folded.contains(" x ") || folded.contains("\"x\"")))
            {
                found
                    .entry((*name).to_owned())
                    .or_insert(((*kind).to_owned(), format!("{} {}", item.file, item.path)));
            }
        }
        if item.path.contains("mechanism") || item.path.contains("provider") {
            let label = item.text.trim();
            if !label.is_empty() && label.len() < 80 {
                found.entry(label.to_owned()).or_insert((
                    if fold(label).contains("password") || fold(label).contains("email") {
                        "password".into()
                    } else {
                        "sso".into()
                    },
                    format!("{} {}", item.file, item.path),
                ));
            }
        }
    }
    // Prefer the short method names when a longer mechanism string repeats them.
    let keys: Vec<_> = found.keys().cloned().collect();
    for key in keys {
        let folded = fold(&key);
        if METHODS.iter().any(|(name, _, aliases)| {
            key != *name
                && (folded.contains(name) || aliases.iter().any(|alias| folded.contains(alias)))
        }) {
            found.remove(&key);
        }
    }
    if found.contains_key("password") {
        found.remove("email");
    }
    found
        .into_iter()
        .map(|(name, (kind, source))| (name, kind, source))
        .collect()
}

pub(super) fn spanish(language: Option<&str>) -> bool {
    matches!(
        language.map(fold).as_deref(),
        Some("es" | "spa" | "spanish" | "español" | "espanol")
    )
}

fn cite(item: &Item) -> String {
    if item.path.is_empty() {
        format!("{} ({})", item.file, item.module)
    } else {
        format!("{} {} ({})", item.file, item.path, item.module)
    }
}

fn answer(
    question: &str,
    hits: &[Hit],
    methods: &[(String, String, String)],
    spanish: bool,
) -> (String, Option<usize>, &'static str) {
    if hits.is_empty() && methods.is_empty() {
        let text = if spanish {
            "Las especificaciones no mencionan eso. Pruebe una pregunta más corta o use blasto spec describe para un resumen.".to_owned()
        } else {
            "The specs do not mention that. Try a shorter question, or use blasto spec describe for an overview.".to_owned()
        };
        return (text, None, "no-match");
    }
    let count_question = wants_count(question);
    let signup = about_signup(question);
    let mut lines = Vec::new();
    let count = if count_question && signup && !methods.is_empty() {
        Some(methods.len())
    } else if count_question && asks_for_item_count(question) {
        Some(distinct_count(hits))
    } else {
        None
    };
    if let Some(count) = count {
        if spanish {
            if signup && !methods.is_empty() {
                lines.push(format!(
                    "Hay {count} formas distintas de registrarse o iniciar sesión, según las especificaciones."
                ));
            } else {
                lines.push(format!(
                    "Las especificaciones mencionan {count} elementos distintos para esta pregunta."
                ));
            }
        } else if signup && !methods.is_empty() {
            lines.push(format!(
                "There are {count} different ways to sign up or sign in, according to the specs."
            ));
        } else {
            lines.push(format!(
                "The specs mention {count} distinct items for this question."
            ));
        }
    } else if spanish {
        lines.push("Esto es lo que dicen las especificaciones.".to_owned());
    } else {
        lines.push("This is what the specs say.".to_owned());
    }
    if signup && !methods.is_empty() {
        let sso: Vec<_> = methods
            .iter()
            .filter(|(_, kind, _)| kind == "sso")
            .map(|(name, _, _)| name.as_str())
            .collect();
        let password: Vec<_> = methods
            .iter()
            .filter(|(_, kind, _)| kind != "sso")
            .map(|(name, _, _)| name.as_str())
            .collect();
        if spanish {
            if !password.is_empty() {
                lines.push(format!(
                    "Usuario y contraseña u otros métodos locales: {}.",
                    password.join(", ")
                ));
            }
            if !sso.is_empty() {
                lines.push(format!("Inicio de sesión único (SSO): {}.", sso.join(", ")));
            }
        } else {
            if !password.is_empty() {
                lines.push(format!(
                    "Username and password or other local methods: {}.",
                    password.join(", ")
                ));
            }
            if !sso.is_empty() {
                lines.push(format!("Single sign-on (SSO): {}.", sso.join(", ")));
            }
        }
        for (name, kind, source) in methods {
            if spanish {
                lines.push(format!("- {name} ({kind}), según {source}."));
            } else {
                lines.push(format!("- {name} ({kind}), from {source}."));
            }
        }
    }
    let shown = hits.iter().take(KEEP);
    if spanish {
        lines.push("Fragmentos que coinciden:".to_owned());
    } else {
        lines.push("Matching spec items:".to_owned());
    }
    for hit in shown {
        let snippet: String = hit.item.text.chars().take(220).collect();
        lines.push(format!("- {}: {snippet}", cite(&hit.item)));
    }
    (lines.join("\n"), count, "answered")
}

fn distinct_count(hits: &[Hit]) -> usize {
    let mut ids = BTreeSet::new();
    for hit in hits {
        ids.insert(format!(
            "{}:{}:{}",
            hit.item.file, hit.item.kind, hit.item.id
        ));
    }
    ids.len()
}

fn report(
    question: &str,
    language: &str,
    hits: &[Hit],
    methods: &[(String, String, String)],
    text: &str,
    count: Option<usize>,
    state: &str,
) -> Value {
    json!({
        "state": state,
        "question": question,
        "language": language,
        "answer": text,
        "count": count,
        "methods": methods.iter().map(|(name, kind, source)| json!({
            "name": name,
            "kind": kind,
            "source": source
        })).collect::<Vec<_>>(),
        "matches": hits.iter().take(KEEP).map(|hit| json!({
            "file": hit.item.file,
            "path": hit.item.path,
            "kind": hit.item.kind,
            "id": hit.item.id,
            "module": hit.item.module,
            "text": hit.item.text,
            "score": hit.score
        })).collect::<Vec<_>>()
    })
}

fn run(args: &[String]) -> Result<()> {
    let request = arguments(args)?;
    let question = question_text(&request);
    let files = spec_files(&request.paths, "ask my-specs What does this app do?")?;
    let specs = read_specs(&files)?;
    let items = collect(&specs);
    let hits = rank(&items, &question);
    let methods = if about_signup(&question) {
        method_hits(&items, &hits, true)
    } else {
        Vec::new()
    };
    let spanish = spanish(request.language);
    let language = if spanish { "es" } else { "en" };
    let (text, count, state) = answer(&question, &hits, &methods, spanish);
    if request.json {
        println!(
            "{}",
            report(&question, language, &hits, &methods, &text, count, state)
        );
    } else {
        println!("{text}");
    }
    Ok(())
}

pub(super) fn execute(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("Usage: {USAGE}\n\n{HELP}");
        return ExitCode::SUCCESS;
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("blasto: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signup_spec() -> Value {
        json!({
            "version": 5,
            "kind": "service",
            "service": "clean-app",
            "purpose": "Let a person create an account and book a cleaning.",
            "invariants": [
                {"id": "signup-password", "rule": "A person can register with email and a password.", "severity": "must"},
                {"id": "signup-google", "rule": "A new account can sign up with Google SSO.", "severity": "must"},
                {"id": "signup-apple", "rule": "A new account can sign up with Apple.", "severity": "must"},
                {"id": "signup-microsoft", "rule": "A new account can sign up with Microsoft Entra.", "severity": "must"}
            ],
            "architecture": {
                "auth": {
                    "mechanisms": [
                        "Email and password",
                        "Google SSO",
                        "Apple SSO",
                        "Microsoft SSO"
                    ]
                }
            }
        })
    }

    #[test]
    fn synonyms_find_signup_methods_and_count_them() {
        let items = collect(&[("signup.blastospec".into(), signup_spec())]);
        let question =
            "How many different ways are there to sign up in terms of SSO and username password?";
        let hits = rank(&items, question);
        assert!(!hits.is_empty());
        let methods = method_hits(&items, &hits, true);
        let names: Vec<_> = methods.iter().map(|(name, _, _)| name.as_str()).collect();
        assert!(names.contains(&"password"), "{names:?}");
        assert!(names.contains(&"google"), "{names:?}");
        assert!(names.contains(&"apple"), "{names:?}");
        assert!(names.contains(&"microsoft"), "{names:?}");
        let (text, count, state) = answer(question, &hits, &methods, false);
        assert_eq!(state, "answered");
        assert_eq!(count, Some(methods.len()));
        assert!(text.contains("different ways"), "{text}");
        assert!(text.contains("google"), "{text}");
        let seats = collect(&[(
            "room.blastospec".into(),
            json!({
                "purpose": "Show how many seats are left in a five-seat class.",
                "examples": [{"id": "start", "rule": "Before anyone signs up, all five seats are available."}]
            }),
        )]);
        let seat_hits = rank(&seats, "How many seats are left before anyone signs up?");
        let (seat_text, seat_count, _) = answer(
            "How many seats are left before anyone signs up?",
            &seat_hits,
            &[],
            false,
        );
        assert_eq!(seat_count, None);
        assert!(seat_text.contains("five seats"), "{seat_text}");
        assert!(!seat_text.contains("distinct items"), "{seat_text}");
    }

    #[test]
    fn register_matches_signup_and_unknown_questions_do_not() {
        let items = collect(&[("signup.blastospec".into(), signup_spec())]);
        assert!(!rank(&items, "How can someone register?").is_empty());
        let hits = rank(&items, "What is the weather on Mars?");
        let (text, _, state) = answer("What is the weather on Mars?", &hits, &[], false);
        assert_eq!(state, "no-match");
        assert!(text.contains("do not mention"), "{text}");
    }

    #[test]
    fn spanish_answers_use_formal_wording() {
        let items = collect(&[("signup.blastospec".into(), signup_spec())]);
        let hits = rank(&items, "¿Cuántas formas hay de registrarse?");
        let methods = method_hits(&items, &hits, true);
        let (text, _, _) = answer("¿Cuántas formas hay de registrarse?", &hits, &methods, true);
        assert!(text.contains("Hay"), "{text}");
        assert!(!text.to_lowercase().contains("tú"), "{text}");
    }
}
