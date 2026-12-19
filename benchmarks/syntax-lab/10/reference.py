"""Verify frozen inputs and derive stop ±1 signatures. Never load model replies."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from plan import DATA, HERE, cases, dialect, frozen, inventory

sys.path.insert(0, str(DATA))
from verify_data import verify


def stdout(work, argv):
    """Read exact bytes from both builds of a trusted reference copy."""
    outputs = []
    for command in ([work / "program"],
                    ["node", "--no-warnings", DATA.parents[1] / "tests/wasi.mjs", work / "program.wasm"]):
        run = subprocess.run([*command, *argv], cwd=work, check=True, stdin=subprocess.DEVNULL,
                             capture_output=True, timeout=10)
        if run.stderr:
            raise ValueError((command, argv, run.stderr))
        outputs.append(run.stdout)
    if outputs[0] != outputs[1]:
        raise ValueError(("target disagreement", argv, outputs))
    return outputs[0].decode("utf-8")


def unsafe(key, argv, delta):
    # The frozen zero stops are unsigned. Other -1 variants stay nonnegative.
    if delta == "-1":
        return ((key in ("stamps", "folds", "reading") and argv[0] == "0")
                or (key == "chant" and argv[2] == "0"))
    # Do not index past the list. Hatrow breaks early on every match.
    return key in ("mail", "rainchart") or (key == "hatrow" and argv == ["Tan"])


def signatures(cli, row):
    key = row["id"]
    source = row["source"]
    [(_, _, lo, hi)] = dialect.bounds(source, "dots")
    result = {}
    for delta in ("-1", "+1"):
        inputs = [(i, argv, expected) for i, (argv, expected) in enumerate(cases(row))
                  if not unsafe(key, argv, delta)]
        if not inputs:
            continue
        shifted = source[:lo] + f"({source[lo:hi]} {delta[0]} 1)" + source[hi:]
        with tempfile.TemporaryDirectory() as temp:
            work = Path(temp)
            # Reuse the verifier to build both targets without attaching the
            # original expectations to the deliberately shifted program.
            verify(cli, dict(row, source=shifted, cases=[]), work)
            for i, argv, expected in inputs:
                output = stdout(work, argv)
                if output != expected + "\n":
                    result.setdefault(str(i), {})[delta] = output
    return result


def main():
    frozen()
    cli = (DATA.parents[1] / "target/release/blasto").resolve()
    count = 0
    offsets = {}
    for key, (_, row) in inventory()[1].items():
        dots = row["source"]
        call = dialect.convert(dots, "dots", "range")
        if dialect.convert(call, "range", "dots") != dots:
            raise ValueError(f"{key} failed round trip")
        for text, wrong in [(dots, "range"), (call, "dots")]:
            try:
                dialect.bounds(text, wrong)
            except ValueError:
                continue
            raise ValueError(f"{key} accepted as {wrong}")
        # The validated programs have byte-identical compiler input.
        with tempfile.TemporaryDirectory() as temp:
            work = Path(temp)
            count += verify(cli, row, work)
            if key == "photos":
                for argv, expected in [(["2", "3"], "Photo 2\n"), (["4", "2"], "")]:
                    if stdout(work, argv) != expected:
                        raise ValueError((key, argv))
        offsets[key] = signatures(cli, row)
        print(key, "verified", flush=True)
    (HERE / "offsets.json").write_text(json.dumps(offsets, indent=2, ensure_ascii=False) + "\n",
                                        encoding="utf-8")
    print(count, "saved cases and two probes per target")
    print(sum(len(pair) for task in offsets.values() for pair in task.values()),
          "distinguishing stop shifts")


if __name__ == "__main__":
    main()
