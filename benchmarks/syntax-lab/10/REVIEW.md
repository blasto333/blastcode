# Loop bounds · session 10

Both spellings predicted the same four outputs correctly in nine reading exercises. Both included the excluded stop in `photos`. The model also printed three extra pages when the range was empty in `proofread`.

The [shared rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) and [plan frozen before inference](protocol.json) apply to both arms. We checked all 60 saved inputs and two boundary probes on Linux and WASI before collecting [58 local Qwen replies](records.jsonl). These are untrusted text. No deployment or compiler change is proposed.

Run `python3 -I plan.py` and `python3 -B -m unittest test_dialect` here to verify the freeze and the spelling change. The first measurements still need the full writing and repair audit.
