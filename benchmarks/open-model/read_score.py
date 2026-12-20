"""Compare predicted stdout with frozen examples. Never execute a reply."""
import argparse
import hashlib
import json
from pathlib import Path
from generate import live_path


def score(tasks, replies, trace=False):
    data = tasks.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    context = hashlib.sha256((replies / "llms.txt").read_bytes()).hexdigest()
    results = []
    for task in json.loads(data):
        path = replies / (task["id"] + ".json")
        reply = json.loads(path.read_text(encoding="utf-8"))
        if (task["id"] != reply["id"] or reply["context_sha256"] != context
                or reply.get("suite_sha256", digest) != digest):
            raise ValueError(f"Wrong task or context for {path}")
        answer = reply.get("text")
        if not isinstance(answer, str):
            raise ValueError(f"Expected a text reply for {path}")
        if trace:
            before, marker, answer = answer.rpartition("OUTPUT\n")
            if not marker or (before and not before.endswith("\n")):
                answer = None
        passed = (reply["finish"] == "stop"
                  and answer in (task["expected"], task["expected"] + "\n"))
        results.append(dict(id=task["id"], group=task["group"], success=passed,
                            prompt_tokens=reply["usage"]["prompt_tokens"],
                            completion_tokens=reply["usage"]["completion_tokens"]))
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("replies", type=Path)
    suites = parser.add_mutually_exclusive_group()
    suites.add_argument("--fresh", action="store_true")
    suites.add_argument("--fresh-v2", dest="study", action="store_const", const="fresh-v2",
                        help="Use the independent follow-up reading programs")
    suites.add_argument("--focus", dest="study", action="store_const", const="focus", help="Use the focused guides reading programs")
    suites.add_argument("--cards", dest="study", action="store_const", const="cards", help="Use the short examples reading programs")
    suites.add_argument("--compose", dest="study", action="store_const", const="compose", help="Use the text adapter reading check")
    suites.add_argument("--mixed", dest="study", action="store_const", const="mixed", help="Use the mixed reading programs")
    suites.add_argument("--labels", action="store_true", help="Use the label and decision programs")
    suites.add_argument("--paired", action="store_true", help="Use the paired reading study")
    suites.add_argument("--blind", action="store_true")
    parser.add_argument("--trace", action="store_true")
    args = parser.parse_args()
    name = "blind-reading.json" if args.blind else "fresh-reading.json" if args.fresh else "reading.json"
    if args.paired:
        name = "paired-reading.json"
    if args.labels:
        name = "labels-reading.json"
    if args.study:
        if args.trace:
            parser.error("Use direct reading prompts for this study")
        name = "fresh-reading-v2/reading.json" if args.study == "fresh-v2" else args.study + "-reading.json"
    rows = score(live_path(Path(__file__).parent / name), args.replies, args.trace)
    print(json.dumps({"correct": sum(row["success"] for row in rows), "total": len(rows), "rows": rows}, indent=2))
