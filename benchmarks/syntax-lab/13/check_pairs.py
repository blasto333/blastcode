"""Verify the original 64 pairs, wrong-arm rejection and the 32 damaged copies."""

import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from isolate import evaluate
from study import ARMS, cases, digest, encode, variant, verify


def require_rejection(cli, code):
    check = evaluate(cli, code, [], reviewed=True)["check"]
    if check.get("code") != "parse" or check["ok"]:
        raise RuntimeError(("Expected parse error", check))


def check_pair(row, arm, cli, other):
    code = variant(row["source"], arm)
    require_rejection(other, code)
    if "args" in row:
        require_rejection(cli, variant(row["source"], arm, damage=True))
    inputs, outputs = zip(*cases(row))
    evidence = evaluate(cli, code, inputs, reviewed=True)
    want = [dict(status=0, stdout=output + "\n", stderr="") for output in outputs]
    for name in ("native", "wasi"):
        target = evidence[name]
        if not target["build"] or target["tests"] is False or target["runs"] != want:
            raise RuntimeError((row["id"], arm, name, evidence))
    return digest(encode(want))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arrow", type=Path)
    parser.add_argument("colon", type=Path)
    parser.add_argument("--reviewed", action="store_true", required=True)
    args = parser.parse_args()
    results = {}
    inputs = damages = 0
    for key, (row, _) in verify().items():
        if key.startswith("repair/"):
            continue
        pair = [check_pair(row, arm, cli, other) for arm, cli, other in
                zip(ARMS, (args.arrow, args.colon), (args.colon, args.arrow))]
        if pair[0] != pair[1]:
            raise ValueError(key)
        results[key] = pair[0]
        inputs += len(cases(row))
        damages += int("args" in row) * len(ARMS)
        print(key, "passed", file=sys.stderr, flush=True)
    print(json.dumps(dict(pairs=len(results), inputs_per_arm_per_target=inputs,
                          cross_rejections=len(results)*len(ARMS), damaged_rejections=damages,
                          paired_runs_sha256=digest(encode(results))), indent=2))
