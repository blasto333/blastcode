//! External `.blasto` packages, imported with a `pkg:` path.
//!
//! Every part of a path is checked before it can reach a cache folder, a git
//! command or a URL. Error messages never repeat a rejected path. `blasto:`
//! stays reserved for compiler modules, and `rust:` stays reserved for crates.
use crate::backend::Failure;
use crate::modules;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

pub(crate) const PREFIX: &str = "pkg:";

const PATH_HELP: &str = "name one package, as in \"pkg:owner/repo@v1\". Use letters, digits, - and _ in the owner and repo, and add a version, tag or commit after @";
const SUBPATH_HELP: &str =
    "add a subpath with letters, digits, _ or - in each name, as in \"pkg:owner/repo/prices@v1\"";
const REF_HELP: &str =
    "write a version, tag, branch or commit after @. Use letters, digits, ., -, _ and /";
const ENTRY_HELP: &str =
    "a package needs src/lib.blasto, mod.blasto, or entry in blasto.toml that stays inside the package";
const LOCK_NAME: &str = "blasto.lock";
const MAX_OWNER: usize = 39;
const MAX_REPO: usize = 100;
const MAX_REF: usize = 128;
const MAX_SUBPATH: usize = 128;
const MAX_PACKAGE_FILES: usize = 256;
const MAX_PACKAGE_BYTES: u64 = 8 * 1024 * 1024;

static SETTINGS: Mutex<Settings> = Mutex::new(Settings {
    cache: None,
    offline: false,
});

#[derive(Clone, Default)]
struct Settings {
    cache: Option<PathBuf>,
    offline: bool,
}

/// CLI flags override the matching environment variables for this process.
pub(crate) fn configure(cache: Option<PathBuf>, offline: bool) {
    let mut settings = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if cache.is_some() {
        settings.cache = cache;
    }
    if offline {
        settings.offline = true;
    }
}

fn settings() -> Settings {
    let stored = SETTINGS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Settings {
        cache: stored
            .cache
            .or_else(|| env::var_os("BLASTO_PKG_CACHE").map(PathBuf::from)),
        offline: stored.offline
            || env::var("BLASTO_PKG_OFFLINE")
                .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true")),
    }
}

/// One checked `pkg:` import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spec {
    pub owner: String,
    pub repo: String,
    pub subpath: Option<String>,
    pub reference: String,
}

impl Spec {
    pub fn parse(path: &str) -> Result<Self, &'static str> {
        let spec = path.strip_prefix(PREFIX).ok_or(PATH_HELP)?;
        let (name, reference) = spec.rsplit_once('@').ok_or(PATH_HELP)?;
        if !git_ref(reference) {
            return Err(REF_HELP);
        }
        let mut parts = name.split('/');
        let owner = parts.next().unwrap_or("");
        let repo = parts.next().unwrap_or("");
        if !owner_name(owner) || !repo_name(repo) {
            return Err(PATH_HELP);
        }
        let rest: Vec<&str> = parts.collect();
        let subpath = if rest.is_empty() {
            None
        } else {
            if rest.iter().any(|part| !path_part(part)) {
                return Err(SUBPATH_HELP);
            }
            let joined = rest.join("/");
            if joined.len() > MAX_SUBPATH {
                return Err(SUBPATH_HELP);
            }
            Some(joined)
        };
        Ok(Self {
            owner: owner.to_owned(),
            repo: repo.to_owned(),
            subpath,
            reference: reference.to_owned(),
        })
    }

    /// Stable lockfile key. The original import text is used only after parse.
    pub fn key(&self) -> String {
        match &self.subpath {
            Some(subpath) => format!(
                "{PREFIX}{}/{}/{}@{}",
                self.owner, self.repo, subpath, self.reference
            ),
            None => format!("{PREFIX}{}/{}@{}", self.owner, self.repo, self.reference),
        }
    }
}

fn owner_name(name: &str) -> bool {
    github_name(name, MAX_OWNER)
}

fn repo_name(name: &str) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    !name.is_empty()
        && name.len() <= MAX_REPO
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name.bytes().all(allowed)
        && !name.contains("..")
        && name != "."
        && name != ".."
}

