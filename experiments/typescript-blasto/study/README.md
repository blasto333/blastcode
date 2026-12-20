# Run the matched study

This is an evaluation set. Keep the questions, answers, repairs and model replies **out of training**. The study runs locally on CPU without accounts, tokens, paid endpoints or adapters. No model runs in public CI.

## Design

The [separate plain-output study](https://github.com/blasto333/blasto/tree/7c31087ed15a02d6de6a5a1f2126be862e07703e/benchmarks/open-model/plain) includes an earlier non-loop spelling experiment. We reuse its Qwen and 360M SmolLM2 pins and its conventions for reading outputs, checking programs and limiting generation. This directory has its own tasks, parser, commands and output. It does not import that branch or modify its files. The third family and the size range differ. Do not pool these results.

[Commit 3ea46d0](https://github.com/blasto333/blasto/commit/3ea46d03b5d0e4486289bd946ace329fa48f0806) froze the study before inference. [tasks.py](tasks.py) renders three matched versions of 32 new tasks for each skill. Every group of eight covers arithmetic, decisions, text or iteration. Reading supplies one program and named inputs. Writing supplies an English requirement and ordered parameter names and types. Repairs supply a buggy program and the number of the one line to replace. Hidden solutions and test outputs stay outside requests. All three versions get equivalent examples and library hints in [collect.py](collect.py).

| Arm | Source | Calls |
| --- | --- | --- |
| current | Current Blasto | Blasto |
| syntax | TypeScript-style subset | Blasto |
| familiar | Same subset | Familiar methods and console.log |

There is one fresh chat per task and arm, one reply and no feedback. Temperature 0, seed 42, 2,048 tokens per slot, limits of 64 answer tokens to read, 384 to write and 64 to repair. A model sees each skill in the order above by task type (read, write, repair). Within each skill, the first arm rotates by model as defined in `trials`. Prefix caching is enabled. Latencies overlap with eight requests in flight. Batch time is the wall time for all 32 requests including local HTTP and prompt processing, excluding startup, review, builds and tests. Record both token counts from the server. Greedy decoding with concurrent batches can still vary across runs.

## Check without a model

First follow the [build instructions](../README.md). Use Linux x86-64, Python 3.12, glibc, libseccomp 2.5+, Node 22.2+ and permission to create user and network namespaces. From this directory run

```sh
python3 -B collect.py verify manifest.json
python3 -B test_study.py
python3 -B isolate.py
out=$(mktemp -d)
python3 -B score.py --references --jobs 3 > "$out/references.jsonl"
```

Verification reconstructs ordered requests, including examples and settings, and checks hashes of the tasks, requests and model pins. Only use `python3 -B collect.py freeze NEW.json` for a new study. The reference check requires every correct program to compile, match the input signature and pass every case on both targets. Each repair starter must differ on exactly one line, compile on both targets and fail at least one case with the same pass/fail pattern on each target.

## Repeat local inference

Use [llama.cpp b8076](https://github.com/ggml-org/llama.cpp/releases/tag/b8076) (Ubuntu x64 CPU archive SHA-256 `76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44`). Download the public Q4_K_M files into a separate directory. Check the model licenses. The following commands use the pinned Hugging Face revisions and check sizes and hashes. Supply the local server binary on PATH.

```sh
mkdir "$out/weights" "$out/raw"
python3 -B - "$out/weights" <<'PY'
import pathlib, subprocess, sys
from collect import MODELS, verify_weights
for model, pin in MODELS.items():
    url = "https://huggingface.co/{repo}/resolve/{commit}/{file}".format(**pin)
    path = pathlib.Path(sys.argv[1]) / pin["file"]
    subprocess.run(["curl", "-q", "-fL", url, "-o", path], check=True)
    verify_weights(model, path)
PY
```

Disconnect external networking. Reserve an unused loopback port. Use each verified file with its matching alias. The collector checks the local weights and response alias, but cannot attest to a separately started process.

```sh
(
  set -eu
  for model in smol0135 smol036 lfm035 lfm070 qwen05 qwen15; do
    file=$(python3 -B -c 'import collect,sys; print(collect.MODELS[sys.argv[1]]["file"])' "$model")
    weights="$out/weights/$file"
    llama-server --offline --no-webui --host 127.0.0.1 --port 18437 -ngl 0 \
      -m "$weights" -np 8 -c 16384 -t 4 --alias "$model" > "$out/$model.log" 2>&1 &
    server=$!
    trap 'kill "$server" || true' EXIT
    until curl -q --noproxy '*' -sf http://127.0.0.1:18437/health >/dev/null; do
      kill -0 "$server"
      sleep 1
    done
    python3 -B collect.py collect manifest.json --model "$model" --weights "$weights" \
      --out "$out/raw/$model.jsonl"
    kill "$server"
    wait "$server" || true
    trap - EXIT
  done
)
```

## Review before compiling

Treat replies as data, including comments. Work in a disposable offline environment with no credentials or personal files. Prepare candidate programs without compiling them.

```sh
python3 -B score.py --prepare "$out"/raw/*.jsonl > "$out/review.jsonl"
```

Inspect **both** the proposed source and its Blasto translation for every entry. Look for unexpected capabilities, resource abuse, unsolicited tests or attempts to change the harness. Decline such entries. Put only the SHA-256 values of reviewed, safe pairs in `$out/approved.txt`, one per line. Do not copy a previous allowlist into a fresh run. A hash covers both sources. Identical translations on the same task share a test run after approval. A missing approval counts as a failure.

```sh
python3 -B score.py --reviewed "$out/approved.txt" "$out"/raw/*.jsonl --jobs 3 > "$out/scored.jsonl"
python3 -B summary.py "$out/scored.jsonl" > "$out/summary.json"
python3 -B summary.py --markdown "$out/scored.jsonl"
```

The scorer builds in temporary directories. [isolate.py](isolate.py) runs each native binary or trusted Node WASI host with empty environment, private filesystem root, user and network namespaces, a syscall allowlist, and memory, CPU, output and wall limits. Isolation failures must stop scoring. Node WASI by itself provides no security boundary.

- Reading requires the exact printed lines. One final newline is optional. Truncated answers always fail.
- Writing allows one outer Markdown fence. Repair accepts only a nonblank single replacement line, with an optional final newline. The scorer inserts that line verbatim at the assigned position. No retries, compiler suggestions, test edits or model edits to other files.
- Compilation requires successful Linux and WASI builds. Behavior requires exit zero and byte-exact stdout on **all** hidden cases on both targets. Input types and names are scored separately from the compiled signature in declaration order. Unbuilt programs earn no signature or behavior credit. Writing and repair success require all four checks. These tests sample behavior and cannot prove a general solution.
- The summary checks for complete paired arms and reports successful task counts, IDs gained and lost in each direction, latency, batch seconds, and prompt and completion tokens separately. An unfinished or invalid reply remains in the denominator. A change in example spelling and tokenization accompanies the syntax change.

## Recheck the saved run

[records.jsonl](records.jsonl) contains untrusted model text as JSON strings, timings, token counts and per-task scores. It also records the hash of each reviewed pair that reached the compiler. Summarize those records with Python alone. The full JSON includes the task IDs behind every gain and loss.

```sh
python3 -B summary.py --markdown records.jsonl
python3 -B summary.py records.jsonl > "$out/summary.json"
python3 -B summary.py --csv records.jsonl | diff -u metrics.csv -
```

To independently rerun the checks, extract the original collector fields as data. Use a new review and the same isolation steps above, substituting `"$out/raw.jsonl"` for the raw file glob. Compare the new scores to the saved ones. Diagnostic wording can vary with the toolchain.

```sh
python3 -B - > "$out/raw.jsonl" <<'PY'
import json
from score import FIELDS
with open("records.jsonl") as records:
    for row in map(json.loads, records):
        print(json.dumps({k: row[k] for k in sorted(FIELDS)}))
PY
```
