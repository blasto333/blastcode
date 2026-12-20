"""Rebuild the six-model tables from saved answers without executing any replies."""
import json
from pathlib import Path
import sys
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial
import summary

FOLDER = HERE / "evidence" / "six"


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

    index = trial.context.index

    def snapshot(root, mode, cli=None):
        return index(root, "saved" if mode == "cli" else mode)

    projects, direct = [], []
    # Replay only the decisions made before compilation. Read existing build
    # observations as data. The map preflight checks the live index separately.
    with patch.object(trial.context, "index", side_effect=snapshot), patch.object(
            trial.scoring, "_verify", side_effect=ValueError("unexpected compiler call")):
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
            "These tables use one attempt per model and task in each mode. "
            "See [the setup and limits](../../README.md#six-model-results). "
            "The last tables show a separate trial with the right file supplied. "
            "CPU contention and prompt caching affected timing. Avoid ranking speeds.\n\n"
            + summary.report(projects) + "\n\n# Reading with the right file supplied\n\n"
            + summary.report(direct))


if __name__ == "__main__":
    print(rebuild(), end="")