fn github_name(name: &str, max: usize) -> bool {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_');
    !name.is_empty()
        && name.len() <= max
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name.bytes().all(allowed)
}

fn path_part(part: &str) -> bool {
    if part.is_empty()
        || part.starts_with('-')
        || !part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return false;
    }
    let upper = part.to_ascii_uppercase();
    !(matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(
            upper.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        ))
}

fn git_ref(reference: &str) -> bool {
    if reference.is_empty()
        || reference.len() > MAX_REF
        || reference.starts_with('-')
        || reference.starts_with('/')
        || reference.ends_with('/')
        || reference.contains("..")
        || reference.contains("//")
        || reference.contains("@{")
        || reference.contains('\\')
    {
        return false;
    }
    reference
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'/'))
}

/// One resolved package checkout, ready for the module loader.
#[derive(Debug)]
pub(crate) struct Resolved {
    pub root: PathBuf,
    pub entry: PathBuf,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Lockfile {
    #[serde(default = "lock_version")]
    version: u32,
    #[serde(default)]
    packages: BTreeMap<String, Pin>,
}

fn lock_version() -> u32 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Pin {
    commit: String,
    sha256: String,
    entry: String,
}

/// Fetch, pin and reuse packages for one entry file.
pub(crate) struct Session {
    project: PathBuf,
    cache: PathBuf,
    offline: bool,
    lock: Option<Lockfile>,
    dirty: bool,
}

impl Session {
    pub fn open(entry: &Path) -> Result<Self, Failure> {
        let settings = settings();
        let project = project_dir(entry);
        let cache = settings.cache.unwrap_or_else(default_cache);
        // Read the lockfile and check the cache setting only when a pkg: import
        // needs them, so a program without package imports is not affected.
        Ok(Self {
            project,
            cache,
            offline: settings.offline,
            lock: None,
            dirty: false,
        })
    }

    fn lock(&mut self) -> Result<&mut Lockfile, Failure> {
        if self.lock.is_none() {
            if self.cache.as_os_str().is_empty() || self.cache.to_string_lossy().starts_with('-') {
                return Err(Failure::new(
                    "import",
                    "choose a package cache folder that does not start with -",
                ));
            }
            self.lock = Some(read_lock(&self.project)?);
        }
        match self.lock.as_mut() {
            Some(lock) => Ok(lock),
            None => Err(Failure::new("import", "blasto.lock is not valid")),
        }
    }

    pub fn resolve(&mut self, path: &str) -> Result<Resolved, Failure> {
        let spec = Spec::parse(path).map_err(|help| Failure::new("import", help))?;
        let key = spec.key();
        if let Some(pin) = self.lock()?.packages.get(&key).cloned() {
            return self.use_pin(&spec, &pin);
        }
        if self.offline {
            return Err(Failure::new(
                "import",
                "this package is not in the lockfile. Build once with the network or a local mirror, then retry offline",
            ));
        }
        if cfg!(feature = "bundled-sdk") {
            return Err(Failure::new(
                "toolchain",
                "the offline SDK cannot download packages. Use a cached lockfile or standard Blasto",
            ));
        }
        let commit = fetch_commit(&self.cache, &spec)?;
        let pin = materialize(&self.cache, &spec, &commit)?;
        self.lock()?.packages.insert(key, pin.clone());
        self.dirty = true;
        self.use_pin(&spec, &pin)
    }

    fn use_pin(&self, spec: &Spec, pin: &Pin) -> Result<Resolved, Failure> {
        if !commit_id(&pin.commit) || !sha256_hex(&pin.sha256) || !safe_entry(&pin.entry) {
            return Err(Failure::new(
                "import",
                "the lockfile pin is not valid. Remove blasto.lock and build again",
            ));
        }
        let root = checkout_dir(&self.cache, spec, &pin.commit);
        if !root.is_dir() {
            if self.offline {
                return Err(Failure::new(
                    "import",
                    "this package is not in the cache. Connect once or restore the cache folder",
                ));
            }
            if cfg!(feature = "bundled-sdk") {
                return Err(Failure::new(
                    "toolchain",
                    "the offline SDK cannot download packages. Use a cached lockfile or standard Blasto",
                ));
            }
            // Restore the pinned commit itself. Its branch or tag may be gone.
            fetch_pinned(&self.cache, spec, &pin.commit)?;
            materialize(&self.cache, spec, &pin.commit)?;
        }
        let hash = package_hash(&root)?;
        if hash != pin.sha256 {
            return Err(Failure::new(
                "import",
                "cached package files do not match the lockfile. Remove the cache copy and build again",
            ));
        }
        let entry = root.join(&pin.entry);
        if !entry.is_file() {
            return Err(Failure::new("import", ENTRY_HELP));
        }
        Ok(Resolved {
            root: root.canonicalize()?,
            entry: entry.canonicalize()?,
        })
    }

