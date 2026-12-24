#![forbid(unsafe_code)]
mod backend;
mod browser;
mod builtins;
mod connect;
mod d1;
mod diff;
mod documentation;
mod draft;
mod error_help;
mod explore;
mod fix;
mod frontend;
mod generation;
mod hidden;
mod hotfix;
mod import;
mod import_expr;
mod import_php;
mod import_stmt;
mod interop;
mod isolate;
mod json;
mod lsp;
mod modules;
mod packages;
mod project_map;
mod propose;
mod replay;
mod save;
mod spec;
mod stdlib;
mod suggest;
mod template;
mod template_tag;
mod testing;
// The CLI shares server option checks. The rest runs inside generated servers.
#[allow(dead_code)]
mod watch;
mod web;
mod worker;

use backend::{compile, Emit, Scratch};
use error_help::Hint;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const HELLO: &str = include_str!("../examples/hello.blasto");
// Keep current guides separate from frozen prompts in historical benchmark studies.
const AGENT_GUIDE: &str = include_str!("agent/short.txt");
const EXAMPLE_GUIDE: &str = include_str!("agent/cards.txt");
const TEXT_GUIDE: &str = include_str!("agent/text.txt");
const READING_GUIDE: &str = include_str!("agent/reading.txt");
const SOURCE_EXPECTED: &str = "expected a .blasto source file";
const VERSION: &str = concat!("blasto ", env!("CARGO_PKG_VERSION"));
pub(crate) const HELP: &str = "\
Blasto compiler

Usage:
  blasto <file.blasto> [--release] [-- args...]   Compile and run an entry file
    Source preview: import named exports from local .blasto files.
    Source preview: import a package with \"pkg:owner/repo@version\".
    Source preview: import a Rust crate with \"rust:name@version\" or write rust { ... }.
    Add --link-rust-dylib <file> to link a prebuilt Rust library.
    Add --pkg-cache <dir> to store packages, or --pkg-offline to use only the cache.
  blasto diff <before.blasto> <after.blasto> [--only-body name] [--json]
  blasto new <directory> [--template <name>]  Create a project with src/main.blasto
  blasto new --list-templates              List starter names
  blasto connect github                   Sign in with GitHub CLI in your browser
  blasto connect ai <provider> <model>    Save a model name without calling it
  blasto d1 <migrate|push|pull> ... --local  Store JSON with Wrangler. See blasto d1 --help
  blasto alerts --service name --handler name --revision COMMIT --queue DIR [--listen 4318 | --stdin]
  blasto doctor                            Check the native compiler and linker
  blasto doctor --target=cloudflare-workers <file.blasto> [--json]
  blasto import php <file.php> [--list | --function name] [--json]
    List PHP functions or translate typed calculations without running PHP.
  blasto lsp                               Start the editor language server on standard input and output
  blasto check [file] [--json]             Parse and type-check
  Source preview: @GET routes are public. Repeat --expect-get /path for each
    expected path with check, serve, Worker doctor or a server, CGI or Worker build.
  blasto spec check <spec.json> [--json]   Validate rules offline. See blasto spec --help
  blasto spec describe [folder | file...] [--language name] [--out file] [--ai [claude|codex|saved]]
    Describe the app offline by default. Only --ai sends the specs to an AI.
  blasto spec ask [folder | file...] question [--question text] [--language name] [--json]
    Ask a question about the app from its specs. Works offline and never calls a model.
  blasto check [file] --json --suggest [--save-as new.blasto]
    Show possible edits. Optionally save a type-checked copy without running it.
  blasto map [directory] [--save | --check]
    Save blasto-map.json for agents that read files, or check that it is current.
  blasto map [directory] [--find name [--file path] [--source] [--notes]] [--json]
    Look up functions and interfaces offline. Only --source shows the selected code.
  blasto doc [file] [--json]               Show interfaces, signatures and /// comments as Markdown or JSON
  blasto doc --agent [--json]              Print the short Blasto guide for coding agents offline
  blasto doc --agent=examples [--json]     Print four short programs for coding agents
  blasto doc --agent=text [--json]         Show examples for working with text
  blasto doc --agent=read [--json]         Show how to predict printed lines from named inputs
  blasto doc --read-prompt <file.blasto> --json [-- args...]
    Print the reading guide, full source and named inputs locally. No model call.
  blasto doc --builtins [--json]           List library functions and examples offline
  blasto doc --stdlib [--json]             List blasto:* modules, signatures and targets
  blasto doc --cli [--json]                List compiler commands and flags
  blasto doc --errors [--json]             List JSON error codes
  blasto doc --reference [--json]          Print builtins, stdlib, CLI and errors together
  blasto doc [file] --affected name [--json]  Find callers, routes and tests that may use a function
  blasto doc [file] --openapi              Describe @GET routes in OpenAPI 3.1 JSON
  blasto test [file] [--coverage] [--json] [--release] [--target wasm32-wasip1] [--doc | --isolate | --extra-tests file.tests]
  blasto explore <file> --function name [--against other.blasto] [--max N] [--expect 'call === value' [--save-as file.tests]] [--json]
  blasto suggest-tests <file> --function name [--configured | --reply file.json | --model name] [--json]
  blasto fix [file] [--function name] (--configured | --model name | --reply file.json) [--hidden-tests file] [--apply | --isolate | --pr] [--json]
  blasto fix [file] [--function name] --configured --hidden-tests file --auto-pr OWNER/REPO
  blasto generate [file] --function name [--configured | --reply file.json | --model name] [--hidden-tests file] [--isolate] [--json]
  blasto propose <file.blasto> --function name --request report.json --model name [--provider ollama|openai] [--port N] [--json]
  blasto replay [file] --function name [--reply file.json] [--json] [--offline] [--isolate]
  blasto serve [file] [--port 3000] [--threads N] [--watch-ms 500] [--release]  Serve @GET routes on 127.0.0.1
  blasto serve [file] --live-hotfix --function name --reply file.json --hidden-tests file [--port 3000] [--watch-ms 500] [--release]
    Local trial only. Review a saved fix in your terminal. Type approve, promote or rollback.
  blasto run [file] [--release] [--save-as new-file] [-- args...]
  blasto build [file] [--release] [-o path] [--emit=bin|asm|rust|server|cgi|worker] [--target triple]
  blasto build [file] --emit=browser --function name [--public-get] [--release] [-o directory]
    Call one pure helper from JavaScript with blasto.mjs and program.wasm.
  blasto --licenses                       Show compiler and third-party licenses
  blasto --version

