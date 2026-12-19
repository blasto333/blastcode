//! Only a verified candidate can reach the draft writer. A terminal review
//! is required unless the operator pinned a repository for crash recovery.
use crate::backend::Failure;
use crate::hidden::Suite;
use crate::testing::node_command;
use crate::Options;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::process::Stdio;

fn reject(reason: &str) -> Failure {
    Failure::new("draft", reason)
}

pub fn check_local(opt: &Options) -> Result<(), Failure> {
    if opt.auto_pr.is_some() {
        if [
            "CI",
            "GITHUB_ACTIONS",
            "GITHUB_RUN_ID",
            "GITHUB_EVENT_NAME",
            "GITHUB_REF",
            "GITLAB_CI",
            "CIRCLECI",
            "JENKINS_URL",
            "BUILDKITE",
            "TF_BUILD",
        ]
        .iter()
        .any(|key| env::var_os(key).is_some())
        {
            return Err(reject(
                "--auto-pr is only for trusted local checkouts outside CI",
            ));
        }
    } else if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(reject("--pr needs an interactive terminal for review"));
    }
    let file = &opt.source;
    let path = file.to_str().unwrap_or_default();
    if !path.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with(['.', '-'])
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }) || !fs::symlink_metadata(file).is_ok_and(|m| m.is_file() && m.len() <= 256 * 1024)
        || file.canonicalize()? != env::current_dir()?.canonicalize()?.join(file)
    {
        return Err(reject(
            "use a regular repository-relative .blasto file up to 256 KiB",
        ));
    }
    Ok(())
}

fn calculation(text: &str) -> Result<(), Failure> {
    if text.len() > 512
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_ +-*/%()".contains(&b))
    {
        return Err(reject("--pr supports short single-line arithmetic only"));
    }
    Ok(())
}

pub struct Checkout<'a> {
    opt: &'a Options,
    revision: &'a str,
    target: String,
}

impl<'a> Checkout<'a> {
    pub fn inspect(opt: &'a Options, revision: &'a str, original: &str) -> Result<Self, Failure> {
        calculation(original)?;
        let mut checkout = Self {
            opt,
            revision,
            target: String::new(),
        };
        checkout.target = checkout.run("")?;
        if let Some(pin) = &opt.auto_pr {
            let (repo, rest) = checkout
                .target
                .split_once('@')
                .ok_or_else(|| reject("missing target"))?;
            let (head, id) = rest
                .split_once('#')
                .ok_or_else(|| reject("missing repository ID"))?;
            if repo != pin || env::var_os("BLASTO_INCIDENT_REVISION").is_some_and(|sha| sha != head)
            {
                return Err(reject("Auto PR target does not match this checkout"));
            }
            crate::connect::claim(
                id.parse().map_err(|_| reject("invalid repository ID"))?,
                head,
            )
            .map_err(|error| reject(&error))?;
        }
        Ok(checkout)
    }

    fn run(&self, proposed: &str) -> Result<String, Failure> {
        let mut cmd = node_command()?;
        // Inherit only what Git and the signed-in gh client need. Never forward
        // model keys, Git overrides, token variables or Node configuration.
        for key in [
            "PATH",
            "HOME",
            "USERPROFILE",
            "APPDATA",
            "XDG_CONFIG_HOME",
            "XDG_RUNTIME_DIR",
            "DBUS_SESSION_BUS_ADDRESS",
            "LOCALAPPDATA",
        ] {
            if let Some(value) = env::var_os(key) {
                cmd.env(key, value);
            }
        }
        let mut child = cmd
            .args([
                "--input-type=commonjs",
                "-e",
                include_str!("draft.cjs"),
                "--",
            ])
            .arg(&self.opt.source)
            .arg(self.revision)
            .arg(&self.target)
            .arg(self.opt.auto_pr.as_deref().unwrap_or_default())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let sent = child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(proposed.as_bytes());
        let output = child.wait_with_output()?;
        if !output.status.success() {
            if output.status.code() == Some(2) {
                return Err(reject(String::from_utf8_lossy(&output.stderr).trim()));
            }
            return Err(reject("could not run the GitHub adapter"));
        }
        sent?;
        String::from_utf8(output.stdout).map_err(|_| reject("invalid adapter output"))
    }

    pub fn review(
        &self,
        function: &crate::frontend::Function,
        original: &str,
        edit: &str,
        after: &str,
        hidden: &Suite<'_>,
    ) -> Result<(), Failure> {
        calculation(edit)?;
        let (repo, head) = self
            .target
            .split_once('@')
            .ok_or_else(|| reject("missing target"))?;
        println!(
            "Draft for github.com/{repo} on main at {}",
            head.split('#').next().unwrap()
        );
        println!(
            "{}:{} in {}\n- {original}\n+ {edit}",
            self.opt.source.display(),
            function.line,
            function.name
        );
        println!("This creates a branch and a draft PR. Review sensitive changes. GitHub checks may run.");
        if self.opt.auto_pr.is_none() {
            print!("Type {repo} to submit, or press Enter to cancel: ");
            io::stdout().flush()?;
            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;
            if answer.trim() != repo {
                return Err(reject("cancelled before contacting GitHub"));
            }
        }
        check_local(self.opt)?;
        hidden.current()?;
        println!("Draft PR: {}\nWorking tree unchanged.", self.run(after)?);
        Ok(())
    }
}
