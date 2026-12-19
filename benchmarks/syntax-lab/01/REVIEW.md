# Syntax 01 · Keep comma-separated print

Keep `print("Seat ", n)` for now. The brace arm gained two repairs of a known missing parenthesis and lost six complete writing programs. Zero of its ten writing replies used the assigned brace spelling. The exploratory comparison used one untuned model and reused public exercises.

| First answer | Comma-separated | Interpolation | Interpolation-only / comma-only passes |
| --- | ---: | ---: | ---: |
| Exact reading | 5/17 | 4/17 | 0 / 1 |
| Writing builds, both targets | 10/10 | 3/10 | — |
| Complete writing, both targets | 6/10 | 0/10 | 0 / 6 |
| Safe repair, both targets | 2/10 | 4/10 | 2 / 0 |
| Exact repair source after optional fence removal | 2/10 | 4/10 | 2 / 0 |

The reading arms shared four successes and 12 failures. The only change was `mixed-reading/tips`, which printed `$14` in the reference. The comma answer predicted `$14` and the brace answer predicted `10`. Both arms also had one reply reach the reading token cap.

Seven interpolation writing replies used the opposing comma spelling and failed the gate. The other three used shared print forms and built. Both arms solved the output for `focus-writing/playbill` with a shared three-argument print containing an escaped newline. Shared forms count toward builds and output cases. A complete writing pass also requires a live use of the assigned spelling. The six comma-only complete programs span three of the four writing families. Across all planned inputs, 35 of 50 comma outputs and 5 of 50 brace outputs passed on both targets. The descriptive two-sided exact paired sign-test probabilities are 1.0 for reading and 0.03125 for writing. Repeated task families limit these comparisons.

The brace-only safe repairs were `focus-writing/backlog` and `fresh-writing-v2/flashcard`. All six accepted repairs restored the source byte for byte after removing the outer fence and passed all five saved inputs on each target. Neither arm supplied an exact raw reply. Three comma replies and one brace reply changed protected bytes. Five replies per arm preserved the protected bytes but failed the call replacement gate. The shared matched examples say “End each print with a semicolon,” while some reference calls omit the final semicolon. Extra semicolons account for several failures at the call boundary or in protected source. The repair result measures a single known delimiter fix, and its descriptive exact paired probability is 0.5.

| Output diagnostic | Comma-separated observations | Missing spaces / extra lines | Interpolation observations | Missing spaces / extra lines |
| --- | ---: | ---: | ---: | ---: |
| Reading replies | 17 | 0 / 1 | 17 | 0 / 1 |
| Writing, native Linux | 50 | 10 / 0 | 15 | 10 / 0 |
| Safe repair, native Linux | 10 | 0 / 0 | 20 | 0 / 0 |

A missing space is an ASCII space absent from an otherwise comparable line. This count is a lower bound when other bytes differ too. Seven interpolation writing replies supplied no runtime stdout, so writing diagnostic totals use different denominators. WASI matched the native diagnostics. The exact checks also require punctuation, Unicode, quoting, and every output newline. The reading rule allows one optional terminal LF in the model reply.

The comparison used unassisted first writing answers and one model attempt per damaged program. The writing losses support keeping the current spelling. The reused public sample is smaller than the 32-case target for each skill. The recorded results include every pair, both targets, exclusions, and prompt and completion tokens per success. [Results](results.json)

## Verification

- Independent preflight checked 37 paired references and both spelling gates. Each pair lowered to identical compiler input. The 67 distinct saved inputs passed on native Linux and WASI.
- Four trusted feature fixtures covered seven inputs across both spellings and targets, including Unicode, quoting, escape rules, CRLF, and blank output lines. Both gates rejected 21 ambiguous cases. The five scoring tests passed.
- The core syntax v1 check passed six programs on both targets and six expected rejections. The website built 16 chapters in a scratch checkout. Its 52 documented programs matched native and WASI stdout, and the JSON examples matched the CLI.
- The run used Blasto 0.4.0, Rust 1.88.0, Node 24.22.3, Python 3.12.14, Docker 29.9.2, and gVisor release-20260413.0. The executed worker image was `sha256:5e51a912e62753d499edf65ccf9f910b78a68114d2f45a653ca780f6c2ebb64a`.