With exports, select an exported function. Without exports, --public-get
selects a self-contained @GET handler in a file without interfaces.
Export only public helpers and interfaces. Keep private code on the server.
CGI builds handle one request via @GET or a main program using blasto:cgi.
Server builds use Cargo or the offline SDK. Run the server with --port <number>.
Source preview: native servers accept --threads N (1 to 64). The default is 1.
Use 2 or more to run handlers in parallel. Live hotfix trials require 1.
Alerts use Node.js 22+ on Linux/macOS. Loopback HTTP needs BLASTO_ALERT_TOKEN.
--watch-ms reports local handler panics, repeated 500s and slow replies on stderr.
Worker builds create a new directory with a local Wrangler config and a WASI module.
Tests skip main. Use --coverage to see which helpers ran and which were missed.
Use for (let i = 1; i < 3; i++) to stop before 3 or i <= 3 to include it.
Write test.each(0, 16, price => total(price, 0) === 0); to check prices 0 through 15.
Use test --doc to run only examples like /// test(seats(3, 1) === 4); above a helper.
Explore checks a boolean rule or compares two helpers offline on native and WASI.
It tries inputs from 0 through N (default 5, maximum 15). Run only trusted files.
Replay runs offline and never edits your source.
Propose asks one local model about a reviewed replay report. Verify its JSON reply with replay.
--isolate uses local Docker with the Linux x64 SDK for tests, replay or saved replies.
Use explore --expect to review one example. Add --save-as to keep it in a new .tests file.
Run visible examples with test --extra-tests. They appear in failure reports.
--hidden-tests checks extra examples without sending them to the model.
Suggest-tests shares only the signature. Decide each expected answer yourself.
Fix, generate, explore, suggest-tests, replay and WASI tests use Node.js 22+. Verification needs wasm32-wasip1.
Use blasto connect ai with ollama (local), openai, anthropic or gemini.
Only --configured and spec describe --ai use the saved choice. Hosted models send code
or specs and may cost money. spec ask reads the specs on this computer and never
calls a model.
--model uses local Ollama. Use --provider openai for a local compatible server.
--remote openai|anthropic|gemini with --model sends selected code and examples
to the chosen API once and may incur charges. Set OPENAI_API_KEY, ANTHROPIC_API_KEY
or GEMINI_API_KEY in the environment. Never pass a key on the command line.
Optional --port selects the local model port. Only fix --apply changes your file.
Use fix --pr with --hidden-tests in a terminal to review a GitHub draft PR.
Only --auto-pr skips review before opening a draft for a reproduced crash.
Run at your personal repository root on main with Git and gh. Omit --json.
Default source: src/main.blasto. Outputs: target/blasto/[target/]<debug|release>/.
Native builds require rustc and a linker. Cross-builds need target support.";

fn is_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "blasto")
}

#[derive(Clone, Copy)]
enum Hosted {
    OpenAi,
    Anthropic,
    Gemini,
}

impl Hosted {
    fn parse(name: &str) -> Result<Self, String> {
        match name {
            "openai" => Ok(Self::OpenAi),
            "anthropic" => Ok(Self::Anthropic),
            "gemini" => Ok(Self::Gemini),
            _ => Err("choose openai, anthropic or gemini for a hosted model".into()),
        }
    }

    fn settings(self) -> (&'static str, &'static str) {
        match self {
            Self::OpenAi => ("remote-openai", "OPENAI_API_KEY"),
            Self::Anthropic => ("remote-anthropic", "ANTHROPIC_API_KEY"),
            Self::Gemini => ("remote-gemini", "GEMINI_API_KEY"),
        }
    }
}

#[derive(Default)]
struct Options {
    source: PathBuf,
    output: Option<PathBuf>,
    save_as: Option<PathBuf>,
    target: Option<String>,
    release: bool,
    coverage: bool,
    doc_tests: bool,
    against: Option<PathBuf>,
    explore_max: Option<u8>,
    expectation: Option<String>,
    extra_tests: Option<PathBuf>,
    json: bool,
    openapi: bool,
    agent: Option<&'static str>,
    read_prompt: bool,
    suggest: bool,
    builtins: bool,
    stdlib: bool,
    cli_docs: bool,
    errors: bool,
    reference: bool,
    emit: Emit,
    function: Option<String>,
    public_get: bool,
    expected_get: std::collections::BTreeSet<String>,
    reply: Option<PathBuf>,
    request: Option<PathBuf>,
    hidden_tests: Option<PathBuf>,
    port: Option<u16>,
    threads: Option<usize>,
    watch_ms: Option<u32>,
    program_args: Vec<String>,
    model: Option<String>,
    provider: Option<String>,
    remote: Option<Hosted>,
    apply: bool,
    pr: bool,
    auto_pr: Option<String>,
    isolate: bool,
    live_hotfix: bool,
    rust_dylibs: Vec<PathBuf>,
    pkg_cache: Option<PathBuf>,
    pkg_offline: bool,
}

fn is_test_file(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|ext| ext == "tests")
}