    pub fn finish(&self) -> Result<(), Failure> {
        let Some(lock) = self.lock.as_ref().filter(|_| self.dirty) else {
            return Ok(());
        };
        write_lock(&self.project, lock)
    }
}

fn project_dir(entry: &Path) -> PathBuf {
    let parent = entry.parent().filter(|dir| !dir.as_os_str().is_empty());
    // "main.blasto" has an empty parent. Resolve the folder so "src/main.blasto"
    // and "main.blasto" run from "src" find the same lockfile.
    let dir = match parent {
        Some(dir) => dir.to_owned(),
        None => env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    if dir.file_name().is_some_and(|name| name == "src") {
        let resolved = dir.canonicalize().unwrap_or_else(|_| dir.clone());
        if resolved.file_name().is_some_and(|name| name == "src") {
            return resolved.parent().unwrap_or(&resolved).to_owned();
        }
    }
    dir
}

fn default_cache() -> PathBuf {
    // The XDG rules treat an empty or relative value as unset.
    if let Some(home) = env::var_os("XDG_CACHE_HOME").map(PathBuf::from) {
        if home.is_absolute() {
            return home.join("blasto").join("pkg");
        }
    }
    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".cache")
            .join("blasto")
            .join("pkg");
    }
    env::temp_dir().join("blasto-pkg")
}

fn git_dir(cache: &Path, spec: &Spec) -> PathBuf {
    cache
        .join("git")
        .join(&spec.owner)
        .join(format!("{}.git", spec.repo))
}

fn checkout_dir(cache: &Path, spec: &Spec, commit: &str) -> PathBuf {
    cache
        .join("src")
        .join(&spec.owner)
        .join(&spec.repo)
        .join(commit)
}

fn source_url(spec: &Spec) -> Result<PathBuf, Failure> {
    if let Some(mirror) = env::var_os("BLASTO_PKG_MIRROR") {
        let mirror = PathBuf::from(mirror);
        if mirror.as_os_str().is_empty() || mirror.to_string_lossy().starts_with('-') {
            return Err(Failure::new(
                "import",
                "choose a package mirror folder that does not start with -",
            ));
        }
        let bare = mirror.join(&spec.owner).join(format!("{}.git", spec.repo));
        let plain = mirror.join(&spec.owner).join(&spec.repo);
        if bare.exists() {
            return Ok(bare);
        }
        if plain.exists() {
            return Ok(plain);
        }
        return Err(Failure::new(
            "import",
            "cannot find this package in the local mirror",
        ));
    }
    Ok(PathBuf::from(format!(
        "https://github.com/{}/{}.git",
        spec.owner, spec.repo
    )))
}

/// Make sure the bare cache copy exists. Returns true when it was already there.
fn ensure_bare(cache: &Path, spec: &Spec) -> Result<(PathBuf, bool), Failure> {
    let bare = git_dir(cache, spec);
    if let Some(parent) = bare.parent() {
        fs::create_dir_all(parent)?;
    }
    let cached = bare.exists();
    if !cached {
        let url = source_url(spec)?;
        // Clone to a temporary folder and rename it, so a parallel build never
        // sees a half-finished clone as a ready cache.
        let tmp = staging_dir(&bare);
        let cloned = git(
            None,
            &[
                "clone",
                "--bare",
                "--",
                &url.to_string_lossy(),
                &tmp.to_string_lossy(),
            ],
        );
        if let Err(error) = cloned {
            let _ = fs::remove_dir_all(&tmp);
            return Err(error);
        }
        if fs::rename(&tmp, &bare).is_err() {
            let _ = fs::remove_dir_all(&tmp);
            if !bare.exists() {
                return Err(Failure::new(
                    "import",
                    "cannot load this package. Check the owner, repo and version",
                ));
            }
        }
    }
    Ok((bare, cached))
}

