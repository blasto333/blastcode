//! A disposable index for one canonical project root. Only the caller's
//! current file list can supply paths to scan.
use super::Entry;
use crate::backend::Scratch;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufWriter, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

// Invalidate parses and signatures cached before the TypeScript-style grammar.
const VERSION: u32 = 2;
const LIMIT: usize = 16 * 1024 * 1024;
type Files = BTreeMap<String, Entry>;

// Borrow the entries for writes so saving never clones the whole index.
#[derive(Serialize, Deserialize)]
struct Cache<T> {
    version: u32,
    root: PathBuf,
    binary: (u64, SystemTime),
    files: T,
}

fn binary_stamp() -> io::Result<(u64, SystemTime)> {
    let binary = fs::metadata(env::current_exe()?)?;
    Ok((binary.len(), binary.modified()?))
}

fn home() -> Result<PathBuf, String> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| format!("set {var} to your home directory"))
}

fn private(path: &Path, directory: bool) -> io::Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path)?;
    if (directory && !meta.is_dir()) || (!directory && !meta.is_file()) {
        return Err(io::Error::other(
            "expected real directories and a regular map file",
        ));
    }
    #[cfg(unix)]
    if meta.mode() & 0o077 != 0 || (!directory && meta.nlink() != 1) {
        return Err(io::Error::other(
            "only you should have access to ~/.blasto and its maps",
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("map storage cannot use a reparse point"));
        }
    }
    Ok(meta)
}

fn existing(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match private(path, false) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

fn location(home: &Path, root: &Path) -> io::Result<PathBuf> {
    let mut dir = home.to_owned();
    for part in [".blasto", "maps"] {
        dir.push(part);
        #[cfg(unix)]
        let created = fs::DirBuilder::new().mode(0o700).create(&dir);
        #[cfg(not(unix))]
        let created = fs::create_dir(&dir);
        if let Err(e) = created {
            if e.kind() != io::ErrorKind::AlreadyExists {
                return Err(e);
            }
        }
        private(&dir, true)?;
    }
    let mut key = DefaultHasher::new();
    root.hash(&mut key);
    Ok(dir.join(format!("{:016x}.json", key.finish())))
}

fn read(path: &Path, root: &Path) -> io::Result<Files> {
    let Some(meta) = existing(path)? else {
        return Ok(Files::new());
    };
    let size = meta.len();
    if size > LIMIT as u64 {
        return Ok(Files::new());
    }
    let file = fs::File::open(path)?;
    // A concurrent replacement between inspection and open is a cache miss.
    #[cfg(unix)]
    {
        let opened = file.metadata()?;
        if (meta.dev(), meta.ino()) != (opened.dev(), opened.ino()) {
            return Ok(Files::new());
        }
    }
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(LIMIT as u64).read_to_end(&mut bytes)?;
    if let Ok(cache) = serde_json::from_slice::<Cache<Files>>(&bytes) {
        // A hash match alone does not establish project identity.
        if cache.version == VERSION && cache.root == root && cache.binary == binary_stamp()? {
            return Ok(cache.files);
        }
    }
    Ok(Files::new())
}

pub(super) fn load(root: &Path) -> Result<(PathBuf, Files), String> {
    let path = location(&home()?, root).map_err(|e| format!("cannot open project map: {e}"))?;
    let files = read(&path, root).map_err(|e| format!("cannot read project map: {e}"))?;
    Ok((path, files))
}

// Bound serialization itself, including escaped strings and punctuation.
struct Limited {
    file: fs::File,
    remaining: usize,
}

impl Write for Limited {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.remaining {
            return Err(io::Error::other("project map exceeds 16 MiB"));
        }
        let n = self.file.write(bytes)?;
        self.remaining -= n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn publish(home: &Path, path: &Path, root: &Path, files: &Files) -> io::Result<()> {
    if location(home, root)? != path {
        return Err(io::Error::other("project map location changed"));
    }
    let staging = Scratch::new(path.parent().expect("map path has a parent"))?;
    let temp = staging.0.join("map.json");
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    opts.mode(0o600);
    let file = opts.create_new(true).write(true).open(&temp)?;
    let mut writer = BufWriter::new(Limited {
        file,
        remaining: LIMIT,
    });
    let cache = Cache {
        version: VERSION,
        root: root.to_owned(),
        binary: binary_stamp()?,
        files,
    };
    serde_json::to_writer(&mut writer, &cache).map_err(io::Error::other)?;
    writer.flush()?;
    writer.get_ref().file.sync_all()?;
    drop(writer);
    // Only a complete file becomes visible, even with concurrent writers.
    let _ = existing(path)?;
    fs::rename(temp, path)
}

pub(super) fn save(path: &Path, root: &Path, files: &Files) -> Result<(), String> {
    publish(&home()?, path, root, files).map_err(|e| format!("cannot save project map: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_map_can_be_replaced_only_at_its_own_location() {
        let home = Scratch::new(&env::temp_dir()).unwrap();
        let root = home.0.join("project");
        let path = location(&home.0, &root).unwrap();
        publish(&home.0, &path, &root, &Files::new()).unwrap();
        #[cfg(unix)]
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
        fs::write(&path, b"{").unwrap();
        assert!(read(&path, &root).unwrap().is_empty());
        assert!(publish(&home.0, &path, &home.0, &Files::new()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{");
        publish(&home.0, &path, &root, &Files::new()).unwrap();
        let cache: Cache<Files> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(cache.root, root);
        assert_eq!(cache.binary, binary_stamp().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn reject_links_and_leave_their_targets_untouched() {
        use std::os::unix::fs::symlink;
        let home = Scratch::new(&env::temp_dir()).unwrap();
        let path = location(&home.0, &home.0).unwrap();
        for dir in [home.0.join(".blasto"), home.0.join(".blasto/maps")] {
            assert_eq!(fs::metadata(dir).unwrap().mode() & 0o777, 0o700);
        }
        let other = home.0.join("other");
        fs::write(&other, b"keep").unwrap();
        symlink(&other, &path).unwrap();
        assert!(read(&path, &home.0).is_err());
        assert!(publish(&home.0, &path, &home.0, &Files::new()).is_err());
        assert_eq!(fs::read(&other).unwrap(), b"keep");
        let linked = Scratch::new(&env::temp_dir()).unwrap();
        symlink(&home.0, linked.0.join(".blasto")).unwrap();
        assert!(location(&linked.0, &home.0).is_err());
    }
}
