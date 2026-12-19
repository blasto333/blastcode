# Helper writing examples

Each file has 12 writing requests in the format of [text-train.json](../../text-train.json). Each request names the helper to call from `main`. Its result determines what the program prints. The three cases supply command-line arguments in order and give the exact output before the final newline.

- `pure.json` covers calculations, loops and passing one helper's answer to another.
- `namespaces.json` includes helpers with the same short name in different namespaces.
- `text.json` covers trimming, splitting, quoting, ASCII case and Unicode characters.
- `decisions.json` includes boundary values, ties and invalid input.

## Verification

On Linux, all 48 programs passed `blasto check`. The compiler reported `main` as a direct caller of all 56 helpers. All 144 cases passed on native Linux and all 144 passed on WASI.

To repeat the execution checks, build the source CLI with `cargo build --release --locked`. Use Node.js 22 or later and install the Rust `wasm32-wasip1` target. From the repository root, call the [verifier](../../verify_data.py) on these files only. Its full command also reads evaluation data.

```sh
python3 -I - <<'PY'
from pathlib import Path
from runpy import run_path
from tempfile import TemporaryDirectory

base = Path("benchmarks/open-model").resolve()
tools = run_path(str(base / "verify_data.py"))
cli = Path("target/release/blasto").resolve()
for path in sorted((base / "training-v2/helpers").glob("*.json")):
    cases = 0
    for task in tools["rows"](path):
        with TemporaryDirectory() as folder:
            cases += tools["verify"](cli, task, Path(folder))
    print(path.name, cases, "cases per target")
PY
```

These files are training inputs only. Training, checking for overlap with evaluation data and measuring model performance remain separate work.
