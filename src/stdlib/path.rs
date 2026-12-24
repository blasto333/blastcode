//! `blasto:path`: file paths as text, through Rust's own `std::path`.
use super::{Function, Input, Module, WorkerHost};

const PATH: &[Input] = &[Input::Text("path")];

pub(super) static MODULE: Module = Module {
    name: "path",
    uses_http: false,
    functions: &[
        Function {
            name: "join",
            rust: "blasto_path_join",
            inputs: &[Input::Text("base"), Input::Text("child")],
        },
        Function {
            name: "dirname",
            rust: "blasto_path_dirname",
            inputs: PATH,
        },
        Function {
            name: "basename",
            rust: "blasto_path_basename",
            inputs: PATH,
        },
        Function {
            name: "extension",
            rust: "blasto_path_extension",
            inputs: PATH,
        },
        Function {
            name: "normalize",
            rust: "blasto_path_normalize",
            inputs: PATH,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("extname", "extension"),
        ("parent", "dirname"),
        ("fileName", "basename"),
        ("resolve", "normalize"),
    ],
    runtime: include_str!("path.rs.template"),
    // A path is only text here, so tests can use the real code.
    offline: include_str!("path_native.rs.template"),
    native: include_str!("path_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("path_worker.rs.template"),
        javascript: include_str!("path_worker.mjs.template"),
    }),
};

// Run the same code that goes into every native program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("path.rs.template");
    include!("path_native.rs.template");

    // Windows puts a backslash between folders.
    fn local(path: &str) -> String {
        path.replace('/', std::path::MAIN_SEPARATOR_STR)
    }

    #[test]
    fn each_part_of_a_path_has_a_name() {
        for (path, folder, name, extension) in [
            ("cafe/menu.txt", "cafe", "menu.txt", "txt"),
            ("/cafe/menus/", "/cafe", "menus", ""),
            ("a//b/c.tar.gz", "a/b", "c.tar.gz", "gz"),
            ("./menu", ".", "menu", ""),
            ("menu.", ".", "menu.", ""),
            (".env", ".", ".env", ""),
            ("../menu.txt", "..", "menu.txt", "txt"),
            ("/menu", "/", "menu", ""),
            ("..", ".", "", ""),
            ("/", "/", "", ""),
            ("", ".", "", ""),
        ] {
            assert_eq!(
                blasto_path_dirname(path.into()),
                Ok(local(folder)),
                "{path}"
            );
            assert_eq!(blasto_path_basename(path.into()), Ok(name.into()), "{path}");
            assert_eq!(blasto_path_extension(path.into()), Ok(extension.into()));
        }
    }

    #[test]
    fn a_child_goes_inside_its_base() {
        let join = |base: &str, child: &str| blasto_path_join(base.into(), child.into());
        assert_eq!(join("cafe", "menu.txt"), Ok(local("cafe/menu.txt")));
        assert_eq!(join("cafe/", "menu.txt"), Ok("cafe/menu.txt".into()));
        assert_eq!(join("", "menu.txt"), Ok("menu.txt".into()));
        assert_eq!(join("cafe", ""), Ok(local("cafe/")));
        assert_eq!(join("cafe", "/menu.txt"), Ok("/menu.txt".into()));
        assert!(join("cafe", "a\0b").is_err());
    }

    #[test]
    fn dots_are_worked_out_without_a_disk() {
        for (path, clean) in [
            ("cafe/./menus/../menu.txt", "cafe/menu.txt"),
            ("./menu.txt", "menu.txt"),
            ("a/../../b", "../b"),
            ("../../a", "../../a"),
            ("/../a//b/", "/a/b"),
            ("a/..", "."),
            ("/", "/"),
            ("", "."),
        ] {
            assert_eq!(
                blasto_path_normalize(path.into()),
                Ok(local(clean)),
                "{path}"
            );
        }
    }
}
