# Common Room

Open two tabs and join under different names. Send a message in the lobby.
It appears in both tabs within a couple of seconds. Switch one tab to Music
or Books to start a separate conversation.

## Run locally

This example uses the source preview. From the repository root, with Rust,
Cargo and a native linker installed, run the following commands. The first
build downloads dependencies.

```sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --release --locked
app=examples/apps/realtime-chat/src/main.blasto
"$CARGO_TARGET_DIR/release/blasto" check "$app"
"$CARGO_TARGET_DIR/release/blasto" test "$app"
"$CARGO_TARGET_DIR/release/blasto" build "$app" -o "$CARGO_TARGET_DIR/chat"
mkdir -p "$CARGO_TARGET_DIR/chat-data"
(cd "$CARGO_TARGET_DIR/chat-data" && ../chat)
```

Open <http://127.0.0.1:3032/>. To check the server from another terminal,
run `curl http://127.0.0.1:3032/health`. Expect `{"ok":true}`. Stop the server
with Ctrl+C. To pick a different port, run
`(cd "$CARGO_TARGET_DIR/chat-data" && PORT=4040 ../chat)`.

## How it works

- [main.blasto](src/main.blasto) reads `PORT` with `blasto:env`.
  Posting a name to `/join` creates a random token with `blasto:crypto`.
  The server keeps the name in `blasto:sync` and looks it up when the tab
  posts a token, room and message text to `/send`.
- The server timestamps messages with `blasto:time`. It uses `blasto:fs`
  to save the latest 50 messages per room in plain text files such as
  `chat-lobby.json` in the working directory. Use one server per directory.
  Messages survive a restart. Click **Rejoin** to get a fresh token.
- [page.blasto](src/page.blasto) shows the page. Browser JavaScript polls
  `/feed?room=lobby` every 1.5 seconds while the lobby is open and displays
  names and messages as plain text. [server.blasto](src/server.blasto)
  uses Rust's `tiny_http` for local HTTP requests and replies.

Use synthetic messages on a trusted computer. Anyone who can reach the
server can read all rooms and pick any display name, including a duplicate.
Tokens identify a session only. There are no passwords or private rooms.
