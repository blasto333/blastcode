# Session 12 · Where should purity be marked?

Qwen predicted **14/32** outputs with the current suffix and **13/32** with the prefix. Switching to the prefix gained `cards/nickname` and `cards/concert` but lost `cards/relay`, `focus/window` and `fresh/doorbell`. The last loss was one missing space. Both spellings passed 11 tasks and failed 16. The 13 programs with only u32 helper results scored 5 and 4, respectively. Neither spelling reached the reading target of 26.

This first measurement covers reading only. Writing and repair are still running. The [frozen plan](protocol.json) at cfb9d48 follows the [shared rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md). The local untuned model, prompts, one independent answer per arm and stopping rule were fixed before inference. A repeat requires at least 26 reading successes.

All 64 reviewed reference pairs translated to byte-identical compiler input within each pair. That input passed all 192 saved checks on native Linux and WASI. The first reference check hit a host process limit on `fresh/snowday`. After adding child cleanup and accounting for processes already running, the full check passed without changing any source or expected answer. This was separate from model generation.

Run these offline in this directory with Python 3.12 to check the frozen inputs, tests and [reading results](results.json).

```sh
python3 -B plan.py
python3 -B -m unittest
python3 -B score.py --reading-only
```

The compiler and data are from 900e0cb. No public guide, production, website or package changes.
