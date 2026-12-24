//! Resolve a small graph of explicit, local source imports. The frontend owns
//! the grammar. Neither this loader nor the map runs code to discover a module.
use crate::backend::Failure;
use crate::frontend::{self, Import};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 32;
pub(crate) const MAX_FILE: u64 = 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Project {
    pub source: String,
    pub files: Vec<Unit>,
}

#[derive(Debug)]
pub(crate) struct Unit {
    pub path: PathBuf,
    /// Byte range start..end in Project::source, excluding the separator.
    pub start: usize,
    pub end: usize,
    /// First source line of this file in Project::source, starting at one.
    pub line: usize,
    pub imports: Vec<Import>,
    /// Named imports from `blasto:` modules. These never load a file.
    pub std_imports: Vec<Import>,
    /// Imports from Rust crates and libraries. These never load a file either.
    pub rust_imports: Vec<Import>,
    /// Folder that `./` imports in this file must stay inside.
    pub root: PathBuf,
    /// Byte offset in this file just after its last import of any kind.
    pub import_end: usize,
    /// One index into Project::files per import, in source order.
    pub targets: Vec<usize>,
}

impl Project {
    pub fn load(path: &Path, source: String) -> Result<Self, Failure> {
        let base = path.parent().unwrap_or(Path::new(""));
        let mut root = None;
        Self::load_open(path, source, |candidate| {
            // Resolve the entry directory only for a program that has imports.
            let root = match &root {
                Some(root) => root,
                None => {
                    let meta = path.symlink_metadata()?;
                    if !meta.is_file() || linked(&meta) {
                        return Err(Failure::new(
                            "import",
                            "use a regular entry file without links",
                        ));
                    }
                    root.insert(base.join(".").canonicalize()?)
                }
            };
            let relative = candidate
                .strip_prefix(base)
                .map_err(|_| Failure::new("import", "import outside the entry directory"))?;
            read_module(root, relative).map_err(|err| {
                Failure::new(
                    "import",
                    format!("cannot load `{}`: {err}", relative.display()),
                )
            })
        })
    }

    /// Load packages for the whole graph, and read local files through `read`.
    /// The editor uses this so unsaved buffers stay visible beside `pkg:` imports.
    pub fn load_open(
        path: &Path,
        source: String,
        mut read: impl FnMut(&Path) -> Result<String, Failure>,
    ) -> Result<Self, Failure> {
        let base = path.parent().unwrap_or(Path::new(""));
        let mut packages = crate::packages::Session::open(path)?;
        let mut project = Project {
            source: String::new(),
            files: Vec::new(),
        };
        project.visit(
            path.into(),
            source,
            base.to_owned(),
            &mut Vec::new(),
            &mut |unit_root, candidate| {
                if unit_root == base {
                    return read(candidate);
                }
                crate::packages::read_package_module(unit_root, candidate)
            },
            Some(&mut packages),
        )?;
        packages.finish()?;
        Ok(project)
    }

    /// Map supplies its own reader over approved files. Do not probe the
    /// filesystem here, even for a path that the reader cannot find.
    pub fn load_with(
        path: &Path,
        source: String,
        mut read: impl FnMut(&Path) -> Result<String, Failure>,
    ) -> Result<Self, Failure> {
        let mut project = Project {
            source: String::new(),
            files: Vec::new(),
        };
        let root = path.parent().unwrap_or(Path::new("")).to_owned();
        project.visit(
            path.into(),
            source,
            root,
            &mut Vec::new(),
            &mut |_, candidate| read(candidate),
            None,
        )?;
        Ok(project)
    }

