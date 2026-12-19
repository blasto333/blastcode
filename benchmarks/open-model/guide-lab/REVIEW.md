# Guide comparison notes

Both [guides](README.md) double as the system messages. The verifier reads the examples directly from the Markdown so there is no separate copy of the Blasto code to keep in sync. The generator uses the writing instruction from the [open-model benchmark](../generate.py) without importing its client or loading any task files.

## What we checked

With the development compiler built from `fb1ef98` on Linux x64, all four examples passed `check` and printed the exact lines below on native and WASI. The helper test `days(2) == 14` passed on both targets.

| Arguments | Standard output, including the line ending |
| --- | --- |
| `[4, "Art"]` | `"Shelf 4 - Art\n"` |
| `[0]` | `"On loan\n"` |
| `[3]` | `"21\n"` |
| `[]` | `"8\n"` |

We also called each TypeScript `main` with the listed arguments using Node.js 24.22.3 with type stripping. All four printed the same bytes. This separate smoke check covers the examples shown. It does not type-check TypeScript or establish equivalence on all inputs.

The [offline tests](test_guides.py) check that the generator preserves a multiline request, gives the same JSON on both input paths, reports the guide sizes and hashes, and rejects blank requests. They also change one guide at a time in temporary copies to check that mismatches stop verification before compilation. Removing the loan test from both guides must also stop the check. Simulated compiler reports check that the verifier requires one passing loan test.

## What remains open

These checks say nothing about which guide helps a model write better programs. The TypeScript guide includes a second code block for each job and takes more bytes. A future comparison should freeze both guides first, use independent requests in fresh sessions, hold the model and settings fixed, and record prompt tokens. Check first answers separately from any later corrections. Follow the [experiment protocol](../EXPERIMENTS.md) and review any proposed source before running it.
