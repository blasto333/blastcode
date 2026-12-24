# blastokit

Find a line in a file, turn a table into JSON or save a link for later.
Everything runs locally. These commands use the native compiler from this
source preview.

From the repository root, build the tool and open its help.

```sh
cargo build --release --locked
target/release/blasto build examples/apps/devtools-cli/main.blasto -o blastokit
./blastokit --help
```

Running `./blastokit` or `./blastokit help` shows the same guide.
An unknown command or wrong argument count shows help and exits with status 2.

## Find a drink and convert the menu

Look for lines that start with T. The header counts as line 1.

```sh
work=$(mktemp -d)
printf 'drink,price\nTea,2\n' > "$work/menu.csv"
./blastokit search '^T' "$work/menu.csv"
```

```output
2: Tea,2
```

With no matches, the tool prints nothing. To see the same menu as JSON,
give the output format first. Each CSV column becomes a field and its
value stays text.

```sh
./blastokit convert json "$work/menu.csv"
```

```output
[
  {
    "drink": "Tea",
    "price": "2"
  }
]
```

The file extension selects the input format. Use `.csv`, `.json`, `.yaml`,
`.yml` or `.toml`. Choose `json` for a readable copy of a JSON file,
`csv` for a list of flat records or `toml` for an object. Try `yaml`
to turn a small settings file into YAML.

```sh
printf 'tea = 2\n' > "$work/menu.toml"
./blastokit convert yaml "$work/menu.toml"
```

```output
tea: 2
```

## Check the contents of a file

The first line is a SHA-256 fingerprint. The second encodes the whole file
in Base64, so use a small file you can safely show. The last counts bytes.
The command reads text and binary files up to 1 MiB.

```sh
printf abc > "$work/note"
./blastokit hash "$work/note"
```

```output
SHA-256  ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
Base64   YWJj
Bytes    3
```

Pack UTF-8 text as gzip encoded in Base64. The second command prints the
unpacked text followed by a newline.

```sh
./blastokit gzip "$work/note" > "$work/note.gz.b64"
./blastokit gunzip "$work/note.gz.b64"
```

```output
abc
```

## Save a link

By default, links live in `.blastokit-bookmarks.json` in the current
directory. Use the temporary directory from above to try clearing the list
without touching your usual bookmarks.

```sh
export BLASTOKIT_DIR="$work"
./blastokit bookmark add https://example.org
./blastokit bookmark list
```

The UTC time will vary. A sample run looks like this.

```output
Bookmark saved.
2026-12-24T08:52:43.958Z  https://example.org
```

Clear removes the whole bookmark file in the chosen directory.

```sh
./blastokit bookmark clear
./blastokit bookmark list
unset BLASTOKIT_DIR
```

```output
Bookmarks cleared.
No bookmarks.
```

## Check the example

```sh
target/release/blasto check examples/apps/devtools-cli/main.blasto
target/release/blasto test examples/apps/devtools-cli/main.blasto
```