    fn visit(
        &mut self,
        path: PathBuf,
        source: String,
        root: PathBuf,
        active: &mut Vec<usize>,
        read: &mut impl FnMut(&Path, &Path) -> Result<String, Failure>,
        mut packages: Option<&mut crate::packages::Session>,
    ) -> Result<usize, Failure> {
        let imports = frontend::imports(&source).map_err(|e| Failure::from(e).at_file(&path))?;
        let import_end = imports.last().map_or(0, |import| import.end);
        let (rust_imports, imports): (Vec<_>, Vec<_>) = imports
            .into_iter()
            .partition(|import| import.rust.is_some());
        let (std_imports, imports): (Vec<_>, Vec<_>) = imports
            .into_iter()
            .partition(|import| import.path.starts_with(crate::stdlib::PREFIX));
        if packages.is_none()
            && imports
                .iter()
                .any(|import| import.path.starts_with(crate::packages::PREFIX))
        {
            return Err(Failure::new(
                "import",
                "package imports need a project folder. Use check, build or run on the entry file",
            )
            .at_file(&path));
        }
        let index = self.files.len();
        let (start, line) = if let Some(last) = self.files.last() {
            let lines = self.source[last.start..last.end]
                .bytes()
                .filter(|&c| c == b'\n')
                .count();
            self.source.push('\n');
            let start = self.source.len();
            self.source.push_str(&source);
            (start, last.line + lines + 1)
        } else {
            // Do not impose the graph limit or copy the buffer for standalone programs.
            if !imports.is_empty() && source.len() > MAX_FILE as usize {
                return Err(too_large().at_file(&path));
            }
            self.source = source;
            (0, 1)
        };
        self.files.push(Unit {
            path,
            start,
            end: self.source.len(),
            line,
            imports,
            std_imports,
            rust_imports,
            root,
            import_end,
            targets: Vec::new(),
        });

        active.push(index);
        for i in 0..self.files[index].imports.len() {
            let unit = &self.files[index];
            let import = &unit.imports[i];
            let here = |error: Failure| {
                error
                    .at_file(&unit.path)
                    .at_line(import.line)
                    .at_column(import.column)
            };
            let (path, next_root) = if import.path.starts_with(crate::packages::PREFIX) {
                let session = packages.as_deref_mut().ok_or_else(|| {
                    here(Failure::new(
                        "import",
                        "package imports need a project folder. Use check, build or run on the entry file",
                    ))
                })?;
                let resolved = session.resolve(&import.path).map_err(here)?;
                (resolved.entry, resolved.root)
            } else {
                let path = resolve(&unit.path, &import.path).map_err(here)?;
                if !inside(&unit.root, &path) {
                    let message = if unit.start == 0 {
                        "import outside the entry directory"
                    } else {
                        "import outside the package folder"
                    };
                    return Err(here(Failure::new("import", message)));
                }
                (path, unit.root.clone())
            };
            // A shared dependency is parsed just once, but a back edge is a cycle.
            let target = if let Some(id) = self
                .files
                .iter()
                .position(|other| same_path(&other.path, &path))
            {
                if self.files[id].path != path {
                    return Err(here(Failure::new(
                        "import",
                        "use the same letter case for each module path",
                    )));
                }
                if active.contains(&id) {
                    return Err(here(Failure::new(
                        "import",
                        format!("import cycle through `{}`", import.path),
                    )));
                }
                id
            } else {
                if self.files.len() >= MAX_FILES {
                    return Err(here(Failure::new(
                        "import",
                        "a program can use at most 32 files",
                    )));
                }
                let text = read(&next_root, &path).map_err(here)?;
                if self.source.len() + 1 + text.len() > MAX_FILE as usize {
                    return Err(here(too_large()));
                }
                self.visit(path, text, next_root, active, read, packages.as_deref_mut())?
            };
            self.files[index].targets.push(target);
        }
        active.pop();
        Ok(index)
    }
}

fn inside(root: &Path, path: &Path) -> bool {
    let mut parts = path.iter();
    root.iter().all(|part| {
        parts
            .next()
            .is_some_and(|other| part.eq_ignore_ascii_case(other))
    })
}

// Compare components so Windows accepts either separator in the entry path.
fn same_path(a: &Path, b: &Path) -> bool {
    let mut parts = b.iter();
    a.iter().all(|part| {
        parts
            .next()
            .is_some_and(|other| part.eq_ignore_ascii_case(other))
    }) && parts.next().is_none()
}