fn has_commit(bare: &Path, commit: &str) -> bool {
    git(
        Some(bare),
        &["cat-file", "-e", &format!("{commit}^{{commit}}")],
    )
    .is_ok()
}

/// Fetch the commit recorded in the lockfile, without resolving its version name again.
fn fetch_pinned(cache: &Path, spec: &Spec, commit: &str) -> Result<(), Failure> {
    let (bare, cached) = ensure_bare(cache, spec)?;
    if has_commit(&bare, commit) {
        return Ok(());
    }
    if cached {
        let _ = git(
            Some(&bare),
            &[
                "fetch",
                "origin",
                "+refs/heads/*:refs/heads/*",
                "+refs/tags/*:refs/tags/*",
            ],
        );
    }
    if !has_commit(&bare, commit) {
        // Some servers allow fetching a commit by its ID.
        let _ = git(Some(&bare), &["fetch", "origin", "--", commit]);
    }
    if !has_commit(&bare, commit) {
        return Err(Failure::new(
            "import",
            "cannot load this package. Check the owner, repo and version",
        ));
    }
    Ok(())
}

fn fetch_commit(cache: &Path, spec: &Spec) -> Result<String, Failure> {
    let (bare, cached) = ensure_bare(cache, spec)?;
    // A later fetch updates FETCH_HEAD. The bare clone keeps stale refs/heads.
    let fetched = cached
        && git(
            Some(&bare),
            &["fetch", "--prune", "origin", "--", &spec.reference],
        )
        .is_ok();
    if cached && !fetched {
        // A bare clone has no fetch refspec, so name the branches and tags.
        // Pruning removes branches that were deleted upstream.
        git(
            Some(&bare),
            &[
                "fetch",
                "--prune",
                "origin",
                "+refs/heads/*:refs/heads/*",
                "+refs/tags/*:refs/tags/*",
            ],
        )?;
    }
    let commit = if fetched {
        git(
            Some(&bare),
            &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        )?
    } else {
        git(
            Some(&bare),
            &[
                "rev-parse",
                "--verify",
                &format!("{}^{{commit}}", spec.reference),
            ],
        )
        .or_else(|_| {
            git(
                Some(&bare),
                &[
                    "rev-parse",
                    "--verify",
                    &format!("refs/tags/{}^{{commit}}", spec.reference),
                ],
            )
        })
        .or_else(|_| {
            git(
                Some(&bare),
                &[
                    "rev-parse",
                    "--verify",
                    &format!("refs/heads/{}^{{commit}}", spec.reference),
                ],
            )
        })?
    };
    let commit = commit.trim().to_ascii_lowercase();
    if !commit_id(&commit) {
        return Err(Failure::new(
            "import",
            "the package version did not resolve to one commit",
        ));
    }
    Ok(commit)
}

