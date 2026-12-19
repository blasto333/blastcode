//! Save a successful run to a fresh file without truncating a previous result.
use crate::backend::{Failure, Scratch};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

const MAX_OUTPUT: usize = 1024 * 1024;

fn occupied() -> Failure {
    Failure::new(
        "save",
        "choose a new file after --save-as. Existing files are never replaced",
    )
}

pub(crate) fn available(dest: &Path) -> Result<(), Failure> {
    // Reject even a dangling symlink before consuming a stream. The atomic
    // operation below is still required if the name is taken while we run.
    if dest.file_name().is_none() {
        return Err(occupied());
    }
    match fs::symlink_metadata(dest) {
        Ok(_) => return Err(occupied()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }

    Ok(())
}

pub fn run(program: &mut Command, dest: &Path) -> Result<ExitStatus, Failure> {
    available(dest)?;
    let mut child = program.stdout(Stdio::piped()).spawn()?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .expect("piped stdout")
        .take(MAX_OUTPUT as u64 + 1)
        .read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > MAX_OUTPUT {
        let _ = child.kill();
        let _ = child.wait();
        read?;
        return Err(Failure::new(
            "save",
            "output exceeds the 1 MiB limit for --save-as",
        ));
    }
    let status = child.wait()?;
    if status.success() {
        publish(dest, &bytes)?;
    }
    Ok(status)
}

pub(crate) fn publish(dest: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let folder = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staging = Scratch::new(folder)?;
    let path = staging.0.join("result");
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    // A hard link makes the entire file visible at once and cannot overwrite
    // a competing writer. Fail closed on filesystems without hard links.
    match fs::hard_link(path, dest) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Err(occupied()),
        Err(err) => Err(Failure::new(
            "save",
            format!("could not create the result with a hard link: {err}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_writer_claiming_the_name_during_a_run_wins() {
        let folder = Scratch::new(&std::env::temp_dir()).unwrap();
        let path = folder.0.join("groceries.json");
        fs::write(&path, b"first").unwrap();
        // Go directly to the final step, after the early existence check.
        assert!(publish(&path, b"late").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }
}