fn too_large() -> Failure {
    Failure::new(
        "import",
        "an imported program can use at most 1 MiB of source",
    )
}

pub(crate) fn resolve(owner: &Path, literal: &str) -> Result<PathBuf, Failure> {
    let invalid = || {
        Failure::new("import", "use a relative path like ./shop/prices.blasto with letters, digits, _ or - in each name")
    };
    let relative = literal.strip_prefix("./").ok_or_else(invalid)?;
    let stem = relative.strip_suffix(".blasto").ok_or_else(invalid)?;
    for part in stem.split('/') {
        if part.is_empty()
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(invalid());
        }
        // Windows treats these as devices even when followed by a file extension.
        let upper = part.to_ascii_uppercase();
        if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || matches!(
                upper.as_bytes(),
                [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
            )
        {
            return Err(invalid());
        }
    }
    // Join individual components to use the same separator for a direct and
    // an indirect import of the same file on Windows.
    let mut resolved = owner.parent().unwrap_or(Path::new("")).to_owned();
    resolved.extend(relative.split('/'));
    Ok(resolved)
}

// Shared by the compiler and the project map. The caller supplies a
// canonical root and must check every directory on the way to the file.
pub(crate) fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.is_symlink()
}

pub(crate) fn read_source(path: &Path) -> io::Result<Vec<u8>> {
    let before = path.symlink_metadata()?;
    if !before.is_file()
        || linked(&before)
        || before.len() > MAX_FILE
        || path.canonicalize()? != path
    {
        return Err(io::Error::other("expected a regular file up to 1 MiB"));
    }
    let file = fs::File::open(path)?;
    let opened = file.metadata()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (before.dev(), before.ino()) != (opened.dev(), opened.ino()) {
            return Err(io::Error::other("source changed during scan"));
        }
    }
    if !opened.is_file() || linked(&opened) || path.canonicalize()? != path {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(io::Error::other("file exceeds 1 MiB"));
    }
    Ok(bytes)
}