impl Options {
    fn parse(command: &str, mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut opt = Options::default();
        let mut source = None;
        let mut configured = false;
        let mut emit_seen = false;
        while let Some(arg) = args.next() {
            if command == "build" && arg.starts_with("--emit=") {
                if emit_seen {
                    return Err("choose only one --emit format".into());
                }
                emit_seen = true;
            }
            match (command, arg.as_str()) {
                (
                    "check" | "doc" | "test" | "explore" | "replay" | "generate" | "fix"
                    | "suggest-tests" | "propose",
                    "--json",
                ) => opt.json = true,
                ("doctor", "--json") if !opt.json => opt.json = true,
                ("doctor", "--target=cloudflare-workers") if matches!(opt.emit, Emit::Bin) => {
                    opt.emit = Emit::Worker;
                }
                ("check", "--suggest") if !opt.suggest => opt.suggest = true,
                ("doc", "--read-prompt") if !opt.read_prompt => opt.read_prompt = true,
                ("doc", "--") if opt.read_prompt => {
                    opt.program_args.extend(args);
                    break;
                }
                ("doc", "--agent") if opt.agent.is_none() => opt.agent = Some(AGENT_GUIDE),
                ("doc", "--agent=examples") if opt.agent.is_none() => {
                    opt.agent = Some(EXAMPLE_GUIDE)
                }
                ("doc", "--agent=text") if opt.agent.is_none() => opt.agent = Some(TEXT_GUIDE),
                ("doc", "--agent=read") if opt.agent.is_none() => opt.agent = Some(READING_GUIDE),
                ("doc", "--builtins") if !opt.builtins => opt.builtins = true,
                ("doc", "--stdlib") if !opt.stdlib => opt.stdlib = true,
                ("doc", "--cli") if !opt.cli_docs => opt.cli_docs = true,
                ("doc", "--errors") if !opt.errors => opt.errors = true,
                ("doc", "--reference") if !opt.reference => opt.reference = true,
                ("doc", "--openapi") if !opt.openapi => opt.openapi = true,
                ("build" | "run" | "test" | "serve", "--release") => opt.release = true,
                (
                    "build" | "check" | "doc" | "run" | "serve" | "test" | "doctor" | "replay",
                    "--pkg-cache",
                ) if opt.pkg_cache.is_none() => {
                    let path = args
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or("missing folder after --pkg-cache")?;
                    opt.pkg_cache = Some(path.into());
                }
                (
                    "build" | "check" | "doc" | "run" | "serve" | "test" | "doctor" | "replay",
                    "--pkg-offline",
                ) if !opt.pkg_offline => {
                    opt.pkg_offline = true;
                }
                ("build" | "check" | "doc" | "run" | "serve" | "test", "--link-rust-dylib") => {
                    let path = args
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or("missing library file after --link-rust-dylib")?;
                    opt.rust_dylibs.push(path.into());
                }
                ("run", "--") => {
                    opt.program_args.extend(args);
                    break;
                }
                ("serve" | "fix" | "generate" | "suggest-tests" | "propose", "--port")
                    if opt.port.is_none() =>
                {
                    let port = args.next().ok_or("missing port")?;
                    opt.port = Some(
                        port.parse()
                            .map_err(|_| "expected a port from 0 to 65535")?,
                    );
                }
                ("test", "--coverage") if !opt.coverage => opt.coverage = true,
                ("test", "--doc") if !opt.doc_tests => opt.doc_tests = true,
                ("test", "--extra-tests") if opt.extra_tests.is_none() => {
                    let file = args
                        .next()
                        .filter(|v| !v.starts_with('-') && is_test_file(v))
                        .ok_or("--extra-tests needs a .tests file")?;
                    opt.extra_tests = Some(file.into());
                }
                ("explore", "--expect") if opt.expectation.is_none() => {
                    opt.expectation = Some(
                        args.next()
                            .filter(|v| !v.starts_with('-'))
                            .ok_or("--expect needs a comparison like 'seats(0, 1) == 1'")?,
                    );
                }
                ("explore", "--against") if opt.against.is_none() => {
                    opt.against = Some(
                        args.next()
                            .filter(|v| !v.starts_with('-') && is_source(Path::new(v)))
                            .ok_or("--against needs a second .blasto file")?
                            .into(),
                    );
                }
                ("explore", "--max") if opt.explore_max.is_none() => {
                    opt.explore_max = Some(
                        args.next()
                            .filter(|v| v.bytes().all(|b| b.is_ascii_digit()))
                            .and_then(|v| v.parse::<u8>().ok())
                            .filter(|&n| n <= 15)
                            .ok_or("--max must be a whole number from 0 through 15")?,
                    );
                }
                ("test", "--target") if opt.target.is_none() => {
                    if args.next().as_deref() != Some("wasm32-wasip1") {
                        return Err("test supports only the host or --target wasm32-wasip1".into());
                    }
                    opt.target = Some("wasm32-wasip1".into());
                }
                ("serve", "--threads") if opt.threads.is_none() => {
                    opt.threads = Some(watch::threads(
                        &args.next().ok_or("missing --threads value")?,
                    )?);
                }
                ("serve", "--watch-ms") if opt.watch_ms.is_none() => {
                    opt.watch_ms = Some(watch::budget(
                        &args.next().ok_or("missing --watch-ms value")?,
                    )?);
                }
                ("serve", "--live-hotfix") if !opt.live_hotfix => opt.live_hotfix = true,
                ("fix", "--pr") if !opt.pr => opt.pr = true,
                ("fix", "--auto-pr") if opt.auto_pr.is_none() => {
                    opt.auto_pr = Some(
                        args.next()
                            .filter(|s| !s.starts_with('-'))
                            .ok_or("missing OWNER/REPO")?,
                    );
                }
                ("fix", "--apply") if !opt.apply => opt.apply = true,
                ("test" | "fix" | "generate" | "replay", "--isolate") if !opt.isolate => {
                    opt.isolate = true
                }
                ("fix" | "generate" | "serve", "--hidden-tests") if opt.hidden_tests.is_none() => {
                    opt.hidden_tests = Some(
                        args.next()
                            .filter(|v| !v.starts_with("--"))
                            .ok_or("missing hidden test path")?
                            .into(),
                    );
                }
                ("fix" | "generate" | "suggest-tests", "--configured") if !configured => {
                    configured = true
                }
                ("propose", "--request") if opt.request.is_none() => {
                    opt.request = Some(
                        args.next()
                            .filter(|p| !p.is_empty() && !p.starts_with('-'))
                            .ok_or("missing replay report after --request")?
                            .into(),
                    );
                }
                ("fix" | "generate" | "suggest-tests" | "propose", "--model")
                    if opt.model.is_none() =>
                {
                    opt.model = Some(
                        args.next()
                            .filter(|v| !v.starts_with("--"))
                            .ok_or("missing model name")?,
                    );
                }
                ("fix" | "generate" | "suggest-tests", "--remote") if opt.remote.is_none() => {
                    opt.remote = Some(Hosted::parse(&args.next().ok_or("missing provider")?)?);
                }
                ("fix" | "generate" | "suggest-tests" | "propose", "--provider")
                    if opt.provider.is_none() =>
                {
                    let provider = args.next().ok_or("missing provider")?;
                    if !matches!(provider.as_str(), "ollama" | "openai") {
                        return Err("choose --provider ollama or --provider openai".into());
                    }
                    opt.provider = Some(provider);
                }
                ("replay", "--offline") => {} // Replay never contacts a provider.
                ("doc", "--affected")
                | (
                    "replay" | "generate" | "fix" | "serve" | "suggest-tests" | "explore" | "build"
                    | "propose",
                    "--function",
                ) if opt.function.is_none() => {
                    opt.function = Some(
                        args.next()
                            .filter(|v| !v.starts_with("--"))
                            .ok_or("missing function name")?,
                    );
                }
                ("replay" | "generate" | "fix" | "serve" | "suggest-tests", "--reply")
                    if opt.reply.is_none() =>
                {
                    opt.reply = Some(
                        args.next()
                            .filter(|v| !v.starts_with("--"))
                            .ok_or("missing reply path")?
                            .into(),
                    );
                }
                ("check" | "serve" | "build" | "doctor", "--expect-get") => {
                    let path = args
                        .next()
                        .filter(|p| web::valid_path(p))
                        .ok_or("give --expect-get one exact path, like /menu")?;
                    if !opt.expected_get.insert(path) {
                        return Err("list each --expect-get path just once".into());
                    }
                }
                ("build", "--public-get") if !opt.public_get => opt.public_get = true,
                ("build", "--emit=browser") => opt.emit = Emit::Browser,
                ("build", "--emit=worker") => opt.emit = Emit::Worker,
                ("build", "--emit=cgi") => opt.emit = Emit::Cgi,
                ("build", "--emit=server") => opt.emit = Emit::Server,
                ("build", "--emit=asm") => opt.emit = Emit::Asm,
                ("build", "--emit=rust") => opt.emit = Emit::Rust,
                ("build", "--emit=bin") => opt.emit = Emit::Bin,
                ("run" | "explore" | "check", "--save-as") if opt.save_as.is_none() => {
                    let path = args
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or(
                            "missing new file after --save-as (use ./ for names starting with -)",
                        )?;
                    if command == "check" && !is_source(Path::new(&path)) {
                        return Err("check --save-as needs a new .blasto file".into());
                    }
                    if command == "explore" && !is_test_file(&path) {
                        return Err("explore --save-as needs a new .tests file".into());
                    }
                    opt.save_as = Some(path.into());
                }
                ("build", "-o") if opt.output.is_none() => {
                    let path = args
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or("missing output path after -o (use ./ for names starting with -)")?;
                    opt.output = Some(path.into());
                }
                ("build", "--target") if opt.target.is_none() => {
                    let triple = args.next().ok_or("missing target triple")?;
                    if !triple.starts_with(|c: char| c.is_ascii_alphanumeric())
                        || !triple
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                        || triple.ends_with(".json")
                    {
                        return Err("expected a built-in Rust target triple".into());
                    }
                    opt.target = Some(triple);
                }
                (_, s) if !s.starts_with('-') && source.is_none() => source = Some(arg),
                _ => {
                    return Err(format!(
                        "unexpected argument {arg:?} for {command}. See blasto --help"
                    ))
                }
            }
        }
        if command == "doctor" && (source.is_none() || !matches!(opt.emit, Emit::Worker)) {
            return Err(
                "usage: blasto doctor --target=cloudflare-workers <file.blasto> [--json]".into(),
            );
        }
        if command == "check" && opt.save_as.is_some() && !opt.suggest {
            return Err("use check --save-as with --json --suggest".into());
        }
        if opt.suggest && !opt.json {
            return Err("use check --suggest with --json".into());
        }
        if opt.read_prompt
            && (!opt.json
                || source.is_none()
                || opt.agent.is_some()
                || opt.builtins
                || opt.stdlib
                || opt.cli_docs
                || opt.errors
                || opt.reference
                || opt.openapi
                || opt.function.is_some())
        {
            return Err("use doc --read-prompt <file.blasto> --json [-- args...] by itself".into());
        }
        if opt.agent.is_some()
            && (source.is_some()
                || opt.builtins
                || opt.stdlib
                || opt.cli_docs
                || opt.errors
                || opt.reference
                || opt.openapi
                || opt.function.is_some())
        {
            return Err(
                "use doc --agent without a file, --builtins, --openapi or --affected".into(),
            );
        }
        if opt.builtins
            && (source.is_some()
                || opt.openapi
                || opt.function.is_some()
                || opt.stdlib
                || opt.cli_docs
                || opt.errors
                || opt.reference)
        {
            return Err("use doc --builtins without a file, --openapi or --affected".into());
        }
        let catalog_modes = [opt.stdlib, opt.cli_docs, opt.errors, opt.reference]
            .into_iter()
            .filter(|set| *set)
            .count();
        if catalog_modes > 1
            || (catalog_modes == 1
                && (source.is_some()
                    || opt.openapi
                    || opt.function.is_some()
                    || opt.agent.is_some()))
        {
            return Err(
                "use doc --stdlib, --cli, --errors or --reference without a file or another doc mode"
                    .into(),
            );
        }
        if opt.openapi && (opt.json || opt.function.is_some()) {
            return Err("use --openapi without --json or --affected".into());
        }
        if command == "propose"
            && (source.is_none()
                || opt.request.is_none()
                || opt.function.is_none()
                || opt.model.is_none())
        {
            return Err("propose needs a source file, --function, --request and --model".into());
        }
        if matches!(command, "suggest-tests" | "explore") && source.is_none() {
            return Err("specify a .blasto file".into());
        }
        opt.source = source
            .unwrap_or_else(|| "src/main.blasto".to_owned())
            .into();
        if !is_source(&opt.source) {
            return Err(SOURCE_EXPECTED.into());
        }
        if opt.auto_pr.is_some() {
            if !configured || opt.pr || opt.auto_pr.as_deref() == Some("") {
                return Err("--auto-pr requires --configured and cannot use --pr".into());
            }
            opt.pr = true;
        }
        if opt.pr && (opt.hidden_tests.is_none() || opt.apply || opt.isolate || opt.json) {
            return Err(
                "--pr requires --hidden-tests and cannot use --apply, --isolate or --json".into(),
            );
        }
        if configured {
            connect::load(&mut opt)?;
        }
        if matches!(command, "fix" | "generate" | "suggest-tests") {
            if opt.remote.is_some()
                && (opt.model.is_none()
                    || opt.provider.is_some()
                    || opt.port.is_some()
                    || opt.reply.is_some()
                    || opt.isolate)
            {
                return Err("use --remote with --model only, omit --provider, --port, --reply and --isolate".into());
            }
            if opt.reply.is_some() && opt.model.is_some() {
                return Err("choose either --reply or --model".into());
            }
            if opt.model.is_none() && (opt.provider.is_some() || opt.port.is_some()) {
                return Err("--provider and --port require --model".into());
            }
            if (command == "fix" || opt.hidden_tests.is_some())
                && opt.reply.is_none()
                && opt.model.is_none()
            {
                return Err("use --configured, --model <name> or --reply <file.json>".into());
            }
        }
        if command == "explore" && opt.save_as.is_some() && opt.expectation.is_none() {
            return Err("review the example with --expect before using --save-as".into());
        }
        if opt.extra_tests.is_some() && (opt.doc_tests || opt.isolate) {
            return Err("--extra-tests cannot be combined with --doc or --isolate".into());
        }
        if opt.isolate && !opt.rust_dylibs.is_empty() {
            return Err("--link-rust-dylib cannot be combined with --isolate".into());
        }
        if opt.doc_tests && opt.isolate {
            return Err("the offline SDK does not support test --doc with --isolate".into());
        }
        if opt.isolate
            && (opt.apply
                || opt.model.is_some()
                || (matches!(command, "fix" | "generate") && opt.reply.is_none()))
        {
            return Err(
                "--isolate accepts tests, replay or a saved --reply, without --apply or --model"
                    .into(),
            );
        }
        if matches!(command, "generate" | "suggest-tests" | "explore") && opt.function.is_none() {
            return Err("specify --function <name>".into());
        }
        if command == "serve" {
            if [
                opt.reply.is_some(),
                opt.hidden_tests.is_some(),
                opt.function.is_some(),
            ]
            .into_iter()
            .any(|set| set != opt.live_hotfix)
            {
                return Err("a local trial requires --live-hotfix, --function, --reply and --hidden-tests together".into());
            }
            watch::check_threads(opt.threads.unwrap_or(1), opt.live_hotfix)?;
            opt.emit = Emit::Server;
        }
        if matches!(opt.emit, Emit::Cgi) && opt.target.is_some() {
            return Err("CGI builds support only the host, omit --target".into());
        }
        if matches!(opt.emit, Emit::Server) && opt.target.is_some() {
            return Err("server builds currently support only the host, omit --target".into());
        }
        if !opt.expected_get.is_empty() {
            if command == "build" && !matches!(opt.emit, Emit::Server | Emit::Worker | Emit::Cgi) {
                return Err("use --expect-get with a server, CGI or Worker build".into());
            }
            if opt.suggest {
                return Err("use --expect-get separately from --suggest".into());
            }
        }
        if opt.public_get && !matches!(opt.emit, Emit::Browser) {
            return Err("use --public-get only with --emit=browser".into());
        }
        if command == "build" && matches!(opt.emit, Emit::Browser) != opt.function.is_some() {
            return Err("use --emit=browser and --function <name> together".into());
        }
        if matches!(opt.emit, Emit::Worker | Emit::Browser) {
            if opt.target.as_deref().is_some_and(|t| t != "wasm32-wasip1") {
                return Err("browser and worker builds use wasm32-wasip1, omit --target".into());
            }
            opt.target = Some("wasm32-wasip1".into());
        }
        if command == "replay" && opt.function.is_none() {
            return Err("replay requires --function <name> to select an editable helper".into());
        }
        Ok(opt)
    }