fn materialize(cache: &Path, spec: &Spec, commit: &str) -> Result<Pin, Failure> {
    let dest = checkout_dir(cache, spec, commit);
    if dest.exists() {
        return pin_existing(cache, spec, commit, &dest);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = staging_dir(&dest);
    fs::create_dir_all(&tmp)?;
    let built = (|| {
        let bare = git_dir(cache, spec);
        checkout_into(&bare, commit, &tmp)?;
        reject_links(&tmp)?;
        let hash = package_hash(&tmp)?;
        let entry = find_entry(&tmp, spec.subpath.as_deref())?;
        Ok((hash, entry))
    })();
    let (hash, entry) = match built {
        Ok(pin) => pin,
        Err(error) => {
            let _ = fs::remove_dir_all(&tmp);
            return Err(error);
        }
    };
    match fs::rename(&tmp, &dest) {
        Ok(()) => {}
        Err(_) if dest.exists() => {
            let _ = fs::remove_dir_all(&tmp);
            return pin_existing(cache, spec, commit, &dest);
        }
        Err(_) => {
            copy_tree(&tmp, &dest)?;
            let _ = fs::remove_dir_all(&tmp);
        }
    }
    Ok(Pin {
        commit: commit.to_owned(),
        sha256: hash,
        entry,
    })
}

/// Check out one commit into a folder. Each checkout uses its own index file,
/// and line endings stay as committed so the content hash matches on every system.
fn checkout_into(bare: &Path, commit: &str, into: &Path) -> Result<(), Failure> {
    let index = into.with_extension("index");
    // Git opens GIT_INDEX_FILE after changing into the work tree, so a
    // relative cache path would look for the index under the staging folder.
    let index = if index.is_absolute() {
        index
    } else {
        std::env::current_dir()?.join(index)
    };
    let result = git_with_index(
        bare,
        &index,
        &[
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.eol=lf",
            "--work-tree",
            &into.to_string_lossy(),
            "checkout",
            "-f",
            commit,
            "--",
            ".",
        ],
    );
    let _ = fs::remove_file(&index);
    result.map(|_| ())
}

/// Pin a cache copy that already exists, after checking it against a fresh
/// checkout of the commit. A changed cache copy must not become a new pin.
fn pin_existing(cache: &Path, spec: &Spec, commit: &str, dest: &Path) -> Result<Pin, Failure> {
    let fresh = staging_dir(dest);
    fs::create_dir_all(&fresh)?;
    let checked = (|| {
        checkout_into(&git_dir(cache, spec), commit, &fresh)?;
        reject_links(&fresh)?;
        let expected = package_hash(&fresh)?;
        reject_links(dest)?;
        if package_hash(dest)? != expected {
            return Err(Failure::new(
                "import",
                "cached package files do not match the lockfile. Remove the cache copy and build again",
            ));
        }
        let entry = find_entry(dest, spec.subpath.as_deref())?;
        Ok(Pin {
            commit: commit.to_owned(),
            sha256: expected,
            entry,
        })
    })();
    let _ = fs::remove_dir_all(&fresh);
    checked
}

fn staging_dir(dest: &Path) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let parent = dest.parent().unwrap_or(dest);
    parent.join(format!(
        "{}.{}.{}.tmp",
        dest.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("pkg"),
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ))
}

fn find_entry(root: &Path, subpath: Option<&str>) -> Result<String, Failure> {
    if let Some(subpath) = subpath {
        let file = format!("{subpath}.blasto");
        if root.join(&file).is_file() {
            return Ok(file);
        }
        return find_entry(&root.join(subpath), None).map(|entry| format!("{subpath}/{entry}"));
    }
    if let Some(entry) = toml_entry(root)? {
        return Ok(entry);
    }
    for candidate in ["src/lib.blasto", "mod.blasto"] {
        if root.join(candidate).is_file() {
            return Ok(candidate.into());
        }
    }
    Err(Failure::new("import", ENTRY_HELP))
}

fn toml_entry(root: &Path) -> Result<Option<String>, Failure> {
    let path = root.join("blasto.toml");
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)?;
    let mut in_entry_table = true;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            // Only a top-level entry, or one in [package], counts.
            // Keys in other sections belong to those sections.
            // TOML allows whitespace inside the brackets and a trailing comment.
            in_entry_table = is_package_table_header(line);
            continue;
        }
        if !in_entry_table {
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "entry" {
            continue;
        }
        let Some(value) = toml_string(value) else {
            return Err(Failure::new("import", ENTRY_HELP));
        };
        if !safe_entry(&value) {
            return Err(Failure::new("import", ENTRY_HELP));
        }
        return Ok(Some(value));
    }
    Ok(None)
}

fn is_package_table_header(line: &str) -> bool {
    let line = strip_toml_comment(line).trim();
    if line.starts_with("[[") {
        return false;
    }
    let Some(inner) = line
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        return false;
    };
    decode_table_name(inner).as_deref() == Some("package")
}

