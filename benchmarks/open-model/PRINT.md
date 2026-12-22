# Can a small model print a label and a number?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A bus stop sign should say `Stop 7`. The [new syntax](../../docs/language/syntax.md#print-a-label-and-a-number) lets a program write `print("Stop ", 7)`. The number stays a number. Each comma adds another piece to the same line. Spaces go inside the quotes.

On 24 new requests, the same model went from **1 complete program to 4** when we changed only the compiler. When we showed the model how to use the new syntax, it solved **12**. These are small, focused trials. Many answers still missed spaces or punctuation.

## Separate the compiler from the guide

We froze [24 tasks](print-writing.json) before generation. An independent author wrote eight for combining strings, eight for mixing numbers and text and eight for changing text before printing. Each has five inputs. Tasks reuse familiar operations and some themes from earlier examples. We chose this topic because the model tried several values in one print in the [earlier study](PAIRED.md).

We gave untuned Qwen2.5-Coder-1.5B-Instruct one guide and the task. The public guide was the entire `llms.txt` from [the prior compiler](https://github.com/blastoinc/blasto/commit/20b0aa149ed315766f386431a0803430c9272090). No reference program, cases, answers, extra tools, retry, LoRA or compiler edits went into these 72 first answers. Each compiler scored the exact same replies. We reviewed every answer before compiling it. Input and reply tokens are totals per guide and are counted just once.

| Guide | Compiler | Built /24 | Cases /120 | All outputs /24 | Also correct types /24 | Input tokens | Reply tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Public](contexts/print-public.txt) | Prior | 4 | 0 | 0 | 0 | 60,447 | 906 |
| Public | New | 9 | 5 | 1 | 1 | Same replies | Same replies |
| [Text](contexts/text.txt) | Prior | 4 | 5 | 1 | 1 | 11,775 | 849 |
| Text | New | 8 | 20 | 4 | 4 | Same replies | Same replies |
| [Text with new example](contexts/text-v2.txt) | Prior | 0 | 0 | 0 | 0 | 12,471 | 787 |
| Text with new example | New | 19 | 60 | 12 | 12 | Same replies | Same replies |

The earlier compiler could not build the answers that used the preview. **Use the guide from your own compiler.** The updated guide replaces one example and explains spacing and types. We measured those changes together. The general writing guide was also updated for accuracy. We did not benchmark that revision here.

The new compiler kept all previous passing tasks. The new text guide kept all four successes from the old text guide on the new compiler. It missed `terrarium` because it wrote `[Moss]north wall` instead of `[Moss] north wall`. Seven programs built but failed at least one input. Linux and WASI agreed on every case's pass or failure. We count each input once and require both targets, the requested parameter types and passing inline tests for a complete solution. See [per-task gains and losses](print-results.json).

## Check the earlier tasks again

We also tried both text guides on the [earlier 32 requests](paired-writing.json). These are familiar tasks. Keep this regression check separate from the 24 new requests. We used the same new compiler for both guides, first with the original answers and then with a single suggestion pass on a copy. Suggestions used no additional model tokens.

| Text guide | Suggestions | Built /32 | Cases /160 | All outputs /32 | Also correct types /32 | Input tokens | Reply tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Earlier | Off | 14 | 59 | 10 | 10 | 15,308 | 1,525 |
| Earlier | On | 19 | 78 | 13 | 13 | 0 extra | 0 extra |
| New | Off | 14 | 65 | 13 | 13 | 16,236 | 1,403 |
| New | On | 18 | 76 | 15 | 15 | 0 extra | 0 extra |

With suggestions, the new guide gained `bookmark`, `divider`, `forecast`, `huddle` and `locker`, and lost `pantry`, `parcel` and `receipt`. It solved two more tasks in full but passed two fewer individual inputs. We recommend the new guide for printing with the development compiler. Keep testing other kinds of programs. This study does not measure reading or adapter training. Keep these tasks, replies and expected results out of training.

## Repeat on Linux

Use the [pinned model, checksums and local server command](README.md#how-to-repeat-the-run) with llama.cpp b8076, Q4_K_M weights, one CPU slot, four threads and a context of 4,096 tokens. The script uses temperature zero, seed 42 and up to 384 reply tokens. No public CI job contacts the model.

Run these commands from the repository root with Bash and Python 3.12. Use Rust 1.88 with the `wasm32-wasip1` target and Node 24. Build the [earlier source](https://github.com/blastoinc/blasto/tree/20b0aa149ed315766f386431a0803430c9272090) separately and set `old` to the absolute path of its Blasto executable. That merge has the same tree as the tested PR head `eb910be`. Use this checkout for all scripts.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
model=qwen2.5-coder-1.5b-instruct
cargo build --release --locked
python3 -I "$b/verify_data.py" --blasto target/release/blasto
for key in public text lines; do
  case "$key" in
    public) file=print-public.txt ;;
    text) file=text.txt ;;
    lines) file=text-v2.txt ;;
  esac
  python3 -I "$b/generate.py" --print --model "$model" \
    --context "$b/contexts/$file" --out "$out/run-$key"
done
```

Stop the server. Review every saved answer. Only run reviewed code in an offline, disposable environment without credentials. The last two commands verify the records and compare totals. When using saved replies and scores, run just those two commands with `out` pointing to their folder. These do not execute model replies.

```bash
test -x "$old"
for key in public text lines; do
  for version in before after; do
    cli=target/release/blasto
    if test "$version" = before; then cli="$old"; fi
    python3 -I "$b/score.py" --print --blasto "$cli" \
      --reviewed "$out/run-$key" > "$out/$key-$version.json"
  done
done
python3 -B "$b/print_summary.py" "$out" > "$out/summary.json"
diff -u "$b/print-results.json" "$out/summary.json"
```

For the regression check, follow [the paired protocol](PAIRED.md#repeat-the-comparison) for writing only. Use `--paired` with `contexts/text.txt` and `contexts/text-v2.txt` in separate directories. Use this checkout's compiler for both scoring and suggestions. Review the edits before scoring the copies. Compare the same task IDs, inputs and types. Report differences even when the total increases.