    fn server_args(&self, server: &mut Command) {
        server
            .arg("--port")
            .arg(self.port.unwrap_or(3000).to_string());
        if let Some(threads) = self.threads {
            server.arg("--threads").arg(threads.to_string());
        }
        if let Some(ms) = self.watch_ms {
            server.arg("--watch-ms").arg(ms.to_string());
        }
    }

    fn destination(&self) -> PathBuf {
        if let Some(path) = &self.output {
            return path.clone();
        }
        let mut path = PathBuf::from("target/blasto");
        if let Some(target) = &self.target {
            path.push(target);
        }
        path.push(if self.release { "release" } else { "debug" });
        path.push(self.source.file_stem().unwrap());
        let target = self.target.as_deref().unwrap_or(env::consts::OS);
        let suffix = match self.emit {
            Emit::Asm => ".s",
            Emit::Rust => ".rs",
            Emit::Server if cfg!(windows) => "-server.exe",
            Emit::Server => "-server",
            Emit::Cgi => ".cgi",
            Emit::Worker => "-worker",
            Emit::Browser => "-browser",
            Emit::Bin if target.starts_with("wasm") => ".wasm",
            Emit::Bin if target.contains("windows") => ".exe",
            Emit::Bin => "",
        };
        path.as_mut_os_string().push(suffix);
        path
    }
}

