#![forbid(unsafe_code)]
mod backend;
mod frontend;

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
  blasto run [file] [--release]            Compile and run on the host
  blasto build [file] [--release] [-o path] [--emit=bin|asm|rust] [--target triple]
  blasto --version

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
}

impl Options {
    fn parse(command: &str, mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut opt = Options::default();
        let mut source = None;
        while let Some(arg) = args.next() {
            match (command, arg.as_str()) {
                ("check", "--json") => opt.json = true,
                ("build" | "run", "--release") => opt.release = true,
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
        "check" | "build" | "run" => {
            let opt = Options::parse(&command, args)?;
            return execute(&command, &opt);
        }
        _ => return Err(format!("unknown command {command:?}. See blasto --help")),
    }
    Ok(ExitCode::SUCCESS)
}

fn execute(command: &str, opt: &Options) -> Result<ExitCode, String> {
    let result = compile_and_run(command, opt);
    if opt.json {
        match result {
            Ok(_) => println!("{{\"ok\":true}}"),
            Err(error) => {
                println!("{}", error.json(&opt.source));
                return Ok(ExitCode::FAILURE);
            }
        }
        return Ok(ExitCode::SUCCESS);
    }
    result.map_err(|e| e.display(&opt.source))
}

fn compile_and_run(command: &str, opt: &Options) -> Result<ExitCode, backend::Failure> {
    let source = fs::read_to_string(&opt.source)?;
    let code = frontend::translate(&source)?;
    let dest = opt.destination();
    let build = command == "build";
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
    let artifact = compile(&scratch, &code, opt, command == "check")?;
    match command {
        "check" => {
            if !opt.json {
                println!("Checked {}", opt.source.display())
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