## Reproduce and audit

The plan was frozen at `2cac05ff58e8bd102d3ab38d7b6d6c862fe7cb62` before any inference. The plan pins the shared protocol and measurement snapshot. The inventory records corpus and row hashes and the reason for each exclusion. Its eight family buckets describe related program structures. The two parcel labels and the locker exercises also share themes across buckets. The repair suite reuses the writing references and all 50 saved inputs. The inventory excluded 496 training rows. [Shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) · [Compiler and data snapshot](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a)

The accepted feature is a direct print with an ordinary, nonempty string prefix followed by one bare ASCII name. The corresponding string has exactly one terminal `{name}`. Leading print literals containing ambiguous braces or mixes with comma arguments fail the spelling gate. Comments, non-print strings, and print forms outside the feature share the pinned compiler's behavior. The lowering keeps the raw prefix, including punctuation, escaped quotes, Unicode, and escaped line breaks.

Verify the inventories, test gates, and rebuild the report from captured records without a model or executing any reply. Run from the repository root.

```sh
lab=benchmarks/syntax-lab/01
python3 -I "$lab/inventory.py" . | diff -u "$lab/selection.json" -
python3 -B "$lab/test_spelling.py"
python3 -IB "$lab/test_score.py"
python3 -B "$lab/evaluate.py" summarize \
  --replies "$lab/replies.jsonl" --review "$lab/review.json" \
  --executions "$lab/executions.jsonl" --output /workspace/scratch/syntax-01-audit.json
diff -u "$lab/results.json" /workspace/scratch/syntax-01-audit.json
```

To repeat inference, verify the model and llama.cpp archive against the checksums in the local model setup. Use the pinned CPU server command from that setup and a new scratch output path. The runner sends one independent loopback request for each case and condition, with seed 42, temperature zero, prompt cache disabled, an identical per-skill token budget and alternating arm order. It sends the system and user messages from the frozen hash-checked request. It records transport failures without retrying. [Local model setup](../../open-model/README.md#how-to-repeat-the-run)

```sh
python3 -B "$lab/experiment.py" infer \
  --frozen-commit 2cac05ff58e8bd102d3ab38d7b6d6c862fe7cb62 \
  --output /workspace/scratch/syntax-01-new/replies.jsonl
```

Inspect all stopped program replies and record a source-hash-bound review before building. Record whether each reply is safe to build and whether its actual label output uses the requested form. Build the pinned Blasto with `cargo build --release --locked` using Rust 1.88.0 and its `wasm32-wasip1` target. Use Node 24 and a local Docker engine with the gVisor `runsc` runtime. The offline worker image is built from the session Dockerfile using a configured HTTPS certificate bundle passed as a transient build secret.

```sh
docker build --pull=false --secret id=proxy_ca,src="$CODEX_PROXY_CERT" \
  --tag syntax-01-offline:local - < "$lab/Dockerfile"
image=$(docker image inspect syntax-01-offline:local --format '{{.Id}}')
python3 -B "$lab/evaluate.py" execute \
  --replies /workspace/scratch/syntax-01-new/replies.jsonl \
  --review /workspace/scratch/syntax-01-new/review.json \
  --output /workspace/scratch/syntax-01-new/executions.jsonl \
  --blasto "$syntax01_blasto" --toolchain "$syntax01_toolchain" \
  --node "$(command -v node)" --image "$image" --scratch /workspace/scratch
```

The execution worker starts a disposable offline container for each reviewed source. It receives only lowered source and argument arrays, with a read-only root, read-only tool mounts, bounded scratch, an unprivileged UID, an empty inherited environment, and process, time and output limits. WASI has an empty environment and no preopened directories. The execution records contain base64 stdout and stderr to preserve bytes.