const STARTERS: &[(&str, &str)] = &[
    ("api", include_str!("../templates/api/src/main.blasto")),
    (
        "worker",
        include_str!("../templates/worker/src/main.blasto"),
    ),
    ("cli", include_str!("../templates/cli/src/main.blasto")),
    ("cgi", include_str!("../templates/cgi/src/main.blasto")),
    ("chat", include_str!("../templates/chat/src/main.blasto")),
    ("cron", include_str!("../templates/cron/src/main.blasto")),
];

fn new_project(args: &[String]) -> Result<(), String> {
    let (path, template) =
        match args {
            [flag] if flag == "--list-templates" => {
                for (name, _) in STARTERS {
                    println!("{name}");
                }
                return Ok(());
            }
            [path] if !path.starts_with("--") => (path, None),
            [path, flag, name] if flag == "--template" => (path, Some(name.as_str())),
            [flag, name, path] if flag == "--template" => (path, Some(name.as_str())),
            _ => return Err(
                "usage: blasto new <directory> [--template <name>] | blasto new --list-templates"
                    .into(),
            ),
        };
    let source = match template {
        None => HELLO,
        Some(name) => STARTERS
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, source)| *source)
            .ok_or_else(|| {
                let names = STARTERS.iter().map(|(key, _)| *key).collect::<Vec<_>>();
                format!(
                    "unknown template '{name}'. Choose from {}",
                    names.join(", ")
                )
            })?,
    };
    let path = Path::new(path);
    fs::create_dir(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let src = path.join("src");
    fs::create_dir(&src)
        .and_then(|_| fs::write(src.join("main.blasto"), source))
        .and_then(|_| fs::write(path.join(".gitignore"), "/target/\n"))
        .map_err(|e| e.to_string())?;
    if template == Some("worker") {
        fs::write(
            path.join("wrangler.toml"),
            include_str!("../templates/worker/wrangler.toml"),
        )
        .map_err(|e| e.to_string())?;
    }
    println!(
        "Created {}. Run blasto run inside the project.",
        path.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    // Deep but limited nesting must report a diagnostic instead of overflowing
    // the smaller default main-thread stack on Windows debug builds.
    match std::thread::Builder::new()
        .name("blasto".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(run_cli)
    {
        Ok(worker) => worker.join().unwrap_or(ExitCode::FAILURE),
        Err(_) => run_cli(),
    }
}

fn run_cli() -> ExitCode {
    match cli() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("blasto: {error}");
            ExitCode::FAILURE
        }
    }
}

