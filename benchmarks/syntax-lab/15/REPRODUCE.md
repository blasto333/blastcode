# Reproduce the comparison

## Check the saved observations without a model

Use the [measurement snapshot](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a) with this session directory. Use the repository root as the working directory and a clean Linux checkout. The run used Blasto 0.4.0 built from this source, Rust 1.88.0 with wasm32-wasip1, Python 3.12.14, Node 24.22.3 and Docker 29.9.2 on x86-64 Debian 13.

```sh
set -eu
d=benchmarks/syntax-lab/15
out=$(mktemp -d)
export BLASTO_SPAN="$out/probe"
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto --version
bash "$d/build_span.sh" "$BLASTO_SPAN"
python3 -B -m unittest discover -s "$d"
python3 -I -B "$d/study.py" plan > "$out/plan.json"
cmp "$d/protocol.json" "$out/plan.json"
python3 -I -B "$d/report.py" "$d/data" > "$out/results.json"
cmp "$d/results.json" "$out/results.json"
```

The probe reads only syntax from standard input. Its temporary build replaces the entry point in an archive of the pinned source. It uses the unchanged compiler frontend to locate the helper's result, first with an equal-length mask for `?body` and then in each candidate. The compiler never builds the translated program in this step. The stock CLI diagnoses every hole in a separate temporary file.

The plan contains SHA-256 digests of source bytes, broken bytes, expected behavior and actual request objects. JSON digests use sorted keys, compact separators and UTF-8 without ASCII escaping. Behavior is the ordered list of argument arrays and expected strings before the final LF. The scorer joins replies with observations by exercise and arm, verifies request and candidate digests, then compares each pair of outputs to the saved input case. A null output indicates failed or absent execution. Inspect the error list for details.

## Optional fresh measurement

Only use a private, disposable research environment. Do not run inference in CI. Follow the [existing model setup](../../open-model/README.md#how-to-repeat-the-run) for the exact GGUF and llama.cpp archive hashes. Use a single local untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M server with no tools or files attached. The measured server used build b8076 (d61290111), CPU only, four threads, one slot, 4,096 context tokens and loopback port 18437. Requests disable prompt reuse. Use fresh files and the original frozen plan. Do not replace the saved records or tune on the same cases.

```sh
python3 -I -B "$d/study.py" collect primary "$out/primary.jsonl"
python3 -I -B "$d/study.py" collect controls "$out/controls.jsonl"
```

Review the raw JSON lines before processing them. Refuse unsafe submissions. The measurement uses only short, inspected Blasto programs with no side effects beyond printing. Never run the replies directly. Reading answers are plain predictions. Each code reply receives at most one outer fence removal. The expression arm cannot return a declaration. The function arm must preserve even the indentation and the closing brace outside the result. Frozen syntax filters in [span.py](span.py) reject attempts before any build.

## Replay execution in disposable containers

Inspect the tools and the [worker](worker.cjs) first. The preparation step imports a minimal image from local trusted tool files. It assumes the Debian paths in [box.py](box.py), the local Docker socket and a dedicated scratch image tag. No registry pulls or host mounts are used. Each checked program gets an offline container, read-only root, cleared environment, unprivileged UID, no capabilities, a 256 MiB temporary filesystem and hard per-process limits. The CPU limit is 30 seconds, address space 2 GiB, output capture 64 KiB and file size 16 MiB. Builds time out after 20 seconds and runs after 3 seconds. The outer worker times out after 90 seconds. Docker provides the boundary for both native and Node WASI runs.

```sh
python3 -I -B "$d/box.py" prepare
python3 -I -B "$d/execute.py" references
python3 -I -B "$d/execute.py" primary "$out/primary.jsonl"
python3 -I -B "$d/execute.py" controls "$out/controls.jsonl"
```

Each preview prints the exact proposed sources and a review digest. Only after inspecting a batch, repeat its command with `--reviewed DIGEST --out "$out/STAGE.runs.jsonl"` using that digest and stage name. Inspect the writing correction batch separately, even when empty.

```sh
python3 -I -B "$d/execute.py" corrections "$out/controls.jsonl" "$out/controls.runs.jsonl"
python3 -I -B "$d/report.py" "$out" --primary-only
```

Run the reserved `repeat` stage only if the primary report calls for it and the scope check holds. Use the same collection and inspection procedure. Record the manual loop and helper audit in `$out/requirements.json` by task ID and source digest. For an exact replay, reuse the reviewed entries only for identical sources. Run `python3 -I -B "$d/report.py" "$out"` to score all observations. The spelling comparison uses one attempt per arm. The writing correction batch uses only simultaneous compiler suggestions on a fresh copy, with no model retry.
