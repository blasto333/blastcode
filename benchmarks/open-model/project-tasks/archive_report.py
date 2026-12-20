"""Rebuild the six-model tables from saved answers without executing any replies."""
from contextlib import contextmanager
import json
from pathlib import Path
import re
import sys
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial
import summary

FOLDER = HERE / "evidence" / "six"


def rejected_helper(original, task, replacement):
    # Every completed repair in this study either changed the signature or
    # included extra declarations. Fail the audit if those facts no longer hold.
    header, _, body = replacement.strip().partition("{")
    target = next(line.partition("{")[0] for line in original.splitlines()
                  if line.startswith("fn " + task["function"] + "("))
    if re.findall(r"\w+|->|\S", header) == re.findall(r"\w+|->|\S", target):
        trial.require(re.search(r"^\s*(?:fn|test)\s", body, re.MULTILINE))
    return None


@contextmanager
def historical_inputs():
    """Rebuild the old requests from inert data, never from today's programs."""
    raw = (FOLDER.parent / "inputs.json").read_bytes()
    trial.require(trial.digest(raw) == "33daba5502903454fcd674eb96ca9341f1c843b5d4de174c9d84231a7ed35276")
    inputs = json.loads(raw)
    projects = inputs["projects"]

    def snapshot(root, mode, cli=None):
        task = projects[root.name]
        return "\n".join(task["sources"]) if mode == "files" else task["saved"]

    def source(root, name):
        return projects[root.name]["sources"][name]

    with (patch.object(trial, "SCHEMA", 1),
          patch.object(trial, "GUIDE", inputs["guide"]),
          patch.object(trial, "REPAIR_GUIDE", inputs["repair"]),
          patch.object(trial.context, "index", snapshot),
          patch.object(trial.context, "open_file", source),
          patch.object(trial.scoring, "_task", lambda size, skill, seed=0: projects[size]),
          patch.object(trial.scoring, "_repair", rejected_helper),
          patch.object(trial.scoring, "_verify", side_effect=ValueError("unexpected compiler call"))):
        yield


def rebuild():
    expected = {label + "-" + skill + ".json" for label in trial.infer.MODELS
                for skill in ("read", "direct", "repair", "build", "scores")}
    saved = {}
    for line in (FOLDER / "SHA256SUMS").read_text(encoding="ascii").splitlines():
        digest, name = line.split()
        trial.require(name in expected and name not in saved)
        raw = (FOLDER / name).read_bytes()
        trial.require(trial.digest(raw) == digest)
        saved[name] = raw
    trial.require(set(saved) == expected == {p.name for p in FOLDER.glob("*.json")})

    projects, direct = [], []
    with historical_inputs():
        for label in sorted(trial.infer.MODELS):
            for kind in ("read", "repair", "direct", "build"):
                raw = saved[label + "-" + kind + ".json"]
                data = trial.checked(raw, trial.digest(raw), None)
                mode = "direct" if kind == "direct" else "all"
                skill = "read" if kind == "direct" else kind
                trial.require(data["label"] == label and data["config"] == dict(
                    mode=mode, size="all", skill=skill, repeats=1, reading="output"))
                if kind != "build":
                    target = direct if kind == "direct" else projects
                    target.extend(trial.scored_rows(data, None, 42))
                    continue
                builds = json.loads(saved[label + "-scores.json"])
                for answer, result in zip(data["rows"], builds, strict=True):
                    turn, = answer["turns"]
                    trial.require(result["model"] == label and result["skill"] == "build"
                                  and result["size"] == answer["size"] and result["mode"] == "none"
                                  and result["context_ms"] == answer["context_ms"]
                                  and all(result[k] == turn[k] for k in
                                          ("elapsed_ms", "finish", "prompt_tokens", "completion_tokens"))
                                  and (result["compiled"] is None or turn["finish"] == "stop")
                                  and (not result["correct"] or result["compiled"] is True))
                projects.extend(builds)
    trial.require(len(projects) == 126 and len(direct) == 18)
    return ("# Six local models on three projects\n\n"
            "Historical study using the earlier syntax. See [current project tasks](../../README.md).\n\n"
            "These tables use one attempt per model and task in each mode. "
            "See [the setup and limits](../../README.md#six-model-results). "
            "The last tables show a separate trial with the right file supplied. "
            "CPU contention and prompt caching affected timing. Avoid ranking speeds.\n\n"
            + summary.report(projects) + "\n\n# Reading with the right file supplied\n\n"
            + summary.report(direct))


if __name__ == "__main__":
    print(rebuild(), end="")