fn decode_table_name(inner: &str) -> Option<String> {
    let inner = inner.trim();
    if let Some(rest) = inner.strip_prefix('"') {
        let (value, rest) = toml_basic(rest)?;
        rest.trim().is_empty().then_some(value)
    } else if let Some(rest) = inner.strip_prefix('\'') {
        let end = rest.find('\'')?;
        rest[end + 1..]
            .trim()
            .is_empty()
            .then(|| rest[..end].to_owned())
    } else {
        Some(inner.to_owned())
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quote = None;
    let mut escaped = false;
    for (index, byte) in bytes.iter().copied().enumerate() {
        if let Some(q) = quote {
            if q == b'"' && escaped {
                escaped = false;
                continue;
            }
            if q == b'"' && byte == b'\\' {
                escaped = true;
                continue;
            }
            if byte == q {
                quote = None;
            }
            continue;
        }
        if byte == b'"' || byte == b'\'' {
            quote = Some(byte);
            continue;
        }
        if byte == b'#' {
            return &line[..index];
        }
    }
    line
}

fn toml_string(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let (value, rest) = if let Some(inner) = raw.strip_prefix('"') {
        toml_basic(inner)?
    } else if let Some(inner) = raw.strip_prefix('\'') {
        let end = inner.find('\'')?;
        (inner[..end].to_owned(), &inner[end + 1..])
    } else {
        return None;
    };
    let rest = rest.trim();
    if rest.is_empty() || rest.starts_with('#') {
        Some(value)
    } else {
        None
    }
}

fn toml_basic(inner: &str) -> Option<(String, &str)> {
    let mut value = String::new();
    let mut chars = inner.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => return Some((value, &inner[index + 1..])),
            '\\' => {
                let (_, escaped) = chars.next()?;
                value.push(match escaped {
                    '"' => '"',
                    '\\' => '\\',
                    'n' => '\n',
                    't' => '\t',
                    _ => return None,
                });
            }
            _ => value.push(ch),
        }
    }
    None
}

fn safe_entry(entry: &str) -> bool {
    entry.ends_with(".blasto") && !entry.starts_with('/') && entry.split('/').all(path_part_or_file)
}

fn path_part_or_file(part: &str) -> bool {
    if let Some(stem) = part.strip_suffix(".blasto") {
        path_part(stem)
    } else {
        path_part(part)
    }
}

fn read_lock(project: &Path) -> Result<Lockfile, Failure> {
    let path = project.join(LOCK_NAME);
    if !path.is_file() {
        return Ok(Lockfile {
            version: 1,
            packages: BTreeMap::new(),
        });
    }
    let text = fs::read_to_string(&path)?;
    serde_json::from_str(&text).map_err(|_| {
        Failure::new(
            "import",
            "blasto.lock is not valid. Restore the saved file or remove it and build again",
        )
    })
}

