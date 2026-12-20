"""Rebuild the Qwen 1.5B comparison from reviewed journals without running any replies."""
from pathlib import Path
import json
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare_scores as audit
from compare_scores import bench

CONFIG = dict(suite="lines", skill="write", guide="all", budget="standard", repeats="1", limit="all")


def rebuild(folder):
    digests = audit.load(folder / "review.json")
    journal = audit.load(folder / "answers.json", digests["answers"])
    audit.require(journal["label"] == "qwen15" and journal["config"] == CONFIG, "writing trial")
    pairs = bench.validated(journal)
    scores = {}
    for seed in ("0", "42"):
        attempt = folder / seed
        tasks = bench.scoring_inputs(pairs, "lines", seed)
        runs = audit.load(attempt / "observations.json", digests["observations"][seed])
        edits = audit.load(folder / "suggestions.json", digests["edits"])
        hits = audit.check_attempts(tasks, runs, edits)
        summary = bench.metrics.summarize([r for r, _ in tasks], runs)
        # A participant can print the right answer without writing a required helper.
        # Review only output-passing implementations. Bind the review to the exact code.
        required = {task["id"] for _, task in tasks if task.get("requires")}
        for arm, rows in hits.items():
            review = digests["requirements"][arm]
            audit.require(set(review) == {k for k in required if any(rows[k])}
                          and all(type(v) is bool for v in review.values()), "implementation review")
            for idx, stage in enumerate(("first", "after")):
                complete = sorted(k for k, v in rows.items() if v[idx] and review.get(k, True))
                summary["write"][arm][stage]["complete"] = complete
                if arm == "header":
                    old = set(summary["write"]["compact"][stage]["complete"])
                    summary["write"][arm][stage]["vs_compact"] = dict(
                        gained=sorted(set(complete) - old), lost=sorted(old - set(complete)))
        scores[seed] = summary["write"]
    return scores


if __name__ == "__main__":
    print(json.dumps(rebuild(HERE / "evidence/writing"), indent=2))
