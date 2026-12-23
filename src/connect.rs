//! Optional user settings. Never read a model preference from a project.
use crate::{Hosted, Options, Scratch};
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const USAGE: &str = "use blasto connect github or blasto connect ai <ollama|openai|anthropic|gemini> <model>. Never pass an API key";
const MISSING: &str = "no valid saved model. Run blasto connect ai <provider> <model> first";

pub fn execute(args: &[String]) -> Result<(), String> {
    match args {
        [service] if service == "github" => github(),
        [service, provider, model] if service == "ai" => {
            let remote = validate(provider, model)?;
            let path = config(true)?;
            let save = || -> io::Result<()> {
                let tmp = Scratch::new(path.parent().unwrap())?;
                let file = tmp.0.join("ai");
                let mut opts = fs::OpenOptions::new();
                #[cfg(unix)]
                opts.mode(0o600);
                writeln!(
                    opts.create_new(true).write(true).open(&file)?,
                    "{provider}\n{model}"
                )?;
                fs::rename(file, &path)
            };
            save().map_err(|e| format!("cannot save your model choice: {e}"))?;
            if let Some(hosted) = remote {
                println!("Set {} in your environment. Using --configured sends selected code to {provider} and may cost money.", hosted.settings().1);
            } else {
                println!("Start Ollama locally and install your chosen model.");
            }
            println!("Saved your choice. No model was called. Try blasto fix --configured.");
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn folder() -> Result<PathBuf, String> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|home| home.join(".blasto"))
        .ok_or_else(|| format!("set {var} to your home directory"))
}

// Only report that a choice exists. Loading it still checks the file.
pub fn saved() -> bool {
    folder().is_ok_and(|dir| fs::symlink_metadata(dir.join("ai")).is_ok())
}

fn config(create: bool) -> Result<PathBuf, String> {
    let dir = folder()?;
    if create {
        #[cfg(unix)]
        let created = fs::DirBuilder::new().mode(0o700).create(&dir);
        #[cfg(not(unix))]
        let created = fs::create_dir(&dir);
        if let Err(e) = created {
            if e.kind() != io::ErrorKind::AlreadyExists {
                return Err(format!("cannot create ~/.blasto: {e}"));
            }
        }
    }
    let file = dir.join("ai");
    for path in [&dir, &file] {
        match fs::symlink_metadata(path) {
            Ok(m) => {
                if !(if path == &dir {
                    m.is_dir()
                } else {
                    m.is_file() && m.len() <= 256
                }) {
                    return Err(
                        "expected a regular ~/.blasto/ai file in a private directory".into(),
                    );
                }
                #[cfg(unix)]
                if m.permissions().mode() & 0o077 != 0 {
                    return Err("only you should have access to ~/.blasto and ~/.blasto/ai".into());
                }
            }
            Err(e) if create && path == &file && e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(MISSING.into()),
        }
    }
    Ok(file)
}

// Keep the claim after a failed attempt too. No second request or bill for
// this main revision on the same machine, even if the provider timed out.
pub fn claim(repository: u64, head: &str) -> Result<(), String> {
    if head.len() != 40 || !head.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid main revision".into());
    }
    let path = config(false)?.with_file_name(format!("attempt-{repository}-{head}"));
    fs::File::create_new(path).map(|_| ()).map_err(|err| {
        if err.kind() == io::ErrorKind::AlreadyExists {
            "already attempted Auto PR for this main revision".to_owned()
        } else {
            "cannot reserve a private Auto PR attempt".to_owned()
        }
    })
}

// Match the model ID formats used by the adapters and reject common pasted tokens.
fn validate(provider: &str, model: &str) -> Result<Option<Hosted>, String> {
    let lower = model.to_ascii_lowercase();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let valid = if provider == "ollama" {
        let (name, tag) = model.split_once(':').unwrap_or((model, "default"));
        let part =
            |s: &str| s.starts_with(word) && s.chars().all(|c| word(c) || c == '.' || c == '-');
        name.split('/').count() <= 2
            && name.split('/').all(part)
            && part(tag)
            && !lower
                .split(['-', '_', '.', ':', '/'])
                .any(|s| matches!(s, "cloud" | "remote"))
    } else {
        model.starts_with(|c: char| c.is_ascii_alphanumeric())
            && model
                .split('.')
                .all(|s| !s.is_empty() && s.chars().all(|c| word(c) || c == '-'))
    };
    if !valid
        || model.len() > 128
        || [
            "sk-",
            "aiza",
            "github_pat_",
            "ghp_",
            "gho_",
            "ghu_",
            "ghs_",
            "ghr_",
        ]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return Err("expected a model ID, never an API key".into());
    }
    if provider == "ollama" {
        Ok(None)
    } else {
        Hosted::parse(provider).map(Some)
    }
}

pub fn load(opt: &mut Options) -> Result<(), String> {
    if opt.model.is_some()
        || opt.provider.is_some()
        || opt.remote.is_some()
        || opt.port.is_some()
        || opt.reply.is_some()
        || opt.isolate
    {
        return Err(
            "use --configured without --model, --provider, --remote, --port, --reply or --isolate"
                .into(),
        );
    }
    let data = fs::read_to_string(config(false)?).map_err(|_| MISSING)?;
    let mut lines = data.lines();
    let (Some(provider), Some(model), None) = (lines.next(), lines.next(), lines.next()) else {
        return Err(MISSING.into());
    };
    opt.remote = validate(provider, model)?;
    opt.model = Some(model.to_owned());
    Ok(())
}

fn gh() -> Command {
    let mut cmd = Command::new("gh");
    cmd.env_clear().env("GH_NO_UPDATE_NOTIFIER", "1");
    // Keep browser and keyring support, never inherit tokens, keys or debug tracing.
    for name in [
        "PATH",
        "HOME",
        "USER",
        "USERPROFILE",
        "LOCALAPPDATA",
        "APPDATA",
        "SystemRoot",
        "TEMP",
        "TMP",
        "LANG",
        "TERM",
        "XDG_CONFIG_HOME",
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "XAUTHORITY",
        "WAYLAND_DISPLAY",
        "DBUS_SESSION_BUS_ADDRESS",
    ] {
        if let Some(value) = env::var_os(name) {
            cmd.env(name, value);
        }
    }
    cmd
}

fn github() -> Result<(), String> {
    let signed_in = || {
        gh().args(["auth", "status", "--hostname", "github.com"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .map_err(|_| "install GitHub CLI from https://cli.github.com/ and try again")
    };
    if !signed_in()? {
        if !(io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal())
        {
            return Err("run blasto connect github in a terminal to sign in".into());
        }
        let status = gh()
            .args(["auth", "login", "--web", "--hostname", "github.com"])
            .status()
            .map_err(|_| "could not start GitHub CLI")?;
        if !status.success() || !signed_in()? {
            return Err("GitHub sign-in could not be verified. Check gh auth status".into());
        }
    }
    println!("Connected to github.com. GitHub CLI manages your sign-in.");
    Ok(())
}
