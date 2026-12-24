# Blasto for VS Code and Cursor

Open a `.blasto` file to see highlighted code. Hover over a function, start typing its name for completions or press F12 on a call to find its definition. Open the Problems panel to see diagnostics. BlastoSpec files (`.blastospec`) get JSON highlighting and diagnostics only. The server checks specs up to 64 KiB. It marks syntax errors inline and reports schema errors at the start of the file.

## Install the source preview

Use a trusted checkout and a desktop editor compatible with VS Code 1.82 or later. The extension needs a local Blasto build with the `lsp` command. The VSIX includes the language client. Build the compiler separately from the repository root with Rust, Node.js 22 and npm installed.

```sh
cargo build --release --locked
target/release/blasto --version
target/release/blasto --help
cd editors/vscode
npm ci
npx --yes @vscode/vsce@3.6.2 package --out blasto.vsix
```

In VS Code or Cursor, run **Extensions: Install from VSIX...** in the Command Palette and select `editors/vscode/blasto.vsix`. Alternatively, from the extension directory, run `code --install-extension blasto.vsix` or `cursor --install-extension blasto.vsix`.

In User Settings, set `blasto.executablePath` to the absolute path of the executable you just built. On Windows use `blasto.exe`. For example, on Linux your settings JSON might contain

```json
{
  "blasto.executablePath": "/home/sam/blasto/target/release/blasto"
}
```

The default is `blasto` on the editor's PATH. Run **Developer: Reload Window** after changing the setting. Open `examples/market/main.blasto` and try F12 on a call to `apples`.

## How it works

In a trusted workspace, opening either file type starts `blasto lsp` over standard input and output. The client sends the full text of open files on changes, including unsaved edits. The server advertises the available features. If the server fails to start, check that the configured executable lists `lsp` in its help and look for Blasto in the Output panel.
