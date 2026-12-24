# Blasto Desktop

See how long your computer has been running and jot down a quick note.
The app opens a dark dashboard in your browser. Use the sun to switch themes,
press Enter to save a note and use the trash button to delete it. System
details update every five seconds. Refresh reloads both panels.

Blasto reads the workspace and clock, makes note IDs and handles the main
loop. Rust blocks use `tiny_http` for local requests, `serde_json` for JSON,
and `sysinfo` for uptime. The host opens the browser. No AI or remote service
is involved. The first build needs Cargo and access to the Rust packages.
Use Rust 1.88 or later and this source checkout for the compiler changes.
Run the commands below from the repository root with Cargo's default target folder.

## Linux

Install Rust and a native C linker. For automatic opening install `xdg-open`
(usually in `xdg-utils`). The executable includes the page.

```sh
cargo build --release --locked
target/release/blasto build examples/apps/desktop-app/main.blasto -o desktop-app
./desktop-app
```

On a headless machine run `./desktop-app --port 9000 --no-open`. Visit
`http://127.0.0.1:9000/` on that machine or forward the port over SSH.
`--port 0` asks the system for a free port and prints the address it opened.

## Windows

In PowerShell with Rust and Visual Studio Build Tools for C++ installed,
build the x64 MSVC version.

```powershell
cargo build --release --locked
rustup target add x86_64-pc-windows-msvc
.\target\release\blasto.exe build --target x86_64-pc-windows-msvc examples/apps/desktop-app/main.blasto -o desktop-app.exe
.\desktop-app.exe
```

For GNU, use an x64 MinGW-w64 toolchain with its linker on PATH.

```powershell
rustup target add x86_64-pc-windows-gnu
.\target\release\blasto.exe build --target x86_64-pc-windows-gnu examples/apps/desktop-app/main.blasto -o desktop-app.exe
.\desktop-app.exe --no-open --port 9000
```

## macOS

Install Rust and the Xcode command line tools. Build for the current Mac.

```sh
cargo build --release --locked
target/release/blasto build examples/apps/desktop-app/main.blasto -o desktop-app
./desktop-app
```

Stop the terminal copy with Ctrl+C before opening this local, unsigned app bundle.

```sh
app="Blasto Desktop.app"
mkdir -p "$app/Contents/MacOS"
cp examples/apps/desktop-app/Info.plist "$app/Contents/"
install -m 755 examples/apps/desktop-app/launch desktop-app "$app/Contents/MacOS/"
open "$app"
```

The launcher uses `~/Library/Application Support/Blasto Desktop` for the
workspace. Quit the bundled server in Activity Monitor by selecting
`desktop-app`. Closing a browser tab leaves the server running.

## Try the local API

The default address is `http://127.0.0.1:8765/`. To use a webview, start
the app with `--no-open` and load that exact address in the webview.
Keep navigation local. Stop a terminal server with Ctrl+C.

```sh
curl http://127.0.0.1:8765/api/metrics
curl -H 'Content-Type: application/json' -d '{"text":"Buy tea"}' http://127.0.0.1:8765/api/notes
curl http://127.0.0.1:8765/api/notes
```

POST returns the saved note. Replace ID in
`curl -X DELETE http://127.0.0.1:8765/api/notes/ID` with its `id`.
Metrics include Unix time and uptime in seconds, the computer and account
names, OS, top-level file count, workspace path and number of saved notes.

Run one copy per workspace. Terminal launches use the current directory.
Notes live in `.blasto-notes.json` there, up to 2,000 characters each and
1 MiB total. The file is plain text. Other local programs can use the API
without a password, so keep secrets out of notes.

## Check the app

```sh
target/release/blasto check examples/apps/desktop-app/main.blasto
target/release/blasto test examples/apps/desktop-app/main.blasto
```