fn cli() -> Result<ExitCode, String> {
    let mut args = env::args().skip(1).peekable();
    let command = match args.peek() {
        Some(file) if !file.starts_with('-') && is_source(Path::new(file)) => "run".into(),
        _ => args.next().unwrap_or_else(|| "--help".into()),
    };
    match command.as_str() {
        "--licenses" => print!(
            "{}\n{}",
            include_str!("../LICENSE"),
            include_str!("../THIRD_PARTY_NOTICES.txt")
        ),
        "--version" | "-V" => println!("{VERSION}"),
        "--help" | "-h" | "help" => println!("{HELP}"),
        "lsp"
            if args.len() == 0
                || (args.len() == 1 && args.next().as_deref() == Some("--stdio")) =>
        {
            return lsp::run().map_err(|e| e.to_string())
        }
        "map" => return project_map::execute(args.collect()),
        "spec" => return Ok(spec::execute(&args.collect::<Vec<_>>())),
        "diff" => return diff::execute(args.collect()),
        "d1" => d1::execute(&args.collect::<Vec<_>>())?,
        "connect" => connect::execute(&args.collect::<Vec<_>>())?,
        "alerts" => {
            if !cfg!(any(target_os = "linux", target_os = "macos")) {
                return Err("alerts currently require Linux or macOS".into());
            }
            let args: Vec<_> = args.collect();
            let mut node =
                testing::node_command().map_err(|_| "alerts require Node.js 22+ on PATH")?;
            node.args([
                "--input-type=commonjs",
                "-e",
                include_str!("receive.cjs"),
                "--",
            ]);
            if !args.iter().any(|arg| arg == "--stdin") {
                if let Some(token) = env::var_os("BLASTO_ALERT_TOKEN") {
                    node.env("BLASTO_ALERT_TOKEN", token);
                }
            }
            node.args(args);
            // Keep the listener in the foreground. Stopping the CLI stops intake.
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                return Err(format!("could not start alerts: {}", node.exec()));
            }
            #[cfg(not(unix))]
            return Err("alerts require a private Unix queue".into());
        }
        "doctor" if args.peek().is_none() => {
            println!("{VERSION} ({}-{})", env::consts::OS, env::consts::ARCH);
            println!(
                "executable: {}",
                env::current_exe().map_err(|e| e.to_string())?.display()
            );
            backend::doctor()?;
        }
        "import" => return import::execute(args.collect()),
        "new" => new_project(&args.collect::<Vec<_>>())?,
        "check" | "doc" | "build" | "run" | "test" | "replay" | "generate" | "fix" | "serve"
        | "suggest-tests" | "doctor" | "explore" | "propose" => {
            let args: Vec<_> = args.collect();
            let json = matches!(
                command.as_str(),
                "doctor"
                    | "check"
                    | "doc"
                    | "test"
                    | "explore"
                    | "replay"
                    | "generate"
                    | "fix"
                    | "suggest-tests"
                    | "propose"
            ) && args
                .iter()
                .take_while(|arg| command != "doc" || *arg != "--")
                .any(|arg| arg == "--json");
            let opt = match Options::parse(&command, args.into_iter()) {
                Ok(opt) => opt,
                Err(message) => {
                    let hint = if message == SOURCE_EXPECTED {
                        Hint::Extension
                    } else {
                        Hint::None
                    };
                    if !json {
                        return Err(message + &hint.suffix(false));
                    }
                    println!(
                        r#"{{"ok":false,"code":"usage","message":{}{}}}"#,
                        backend::quoted(&message),
                        hint.suffix(true)
                    );
                    return Ok(ExitCode::FAILURE);
                }
            };
            return execute(&command, &opt);
        }
        _ => {
            let mut message = format!("unknown command {command:?}. See blasto --help");
            if !command.starts_with('-') && Path::new(&command).is_file() {
                message.push_str(&Hint::Extension.suffix(false));
            }
            return Err(message);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn execute(command: &str, opt: &Options) -> Result<ExitCode, String> {
    packages::configure(opt.pkg_cache.clone(), opt.pkg_offline);
    let mut edits = None;
    let mut saved_copy = None;
    let mut save_failure = None;
    let result = if command == "explore" {
        explore::execute(opt)
    } else if let Some(path) = opt.extra_tests.as_deref() {
        replay::extra_tests(opt, path)
    } else {
        match command {
            "fix" | "generate" | "replay" | "suggest-tests" | "serve" | "propose"
                if opt
                    .function
                    .as_deref()
                    .is_some_and(|name| name.contains('.')) =>
            {
                Err(fix::namespaced_target())
            }
            _ if opt.isolate => isolate::execute(command, opt),
            "check" => fs::read_to_string(&opt.source)
                .map_err(backend::Failure::from)
                .and_then(|source| {
                    if !opt.expected_get.is_empty() || !frontend::imports(&source)?.is_empty() {
                        let project = modules::Project::load(&opt.source, source)?;
                        let code =
                            frontend::translate_project(&project, frontend::Mode::Program, false)?;
                        web::check_paths(&code, &opt.expected_get)?;
                        compile(&Scratch::new(&env::temp_dir())?, &code, opt, true)?;
                        return Ok(ExitCode::SUCCESS);
                    }
                    let result = type_check(&source, opt);
                    if opt.suggest && result.is_err() {
                        let mut candidate = None;
                        let proposed = frontend::suggest_edits(&source, |copy| {
                            if type_check(copy, opt).is_err() {
                                return false;
                            }
                            if opt.save_as.is_some() {
                                candidate = Some(copy.to_owned());
                            }
                            true
                        });
                        if let (Some(path), Some(copy)) = (&opt.save_as, candidate) {
                            match save_checked_copy(&opt.source, &source, path, &copy) {
                                Ok(()) => saved_copy = Some(path.as_path()),
                                Err(failure) => save_failure = Some(failure),
                            }
                        }
                        if save_failure.is_none() {
                            edits = proposed;
                        }
                    }
                    result.map(|()| ExitCode::SUCCESS)
                }),
            "doc" if opt.agent.is_some() => {
                let guide = opt.agent.expect("matched agent guide");
                if opt.json {
                    println!(
                        r#"{{"ok":true,"schema":"blasto.agent.v1","guide":{}}}"#,
                        json::quoted(guide)
                    );
                } else {
                    print!("{guide}");
                }
                Ok(ExitCode::SUCCESS)
            }
            "doc" if opt.builtins => {
                builtins::print_catalog(opt.json);
                Ok(ExitCode::SUCCESS)
            }
            "doc" if opt.stdlib => {
                stdlib::print_stdlib(opt.json);
                Ok(ExitCode::SUCCESS)
            }
            "doc" if opt.cli_docs => {
                stdlib::print_cli(opt.json);
                Ok(ExitCode::SUCCESS)
            }
            "doc" if opt.errors => {
                stdlib::print_errors(opt.json);
                Ok(ExitCode::SUCCESS)
            }
            "doc" if opt.reference => {
                stdlib::print_reference(opt.json);
                Ok(ExitCode::SUCCESS)
            }
            "doctor" => worker::doctor(opt),
            "fix" => fix::execute(opt),
            "propose" => propose::execute(opt),
            "generate" => generation::execute(opt),
            "suggest-tests" => suggest::execute(opt),
            "test" | "replay" => replay::execute(opt),
            _ => compile_and_run(command, opt),
        }
        .map_err(|error| (opt.source.as_path(), error))
    };
    match result {
        Ok(status) => {
            if command == "check" {
                if opt.json {
                    println!("{{\"ok\":true}}");
                } else {
                    println!("Checked {}", opt.source.display());
                }
            }
            Ok(status)
        }
        Err((file, error)) if opt.json => {
            let report = match save_failure {
                Some((path, failure)) => failure.json_with_original(path, &error, file),
                None => error.json_with_edits(file, edits.as_deref(), saved_copy),
            };
            println!("{report}");
            Ok(ExitCode::FAILURE)
        }
        Err((file, error)) => Err(error.display(file)),
    }
}

fn save_checked_copy<'a>(
    source_path: &'a Path,
    source: &str,
    destination: &'a Path,
    copy: &str,
) -> Result<(), (&'a Path, backend::Failure)> {
    let current = fs::read(source_path).map_err(|error| (source_path, error.into()))?;
    if current != source.as_bytes() {
        return Err((
            source_path,
            backend::Failure::new("stale", "source changed while checking"),
        ));
    }
    save::available(destination)
        .and_then(|()| save::publish(destination, copy.as_bytes()))
        .map_err(|error| (destination, error))
}

fn type_check(source: &str, opt: &Options) -> Result<(), backend::Failure> {
    let code = frontend::translate(source)?;
    compile(&Scratch::new(&env::temp_dir())?, &code, opt, true)?;
    Ok(())
}

fn compile_and_run(command: &str, opt: &Options) -> Result<ExitCode, backend::Failure> {
    let source = fs::read_to_string(&opt.source)?;
    if (opt.read_prompt || opt.live_hotfix) && !frontend::imports(&source)?.is_empty() {
        return Err(backend::Failure::new(
            "scope",
            "reading prompts and live repairs require a single file",
        ));
    }
    if opt.live_hotfix {
        let code = frontend::translate_server(&source)?;
        web::check_paths(&code, &opt.expected_get)?;
        return hotfix::serve(&source, opt);
    }
    let project = modules::Project::load(&opt.source, source)?;
    let mode = match (command, &opt.emit) {
        ("doc", _) => frontend::Mode::Documentation,
        (_, Emit::Browser) => frontend::Mode::Browser,
        (_, Emit::Worker | Emit::Cgi) => frontend::Mode::Server,
        _ => frontend::Mode::Program,
    };
    let mut code = frontend::translate_project(&project, mode, false)?;
    web::check_paths(&code, &opt.expected_get)?;
    let dest = opt.destination();
    let build = matches!(command, "build" | "serve");
    let scratch = if build {
        if dest
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("blasto"))
            || dest.canonicalize().is_ok_and(|p| {
                project
                    .files
                    .iter()
                    .any(|u| u.path.canonicalize().is_ok_and(|s| s == p))
            })
        {
            return Err(backend::Failure::io("refusing to replace a source file"));
        }
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        Scratch::new(parent)?
    } else {
        Scratch::new(&env::temp_dir())?
    };
    let form = matches!(opt.emit, Emit::Cgi) && stdlib::cgi_program(&code);
    if (opt.openapi || matches!(opt.emit, Emit::Server | Emit::Worker | Emit::Cgi) && !form)
        && code.routes.is_empty()
    {
        return Err(backend::Failure::new("route", "no @GET routes found"));
    }
    if matches!(opt.emit, Emit::Worker | Emit::Browser) {
        match dest.symlink_metadata() {
            Ok(_) => {
                return Err(backend::Failure::io(
                    "choose a new directory for the build output",
                ))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        let bundle = if matches!(opt.emit, Emit::Browser) {
            browser::compile(&scratch, code, opt)?
        } else {
            worker::compile(&scratch, code, opt)?
        };
        fs::rename(bundle, &dest)?;
        println!("Built {}", dest.display());
        return Ok(ExitCode::SUCCESS);
    }
    if form {
        // Server mode keeps the original main under this name. Classic CGI
        // programs write their own headers and body instead of dispatching GET.
        stdlib::check_target(&code, opt)?;
        stdlib::link(&mut code, stdlib::Host::Cli);
        code.emit(1, "fn main() { blasto_original_main(); }");
    } else if matches!(opt.emit, Emit::Cgi) {
        web::add_cgi(&mut code);
    }
    let artifact = if matches!(opt.emit, Emit::Server) {
        // Report source-mapped errors before downloading or compiling any HTTP crates.
        compile(&scratch, &code, opt, true)?;
        web::compile(
            &scratch,
            frontend::translate_project(&project, frontend::Mode::Server, false)?,
            opt,
            None,
        )?
    } else if command != "doc"
        && code.stdlib.is_some()
        && matches!(opt.emit, Emit::Bin | Emit::Rust)
    {
        stdlib::compile(&scratch, &mut code, opt)?
    } else {
        compile(&scratch, &code, opt, command == "doc")?
    };
    match command {
        "doc" if opt.read_prompt => {
            documentation::read_prompt(&code, &project.source, &opt.program_args)?
        }
        "doc" if opt.openapi => println!("{}", documentation::openapi(&code.declarations)),
        "doc" => match opt.function.as_deref() {
            Some(name) => documentation::affected(&code, name, opt.json)?,
            None => documentation::print(&code, opt.json),
        },
        "serve" => {
            fs::rename(artifact, &dest)?;
            drop(scratch);
            let mut server = Command::new(dest.canonicalize()?);
            backend::remove_credentials(&mut server);
            interop::find_libraries(&mut server, &interop::libraries(&code, opt)?);
            opt.server_args(&mut server);
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                return Err(server.exec().into());
            }
            #[cfg(not(unix))]
            if !server.status()?.success() {
                return Ok(ExitCode::FAILURE);
            }
        }
        "build" => {
            fs::rename(artifact, &dest)?;
            println!("Built {}", dest.display());
        }
        "run" => {
            let mut program = Command::new(artifact);
            backend::remove_credentials(&mut program);
            interop::find_libraries(&mut program, &interop::libraries(&code, opt)?);
            program.args(&opt.program_args);
            let status = if let Some(path) = &opt.save_as {
                save::run(&mut program, path)?
            } else {
                program.status()?
            };
            if !status.success() {
                return Ok(ExitCode::from(
                    status
                        .code()
                        .and_then(|n| u8::try_from(n).ok())
                        .filter(|&n| n != 0)
                        .unwrap_or(1),
                ));
            }
        }
        _ => unreachable!(),
    }
    Ok(ExitCode::SUCCESS)
}
