# Helper writing examples

Each file has 12 writing requests in the format of [text-train.json](../../text-train.json). Each request names the helper to call from `main`. Its result determines what the program prints. The three cases supply command-line arguments in order and give the exact output before the final newline.

- `pure.json` covers calculations, loops and passing one helper's answer to another.
- `namespaces.json` includes helpers with the same short name in different namespaces.
- `text.json` covers trimming, splitting, quoting, ASCII case and Unicode characters.
- `decisions.json` includes boundary values, ties and invalid input.

## Verification

On Linux, all 48 programs passed `blasto check`. The compiler reported `main` as a direct caller of all 56 helpers. All 144 cases passed on native Linux and all 144 passed on WASI.

Use Rust 1.88 or later, a native linker, Python 3.9 or later and Node.js 22 or later. Review any changes to the programs before running them. Run these commands from the repository root.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I benchmarks/open-model/training-v2/helpers/verify.py
```

The [offline verifier](verify.py) reads only the four training files. It checks that each program defines a helper, that each helper returns a value without side effects and is named in the request, and that `blasto doc --affected` lists `main` as a direct caller. It then uses the [common execution checks](../../verify_data.py) to compare exact output on both targets. To use an existing compiler, pass `--blasto path/to/blasto` to the verifier.

These files are training inputs only. Training, checking for overlap with evaluation data and measuring model performance remain separate work.
