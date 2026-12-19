use std::process::Command;

fn run_cases(target: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_blasto"))
        .args(["test", "tests/text_edges.blasto"])
        .args(target)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn strip_prefix_and_suffix_native() {
    run_cases(&[]);
}

#[test]
#[ignore = "requires the wasm32-wasip1 Rust target and Node.js 22+"]
fn strip_prefix_and_suffix_wasi() {
    run_cases(&["--target", "wasm32-wasip1"]);
}
