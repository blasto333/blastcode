# Checking the comparison

## Recount without running replies

Use Python 3.12 from this directory on the session branch.

```sh
python3 -B freeze.py
python3 -B test_study.py
python3 -B report.py
```

[protocol.json](protocol.json) pins the files, methods and decision rule. The hashes cover the text of each typed program, the JSON list of input and expected output pairs, and each complete request. JSON hashes use UTF-8, sorted keys, literal Unicode and no extra spaces. The [request builder](study.py) reconstructs each request. The written prompt uses the task description alone. The reading prompt contains the program and named arguments. The repair prompt contains the damaged program. The example about age comes from [reading.txt](../../open-model/contexts/reading.txt) and the example about pages comes from [cards.txt](../../open-model/contexts/cards.txt).

- [records.jsonl](records.jsonl) holds raw replies and server usage. Treat all generated text as untrusted data. The slash-separated key identifies the skill, exercise and language. For example, the two exercises named `woodshop` have different inputs and requirements.
- [evidence.jsonl](evidence.jsonl) records the executed control and, where relevant, the reviewed model answer and any reviewed compiler edit. The repair control is the broken source. Its intact counterpart is the writing control. The review hash covers extracted source, the program hash covers the complete file with its CLI adapter. A review marked `ok` clears the safety and structural checks only. The build and behavior checks still apply. A safe structural rejection can be measured but cannot pass.
- Build arrays list exit codes in order and stop on failure. Run arrays list exit code, exact stdout and stderr for every case in original order. For Blasto the native cases come first, followed by all WASI cases. The scorer counts a case once. For each other language there is one runtime. Python build means byte compilation. Python annotations do not perform static checking.
- [tokens.json](tokens.json) lists two counts per reference in order, first typed functions, then complete executable source. The difference includes argument loading and conversion. It excludes common run commands and toolchains. The project compiler generates the Blasto CLI adapter, so there is no extra Blasto source. The reference costs do not predict how well a model could write its own driver.
- [results.json](results.json) contains the paired differences by ID, totals and individual scores. Each family has eight related cases. First answers have no diagnostic or retry. A compiler suggestion is only eligible on a rejected Blasto writing build or the broken Blasto repair control. An accepted first writing build carries forward unchanged. A model repair starts independently from the broken control, never from the compiler edit.

## Repeat locally

Keep the model outside the repository. Use Linux x86-64, Rust 1.88.0 including `wasm32-wasip1`, Node 24.22.3, Python 3.12.14 and a fresh local Docker environment. From the repository root, confirm the compiler and data match [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a).

```sh
set -eu
lab=benchmarks/syntax-lab/16
git diff --exit-code 900e0cbce6f309ec62406faf692cfc38e03b9f2a -- src Cargo.toml Cargo.lock benchmarks/open-model tests/wasi.mjs
cargo build --release --locked
target/release/blasto --version
work=$(mktemp -d)
npm install --prefix "$work" --ignore-scripts typescript@5.9.3
bash "$lab/prepare.sh" "$work/node_modules/typescript"
cd "$lab"
python3 -B test_isolate.py -v
python3 -B freeze.py
```

[prepare.sh](prepare.sh) creates a local tool image and volume once. It copies the compiler, runtime and standard libraries. Review the source materials and [isolation code](isolate.py) first. Use a fresh disposable environment with the local Docker socket. Each candidate runs in a separate offline container without a checkout, user files, Docker socket, configured proxy or credentials. Tools and sources are read-only. Builds and each run use different unprivileged users. Only the worker can change users. The scratch filesystem is 64 MiB. Each child has a 1.5 GiB address space limit, 128 file descriptors, a 48-process per-user limit and 15 seconds per build or 3 seconds per run. Output over 64 KiB fails. The rootless daemon here has no aggregate cgroup limit.

```sh
python3 -B execute.py controls "$work/controls"
```

To replay the saved answers without a model, split the records into a fresh directory.

```sh
python3 -B - "$work/responses" <<'PY'
import sys
from pathlib import Path
from review import file, journal
from freeze import encoded
out = Path(sys.argv[1])
out.mkdir()
for key, reply in journal(Path("records.jsonl")).items():
    file(out, key).write_text(encoded(reply) + "\n")
PY
```

For a **new independent run** skip that split and use a different empty directory. Start the [pinned server](../../open-model/README.md#how-to-repeat-the-run) with its published command, exact file hashes and no adapter. Keep the one local slot on loopback. Hardware changes can affect answers. These commands are opt-in and stay outside CI.

```sh
python3 -B infer.py --generate "$work/responses"
python3 -B infer.py --tokenize > "$work/tokens.json"
cmp tokens.json "$work/tokens.json"
```

Inspect each answer before compilation. Compare each repair to its intact control, including whitespace. Check entry types and order, required helper signatures, purity, use of results, real loops and the absence of unrelated operations. Keep unsupported or unsafe code out of execution. Mark every pending verdict in the new journal as `ok`, `reject` for a safe structural failure or `unsafe` with a reason for each failure. Keep keys and source hashes intact.

```sh
python3 -B review.py "$work/responses" "$work/reviewed.jsonl"
```

Only after that review, run the first answers and inspect any compiler suggestions the same way.

```sh
python3 -B execute.py answers "$work/answers" --responses "$work/responses" --reviewed "$work/reviewed.jsonl"
python3 -B review.py "$work/responses" "$work/edits.jsonl" --suggestions "$work/controls" "$work/answers"
```

Only after reviewing changed copies, run the last step in a disposable copy of this directory in the checkout. Packing replaces the three local result files. It never updates the frozen plan or cases.

```sh
python3 -B execute.py corrections "$work/corrections" --responses "$work/responses" --reviewed "$work/edits.jsonl" --suggestions "$work/controls" "$work/answers"
python3 -B report.py --pack "$work"
```