fn write_lock(project: &Path, lock: &Lockfile) -> Result<(), Failure> {
    fs::create_dir_all(project)?;
    let mut text = serde_json::to_string_pretty(lock).map_err(io::Error::other)?;
    text.push('\n');
    let path = project.join(LOCK_NAME);
    let tmp = project.join("blasto.lock.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn git(dir: Option<&Path>, args: &[&str]) -> Result<String, Failure> {
    git_with_index_opt(dir, None, args)
}

fn git_with_index(dir: &Path, index: &Path, args: &[&str]) -> Result<String, Failure> {
    git_with_index_opt(Some(dir), Some(index), args)
}

fn git_with_index_opt(
    dir: Option<&Path>,
    index: Option<&Path>,
    args: &[&str],
) -> Result<String, Failure> {
    let mut cmd = Command::new("git");
    crate::backend::remove_credentials(&mut cmd);
    // A git hook sets these for the repository it runs in. Do not let them
    // redirect package commands into the user's repository or index.
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_PREFIX",
        "GIT_NAMESPACE",
    ] {
        cmd.env_remove(name);
    }
    if let Some(index) = index {
        cmd.env("GIT_INDEX_FILE", index);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("GCM_INTERACTIVE", "never")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = dir {
        cmd.arg("--git-dir").arg(dir);
    }
    cmd.args(args);
    let output = cmd
        .output()
        .map_err(|e| Failure::new("import", format!("cannot start git: {e}")))?;
    if !output.status.success() {
        return Err(Failure::new(
            "import",
            "cannot load this package. Check the owner, repo and version",
        ));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| Failure::new("import", "git returned text that is not UTF-8"))
}

fn commit_id(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn reject_links(root: &Path) -> Result<(), Failure> {
    walk(root, &mut |path, meta| {
        if modules::linked(meta) {
            return Err(Failure::new("import", "package paths cannot contain links"));
        }
        let _ = path;
        Ok(())
    })
}

fn package_hash(root: &Path) -> Result<String, Failure> {
    let mut files = Vec::new();
    let mut bytes = 0u64;
    walk(root, &mut |path, meta| {
        if modules::linked(meta) {
            return Err(Failure::new("import", "package paths cannot contain links"));
        }
        if !meta.is_file() {
            return Ok(());
        }
        bytes += meta.len();
        if files.len() >= MAX_PACKAGE_FILES || bytes > MAX_PACKAGE_BYTES {
            return Err(Failure::new(
                "import",
                "a package can use at most 256 files and 8 MiB",
            ));
        }
        files.push(path.to_owned());
        Ok(())
    })?;
    files.sort();
    let mut hasher = Sha256::new();
    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        hasher.update(relative.to_string_lossy().replace('\\', "/").as_bytes());
        hasher.update(&[0]);
        let mut file = fs::File::open(&path)?;
        let mut buf = [0u8; 8192];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        hasher.update(&[0]);
    }
    Ok(hasher.finish())
}

fn walk(
    root: &Path,
    visit: &mut impl FnMut(&Path, &fs::Metadata) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let meta = root.symlink_metadata()?;
    visit(root, &meta)?;
    if !meta.is_dir() || modules::linked(&meta) {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(root)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        walk(&entry.path(), visit)?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// Read one package source file after the checkout root is known.
pub(crate) fn read_package_module(root: &Path, path: &Path) -> Result<String, Failure> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| Failure::new("import", "import outside the package folder"))?;
    if path_escapes(relative) {
        return Err(Failure::new("import", "import outside the package folder"));
    }
    modules::read_module(root, relative).map_err(|err| {
        Failure::new(
            "import",
            format!("cannot load `{}`: {err}", relative.display()),
        )
    })
}

fn path_escapes(relative: &Path) -> bool {
    relative.components().any(|part| {
        matches!(
            part,
            std::path::Component::ParentDir | std::path::Component::Prefix(_)
        )
    })
}

// Compact SHA-256 so the compiler does not need another crate.
struct Sha256 {
    state: [u32; 8],
    len: u64,
    buf: [u8; 64],
    filled: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            len: 0,
            buf: [0; 64],
            filled: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        if self.filled > 0 {
            let need = 64 - self.filled;
            let take = need.min(data.len());
            self.buf[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled < 64 {
                return;
            }
            compress(&mut self.state, &self.buf);
            self.filled = 0;
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            compress(&mut self.state, &block);
            data = &data[64..];
        }
        self.buf[..data.len()].copy_from_slice(data);
        self.filled = data.len();
    }

    fn finish(mut self) -> String {
        let bits = self.len.saturating_mul(8);
        self.update(&[0x80]);
        while self.filled != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        let mut out = String::with_capacity(64);
        for word in self.state {
            out.push_str(&format!("{word:08x}"));
        }
        out
    }
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];
    let mut e = state[4];
    let mut f = state[5];
    let mut g = state[6];
    let mut h = state[7];
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_names_one_owner_repo_and_ref() {
        let spec = Spec::parse("pkg:acme/prices@v1").unwrap();
        assert_eq!(spec.owner, "acme");
        assert_eq!(spec.repo, "prices");
        assert_eq!(spec.reference, "v1");
        assert_eq!(spec.key(), "pkg:acme/prices@v1");
        let nested = Spec::parse("pkg:acme/shop/lib/prices@1.2.3").unwrap();
        assert_eq!(nested.subpath.as_deref(), Some("lib/prices"));
        assert_eq!(nested.key(), "pkg:acme/shop/lib/prices@1.2.3");
    }

    #[test]
    fn a_path_cannot_carry_a_folder_a_command_or_a_builtin() {
        for path in [
            "pkg:",
            "pkg:acme",
            "pkg:acme/prices",
            "pkg:acme/prices@",
            "pkg:-acme/prices@v1",
            "pkg:acme/-prices@v1",
            "pkg:acme/prices@-v1",
            "pkg:../acme/prices@v1",
            "pkg:acme/../prices@v1",
            "pkg:acme/prices/../secret@v1",
            "pkg:acme/prices@../v1",
            "pkg:acme/prices@v1/../../etc",
            "pkg:acme/prices@v1 --upload-pack=evil",
            "pkg:acme/prices@v1\n",
            "pkg:acme/prices@v1 ",
            "pkg:acme/prices@v1?x=1",
            "blasto:stripe",
            "rust:slug@0.1",
            "pkg:acme/prices@HEAD@{1}",
        ] {
            let problem = Spec::parse(path).unwrap_err();
            assert!(!problem.contains("/tmp"), "{path}");
            assert!(!problem.contains("evil"), "{path}");
            assert!(!problem.contains("secret"), "{path}");
        }
        assert!(Spec::parse(&format!("pkg:{}/repo@v1", "a".repeat(40))).is_err());
    }

    #[test]
    fn sha256_matches_the_empty_and_abc_vectors() {
        assert_eq!(
            Sha256::new().finish(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let mut hasher = Sha256::new();
        hasher.update(b"abc");
        assert_eq!(
            hasher.finish(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_manifest_entry_accepts_quotes_and_inline_comments() {
        for (name, text) in [
            ("double", "entry = \"lib.blasto\" # package entry\n"),
            ("single", "entry = 'lib.blasto'\n"),
        ] {
            let root = env::temp_dir().join(format!(
                "blasto toml {} {} {name}",
                std::process::id(),
                text.len()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir(&root).unwrap();
            fs::write(root.join("blasto.toml"), text).unwrap();
            fs::write(
                root.join("lib.blasto"),
                "export function price(): u32 { return 1; }\n",
            )
            .unwrap();
            assert_eq!(toml_entry(&root).unwrap().as_deref(), Some("lib.blasto"));
            assert_eq!(find_entry(&root, None).unwrap(), "lib.blasto");
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[cfg(feature = "bundled-sdk")]
    #[test]
    fn the_offline_sdk_loads_a_cached_pin_and_refuses_a_missing_checkout() {
        let root = env::temp_dir().join(format!("blasto sdk pkg {}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let project = root.join("app");
        let cache = root.join("cache");
        fs::create_dir_all(&project).unwrap();
        let commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let checkout = cache.join("src").join("acme").join("prices").join(commit);
        fs::create_dir_all(checkout.join("src")).unwrap();
        fs::write(
            checkout.join("src/lib.blasto"),
            "export function price(): u32 { return 6; }\n",
        )
        .unwrap();
        fs::write(
            project.join("main.blasto"),
            "import { price } from \"pkg:acme/prices@v1\";\nfunction main(): void { console.log(price()); }\n",
        )
        .unwrap();
        let hash = package_hash(&checkout).unwrap();
        fs::write(
            project.join("blasto.lock"),
            format!(
                "{{\n  \"version\": 1,\n  \"packages\": {{\n    \"pkg:acme/prices@v1\": {{\n      \"commit\": \"{commit}\",\n      \"sha256\": \"{hash}\",\n      \"entry\": \"src/lib.blasto\"\n    }}\n  }}\n}}\n"
            ),
        )
        .unwrap();
        configure(Some(cache.clone()), false);
        let mut session = Session::open(&project.join("main.blasto")).unwrap();
        session.resolve("pkg:acme/prices@v1").unwrap();
        fs::remove_dir_all(&checkout).unwrap();
        let mut session = Session::open(&project.join("main.blasto")).unwrap();
        let error = session.resolve("pkg:acme/prices@v1").unwrap_err();
        assert!(
            error
                .message()
                .contains("offline SDK cannot download packages"),
            "{}",
            error.message()
        );
        let _ = fs::remove_dir_all(&root);
    }
}
