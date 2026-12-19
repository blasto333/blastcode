#![forbid(unsafe_code)]
mod backend;
mod documentation;
mod frontend;
mod json;
mod replay;
mod testing;
mod web;

use backend::{compile, Emit, Scratch};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const HELLO: &str = include_str!("../examples/hello.blasto");
const VERSION: &str = concat!("blasto ", env!("CARGO_PKG_VERSION"));
const HELP: &str = "\
Blasto compiler

Usage:
  blasto <file.blasto> [--release]         Compile and run a single file
  blasto new <directory>                   Create a project with src/main.blasto
  blasto doctor                            Check the native compiler and linker
  blasto check [file] [--json]             Parse and type-check
  blasto doc [file] [--json]               Show signatures and /// comments as Markdown or JSON
  blasto test [file] [--json] [--release] [--target wasm32-wasip1]
  blasto replay [file] --function name [--reply file.json] [--json] [--offline]
  blasto serve [file] [--port 3000] [--release]  Serve @GET routes on 127.0.0.1
  blasto run [file] [--release]            Compile and run on the host
  blasto build [file] [--release] [-o path] [--emit=bin|asm|rust|server] [--target triple]
  blasto --version

Server builds use Cargo or the offline SDK. Run the server with --port <number>.
Tests skip main. Replay runs offline and never edits your source.
Replay and WASI tests require Node.js 22+ and rustup target add wasm32-wasip1.
Default source: src/main.blasto. Outputs: target/blasto/[target/]<debug|release>/.
Native builds require rustc and a linker. Cross-builds need target support.";

fn is_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "blasto")
}

#[derive(Default)]
struct Options {
    source: PathBuf,
    output: Option<PathBuf>,
    target: Option<String>,
    release: bool,
    json: bool,
    emit: Emit,
    function: Option<String>,
    reply: Option<PathBuf>,
    port: Option<u16>,
}

