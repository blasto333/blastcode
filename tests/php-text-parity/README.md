# Compare PHP 8 strings with imported Blasto

`strlen("é")` counts two UTF-8 bytes. An empty search matches in
`str_contains`, but leaves the subject alone in `str_replace`. These checks
compare 40 answers from PHP with the same calls in native Blasto and WASI.

## Run from the repository root

Use the [development checkout after 0.4.0](../../README.md#install-from-source),
Python 3, PHP 8 CLI and Node.js 22 or later. The released 0.4.0 importer only
handles a smaller set of functions.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto --version
python3 -I tests/php-text-parity/run.py --blasto target/release/blasto
```

If you have the [pinned PHP image](../../examples/migration/compare.py)
cached, you can skip installing PHP and use this command instead of the last line.
Docker runs PHP without network access, mounted files or image pulls.

```sh
python3 -I tests/php-text-parity/run.py --blasto target/release/blasto --docker-php
```

A successful run ends with these lines. Any failed check exits nonzero.

```text
native matched PHP for 40 cases
WASI matched PHP for 40 cases
```

## What the checks cover

- `strlen`, `strtolower` and `strtoupper` check byte counts and ASCII case
  changes with accented letters. PHP runs with the C character locale so
  PHP 8.0 and 8.1 use the same case rules as 8.2 and later.
- `trim` removes spaces, tabs, line feeds, carriage returns, NULs and vertical
  tabs at the edges. Inner whitespace, nonbreaking spaces and form feeds stay.
- `str_contains`, `str_starts_with` and `str_ends_with` check exact matches,
  including empty strings and accents. A composed `é` and an `e` followed by
  a combining accent have different bytes.
- `str_repeat` covers multibyte text, zero repetitions and empty text.
- `str_replace` takes the search, replacement and subject in that order.
  Blasto writes `subject.replaceAll(search, replacement)`. Cases cover deletion, overlapping matches,
  empty searches and calculations in different argument positions.

## Keep inputs local and reviewed

Review [strings.php](strings.php) and the fixed calls and answers in
[run.py](run.py) before running changes. The runner accepts no fixture paths.
It sends only the reviewed functions and a fixed driver to `php -n` over
standard input. It checks each PHP answer and its type, imports a temporary
copy of the functions with `blasto import php --json`, then appends the same
checks to the returned source. After `blasto check`, it runs `blasto test`
on native and `wasm32-wasip1`. No PHP output becomes program code.

One extra example goes only to the importer. Computing both the search and
the subject inside `str_replace` could change their evaluation order during
translation. The importer must refuse it and suggest local variables.
`updateLabel` uses those variables and runs on both targets.

## Verification

PHP 8.4.27 CLI, native Linux x86-64 and WASI agreed on all 40 cases
with the TypeScript-style compiler. The importer rejected the extra example. This covers the reviewed
UTF-8 inputs only. Other PHP versions and arbitrary binary strings remain
untested.