pub(crate) fn read_module(root: &Path, relative: &Path) -> io::Result<String> {
    let mut path = root.to_owned();
    for part in relative {
        path.push(part);
        if linked(&path.symlink_metadata()?) {
            return Err(io::Error::other("module paths cannot contain links"));
        }
    }
    String::from_utf8(read_source(&path)?)
        .map_err(|_| io::Error::other("module source must be UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diamond_reads_each_file_once_and_preserves_exact_spans() {
        let entry = "import { left } from \"./lib/a.blasto\";\r\nimport { right } from \"./lib/b.blasto\";\n// π";
        let parent = "import { price } from \"./price.blasto\";\n";
        let leaf = "export function price(): u32 { return 5; }";
        let mut reads = Vec::new();
        let project = Project::load_with(Path::new("src/main.blasto"), entry.into(), |path| {
            reads.push(path.to_owned());
            Ok(if path.ends_with("price.blasto") {
                leaf
            } else {
                parent
            }
            .into())
        })
        .unwrap();
        assert_eq!(
            reads,
            [
                "src/lib/a.blasto",
                "src/lib/price.blasto",
                "src/lib/b.blasto"
            ]
            .map(PathBuf::from)
        );
        assert_eq!(project.files.len(), 4);
        assert_eq!(project.files[0].targets, [1, 3]);
        assert_eq!(project.files[1].targets, [2]);
        assert_eq!(project.files[3].targets, [2]);
        for (i, text) in [entry, parent, leaf, parent].iter().enumerate() {
            let unit = &project.files[i];
            assert_eq!(&project.source[unit.start..unit.end], *text);
            assert_eq!(unit.line, [1, 4, 6, 7][i]);
        }
    }

    #[test]
    fn standard_modules_never_reach_the_file_reader() {
        let entry = concat!(
            "import { get } from \"blasto:http\";\n",
            "import { price } from \"./price.blasto\";\n",
            "import { post } from \"blasto:http\";\n// rest"
        );
        let mut reads = Vec::new();
        let project = Project::load_with(Path::new("main.blasto"), entry.into(), |path| {
            reads.push(path.to_owned());
            Ok("export function price(): u32 { return 5; }".into())
        })
        .unwrap();
        assert_eq!(reads, [PathBuf::from("price.blasto")]);
        assert_eq!(project.files.len(), 2);
        let unit = &project.files[0];
        assert_eq!(unit.imports.len(), unit.targets.len());
        assert_eq!(unit.std_imports.len(), 2);
        assert_eq!(&entry[unit.import_end..], "\n// rest");
    }

    #[test]
    fn path_grammar_has_no_parent_components_or_device_names() {
        let owner = Path::new("main.blasto");
        for name in [
            "",
            ".",
            "other.blasto",
            "/x.blasto",
            "../x.blasto",
            "./../x.blasto",
            "./x/../y.blasto",
            "./x/./y.blasto",
            ".//x.blasto",
            "./x//y.blasto",
            "./x\\y.blasto",
            "./x:part.blasto",
            "./.blasto",
            "./x.BLASTO",
            "./x.js",
            "./aux.blasto",
            "./COM3/x.blasto",
            "./NuL.blasto",
            "./room one.blasto",
            "./é.blasto",
            "https://example.test/x.blasto",
        ] {
            assert!(resolve(owner, name).is_err(), "{name}");
        }
        assert_eq!(
            resolve(owner, "./room-1/fee_2.blasto").unwrap(),
            Path::new("room-1/fee_2.blasto")
        );
    }

    #[test]
    fn back_edges_and_inconsistent_spelling_fail_before_another_read() {
        for name in ["main", "Main"] {
            let mut reads = 0;
            let failed = Project::load_with(
                Path::new("main.blasto"),
                "import { price } from \"./price.blasto\";".into(),
                |_| {
                    reads += 1;
                    Ok(format!(
                        "// fee\n  import {{ fee }} from \"./{name}.blasto\";"
                    ))
                },
            )
            .unwrap_err();
            assert_eq!(reads, 1);
            let message = failed.display(Path::new("main.blasto"));
            assert!(message.contains("price.blasto:2:3"), "{message}");
        }
    }

    #[test]
    fn graph_limits_count_entry_and_separators() {
        let path = Path::new("main.blasto");
        let import = |i| format!("import {{ price }} from \"./fee{i}.blasto\";");
        let chain = |count| {
            let mut reads = 0;
            Project::load_with(path, import(1), |_| {
                reads += 1;
                assert!(reads < MAX_FILES);
                Ok(if reads + 1 == count {
                    String::new()
                } else {
                    import(reads + 1)
                })
            })
        };
        assert_eq!(chain(MAX_FILES).unwrap().files.len(), MAX_FILES);
        assert!(chain(MAX_FILES + 1).is_err());
        let remaining = MAX_FILE as usize - import(1).len() - 1;
        assert!(Project::load_with(path, import(1), |_| Ok(" ".repeat(remaining))).is_ok());
        assert!(Project::load_with(path, import(1), |_| Ok(" ".repeat(remaining + 1))).is_err());
        let oversized = format!("{}{}", import(1), " ".repeat(MAX_FILE as usize));
        let error = Project::load_with(path, oversized, |_| unreachable!()).unwrap_err();
        assert!(error.message().contains("1 MiB"));
        assert!(
            Project::load_with(path, " ".repeat(MAX_FILE as usize + 1), |_| unreachable!()).is_ok()
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_file_and_directory_links_even_when_they_lead_inside_the_root() {
        use std::os::unix::fs::symlink;
        let dir = crate::backend::Scratch::new(&std::env::temp_dir()).unwrap();
        let root = dir.0.canonicalize().unwrap();
        let source = root.join("price.blasto");
        fs::write(&source, "export function price(): u32 { return 5; }").unwrap();
        symlink(&source, root.join("fee.blasto")).unwrap();
        symlink(&root, root.join("linked")).unwrap();
        for path in ["fee.blasto", "linked/price.blasto"] {
            assert!(read_module(&root, Path::new(path)).is_err());
        }
        assert!(read_module(&root, Path::new("price.blasto")).is_ok());
    }
}