impl Options {
    fn parse(command: &str, mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut opt = Options::default();
        let mut source = None;
        while let Some(arg) = args.next() {
            match (command, arg.as_str()) {
                ("check" | "doc" | "test" | "replay", "--json") => opt.json = true,
                ("build" | "run" | "test" | "serve", "--release") => opt.release = true,
                ("serve", "--port") if opt.port.is_none() => {
                    let port = args.next().ok_or("missing port")?;
                    opt.port = Some(
                        port.parse()
                            .map_err(|_| "expected a port from 0 to 65535")?,
                    );
                }
                ("test", "--target") if opt.target.is_none() => {
                    if args.next().as_deref() != Some("wasm32-wasip1") {
                        return Err("test supports only the host or --target wasm32-wasip1".into());
                    }
                    opt.target = Some("wasm32-wasip1".into());
                }
                ("replay", "--offline") => {} // Replay never contacts a provider.
                ("replay", "--function") if opt.function.is_none() => {
                    opt.function = Some(args.next().ok_or("missing function name")?);
                }
                ("replay", "--reply") if opt.reply.is_none() => {
                    opt.reply = Some(args.next().ok_or("missing reply path")?.into());
                }
                ("build", "--emit=server") => opt.emit = Emit::Server,
                ("build", "--emit=asm") => opt.emit = Emit::Asm,
                ("build", "--emit=rust") => opt.emit = Emit::Rust,
                ("build", "--emit=bin") => opt.emit = Emit::Bin,
                ("build", "-o") => {
                    opt.output = Some(args.next().ok_or("missing output path")?.into())
                }
                ("build", "--target") => {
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
        opt.source = source
            .unwrap_or_else(|| "src/main.blasto".to_owned())
            .into();
        if !is_source(&opt.source) {
            return Err("expected a .blasto source file".into());
        }
        if command == "serve" {
            opt.emit = Emit::Server;
        }
        if matches!(opt.emit, Emit::Server) && opt.target.is_some() {
            return Err("server builds currently support only the host, omit --target".into());
        }
        if command == "replay" && opt.function.is_none() {
            return Err("replay requires --function <name> to select an editable helper".into());
        }
        Ok(opt)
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
            Emit::Bin if target.starts_with("wasm") => ".wasm",
            Emit::Bin if target.contains("windows") => ".exe",
            Emit::Bin => "",
        };
        path.as_mut_os_string().push(suffix);
        path
    }
}

fn new_project(path: &Path) -> Result<(), String> {
    fs::create_dir(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let src = path.join("src");
    fs::create_dir(&src)
        .and_then(|_| fs::write(src.join("main.blasto"), HELLO))
        .and_then(|_| fs::write(path.join(".gitignore"), "/target/\n"))
        .map_err(|e| e.to_string())?;
    println!(
        "Created {}. Run blasto run inside the project.",
        path.display()
    );
    Ok(())
}

fn main() -> ExitCode {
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
        "--version" | "-V" => println!("{VERSION}"),
        "--help" | "-h" | "help" => println!("{HELP}"),
        "doctor" => {
            println!("{VERSION} ({}-{})", env::consts::OS, env::consts::ARCH);
            println!(
                "executable: {}",
                env::current_exe().map_err(|e| e.to_string())?.display()
            );
            backend::doctor()?;
        }
        "new" => {
            let path = args.next().ok_or("usage: blasto new <directory>")?;
            if args.next().is_some() {
                return Err("usage: blasto new <directory>".into());
            }
            new_project(Path::new(&path))?;
        }
        "check" | "doc" | "build" | "run" | "test" | "replay" | "serve" => {
            let args: Vec<_> = args.collect();
            let json = matches!(command.as_str(), "check" | "doc" | "test" | "replay")
                && args.iter().any(|arg| arg == "--json");
            let opt = match Options::parse(&command, args.into_iter()) {
                Ok(opt) => opt,
                Err(message) if json => {
                    println!(
                        r#"{{"ok":false,"code":"usage","message":{}}}"#,
                        backend::quoted(&message)
                    );
                    return Ok(ExitCode::FAILURE);
                }
                Err(message) => return Err(message),
            };
            return execute(&command, &opt);
        }
        _ => return Err(format!("unknown command {command:?}. See blasto --help")),
    }
    Ok(ExitCode::SUCCESS)
}

fn execute(command: &str, opt: &Options) -> Result<ExitCode, String> {
    let result = match command {
        "test" | "replay" => replay::execute(opt),
        _ => compile_and_run(command, opt),
    };
    match result {
        Ok(status) => {
            if command == "check" && opt.json {
                println!("{{\"ok\":true}}");
            }
            Ok(status)
        }
        Err(error) if opt.json => {
            println!("{}", error.json(&opt.source));
            Ok(ExitCode::FAILURE)
        }
        Err(error) => Err(error.display(&opt.source)),
    }
}

fn compile_and_run(command: &str, opt: &Options) -> Result<ExitCode, backend::Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let code = if command == "doc" {
        frontend::translate_docs(&source)?
    } else {
        frontend::translate(&source)?
    };
    let dest = opt.destination();
    let build = matches!(command, "build" | "serve");
    let scratch = if build {
        if dest
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("blasto"))
            || dest
                .canonicalize()
                .is_ok_and(|p| opt.source.canonicalize().is_ok_and(|s| s == p))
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
    let artifact = if matches!(opt.emit, Emit::Server) {
        if code.routes.is_empty() {
            return Err(backend::Failure::new("route", "no @GET routes found"));
        }
        // Report source-mapped errors before downloading or compiling any HTTP crates.
        compile(&scratch, &code, opt, true)?;
        web::compile(&scratch, frontend::translate_server(&source)?, opt)?
    } else {
        compile(&scratch, &code, opt, matches!(command, "check" | "doc"))?
    };
    match command {
        "doc" => documentation::print(&code.declarations, opt.json),
        "check" => {
            if !opt.json {
                println!("Checked {}", opt.source.display())
            }
        }
        "serve" => {
            fs::rename(artifact, &dest)?;
            drop(scratch);
            let mut server = Command::new(dest.canonicalize()?);
            server
                .arg("--port")
                .arg(opt.port.unwrap_or(3000).to_string());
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
            let status = Command::new(artifact).status()?;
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
