//! `blasto:fs`: files and folders through Rust's own `std::fs`.
use super::{Function, Input, Module};

const PATH: &[Input] = &[Input::Text("path")];
const CONTENT: &[Input] = &[Input::Text("path"), Input::Text("content")];

pub(super) static MODULE: Module = Module {
    name: "fs",
    uses_http: false,
    functions: &[
        Function {
            name: "readBytes",
            rust: "blasto_fs_read_bytes",
            inputs: PATH,
        },
        Function {
            name: "readText",
            rust: "blasto_fs_read_text",
            inputs: PATH,
        },
        Function {
            name: "writeText",
            rust: "blasto_fs_write_text",
            inputs: CONTENT,
        },
        Function {
            name: "appendText",
            rust: "blasto_fs_append_text",
            inputs: CONTENT,
        },
        Function {
            name: "exists",
            rust: "blasto_fs_exists",
            inputs: PATH,
        },
        Function {
            name: "removeFile",
            rust: "blasto_fs_remove_file",
            inputs: PATH,
        },
        Function {
            name: "createDir",
            rust: "blasto_fs_create_dir",
            inputs: PATH,
        },
        Function {
            name: "listDir",
            rust: "blasto_fs_list_dir",
            inputs: PATH,
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("readFile", "readText"),
        ("read", "readText"),
        ("writeFile", "writeText"),
        ("write", "writeText"),
        ("appendFile", "appendText"),
        ("append", "appendText"),
        ("unlink", "removeFile"),
        ("remove", "removeFile"),
        ("mkdir", "createDir"),
        ("readdir", "listDir"),
        ("readDir", "listDir"),
    ],
    // The server adds its own copy of json.rs, so keep this one in a module.
    runtime: concat!(
        "mod blasto_fs_json {\n",
        include_str!("../json.rs"),
        "}\n",
        include_str!("fs.rs.template")
    ),
    offline: include_str!("fs_offline.rs.template"),
    native: include_str!("fs_native.rs.template"),
    crates: "",
    // A Worker has no disk.
    worker: None,
};

// Run the same code that goes into every native program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json as blasto_fs_json;

    include!("fs.rs.template");
    include!("fs_native.rs.template");

    struct Folder(std::path::PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("blasto fs {} {name}", std::process::id());
            let root = std::env::temp_dir().join(name);
            std::fs::create_dir(&root).unwrap();
            Self(root)
        }

        fn path(&self, name: &str) -> String {
            self.0.join(name).to_str().unwrap().to_owned()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_file_can_be_saved_read_and_removed() {
        let folder = Folder::new("save");
        let menu = || folder.path("menu.txt");
        let done = || Ok("OK".to_owned());
        assert_eq!(blasto_fs_exists(menu()), Ok(false));
        assert_eq!(blasto_fs_write_text(menu(), "Tea\n".into()), done());
        assert_eq!(blasto_fs_append_text(menu(), "Cake\n".into()), done());
        assert_eq!(blasto_fs_read_text(menu()), Ok("Tea\nCake\n".into()));
        assert_eq!(blasto_fs_write_text(menu(), "Soup".into()), done());
        assert_eq!(blasto_fs_read_text(menu()), Ok("Soup".into()));
        assert_eq!(
            blasto_fs_append_text(folder.path("new"), "a".into()),
            done()
        );
        assert_eq!(blasto_fs_exists(menu()), Ok(true));
        assert_eq!(blasto_fs_remove_file(menu()), done());
        assert_eq!(blasto_fs_exists(menu()), Ok(false));
    }

    #[test]
    fn a_folder_lists_its_names_in_order() {
        let folder = Folder::new("list");
        for _ in 0..2 {
            let made = blasto_fs_create_dir(folder.path("cafe/menus"));
            assert_eq!(made, Ok("OK".into()));
        }
        for name in ["tea.txt", "cake.txt"] {
            blasto_fs_write_text(folder.path(name), String::new()).unwrap();
        }
        let names = blasto_fs_list_dir(folder.path(""));
        assert_eq!(names, Ok(r#"["cafe","cake.txt","tea.txt"]"#.into()));
        assert_eq!(
            blasto_fs_list_dir(folder.path("cafe/menus")),
            Ok("[]".into())
        );

        let names = blasto_fs_names(vec!["b\"\n".into(), "a\\".into()]);
        assert_eq!(names, Ok(r#"["a\\","b\"\n"]"#.into()));
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let folder = Folder::new("reasons");
        let missing = Err("no file or folder has this path".to_owned());
        assert_eq!(blasto_fs_read_text(folder.path("none")), missing);
        assert_eq!(blasto_fs_list_dir(folder.path("none")), missing);
        assert_eq!(blasto_fs_remove_file(folder.path("none")), missing);
        for path in ["", "a\0b"] {
            assert!(blasto_fs_read_text(path.into()).is_err());
        }

        let large = "x".repeat(BLASTO_FS_LIMIT);
        let file = || folder.path("large");
        assert!(blasto_fs_write_text(file(), large.clone() + "x").is_err());
        assert_eq!(blasto_fs_exists(file()), Ok(false));
        assert!(blasto_fs_write_text(file(), large).is_ok());
        assert!(blasto_fs_read_text(file()).is_ok());
        assert!(blasto_fs_append_text(file(), "x".into()).is_ok());
        let reason = blasto_fs_read_text(file()).unwrap_err();
        assert_eq!(reason, "the file exceeds 1 MiB");
        for bytes in [vec![0xff], b"a\0b".to_vec()] {
            assert!(blasto_fs_text(bytes).unwrap_err().contains("UTF-8"));
        }
    }
}
