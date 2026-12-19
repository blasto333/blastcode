# What does each Blasto program print?

[Try 32 short programs](reading.json). There are eight each on strings (`words`), branches (`choices`), loops (`loops`) and helper functions (`helpers`). Predict every line using only `source` and the command-line arguments in `args`, in order.

Each exercise follows [cards-reading.json](../cards-reading.json). Use `id` to look up the answer. The `expected` string preserves spaces, punctuation and line breaks and omits the final newline that `print` adds.

Keep these exercises for evaluation only. Leave them out of training and prompt examples. Keep predictions separate from the verified answers. The existing `--fresh` option selects the [earlier set](../fresh-reading.json).

## Check the answers locally

All 32 answers matched on native Linux and WASI. The [verifier](../verify_data.py) requires a successful exit, empty stderr and exact UTF-8 output including the final newline.

The commands below check the group sizes and IDs. They also reject repeated programs within this set or across the three training files, ignoring leading and trailing whitespace. They make no model calls.

Review the programs before running them. Start at the repository root with Rust 1.88 or later, a native linker, Python 3 and Node.js 22 or later. Build from source for the [multi-value print preview](../../../docs/language/syntax.md#print-a-label-and-a-number).

```bash
set -e
rustup target add wasm32-wasip1
cargo build --release --locked
cd benchmarks/open-model
python3 -B - <<'PY'
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
from verify_data import rows, verify

cli = Path("../../target/release/blasto").resolve()
tasks = rows("fresh-reading-v2/reading.json")
groups = ("words", "choices", "loops", "helpers")
if Counter(t["group"] for t in tasks) != dict.fromkeys(groups, 8):
    raise ValueError("Expected eight exercises per group")

seen = {t["source"].strip() for f in Path(".").glob("*train.json") for t in rows(f)}
for task in tasks:
    source = task["source"].strip()
    if source in seen:
        raise ValueError(f"Repeated source in {task['id']}")
    seen.add(source)
    with TemporaryDirectory() as tmp:
        verify(cli, task, Path(tmp))
print(f"{len(tasks)} answers matched on native and WASI")
PY
```
