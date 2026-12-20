"""Compare scored project attempts without publishing replies or filenames."""
from collections import defaultdict
from pathlib import Path
import re
from statistics import median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import metrics


ORDER = {"skill": metrics.SKILLS, "mode": metrics.MODES, "size": metrics.SIZES}
TIMES = ("context_ms", "elapsed_ms", "verify_ms", "native_ms", "wasi_ms")
# Allow a path separator before the name and sentence punctuation after it.
# A prefix or a further extension belongs to the same filename.
FILENAME = re.compile(r"(?<![\w.-])\w[\w.-]*\.blasto(?![\w-]|\.[\w-])")


def mentioned(selection, entry):
    return set(FILENAME.findall(selection)) == {entry}


def _attempt(row):
    metrics.validate(row)
    selection, entry = row.get("selection"), row.get("entry")
    no_lookup = row["skill"] == "build" or row["mode"] == "direct"
    if not isinstance(selection, str) or not isinstance(entry, str):
        raise ValueError("Invalid project selection")
    if no_lookup:
        if selection or entry:
            raise ValueError("This task has no file selection")
    elif not entry.isascii() or not FILENAME.fullmatch(entry):
        raise ValueError("Expected a Blasto filename")
    return dict(row, mentioned=None if no_lookup else mentioned(selection, entry))


def _median(group, field):
    values = [r[field] for r in group if r.get(field) is not None]
    return str(median(values)) if values else "—"


def _table(rows, first, second):
    groups = defaultdict(list)
    for row in rows:
        groups[row[first], row[second]].append(row)

    def order(pair):
        return tuple(ORDER[field].index(value) if field in ORDER else value
                     for field, value in zip((first, second), pair))

    yield f"### By {first} and {second}"
    yield ""
    yield (f"| {first.title()} | {second.title()} | Attempts | Located | Mentioned | Correct | "
           "Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | "
           "Native ms | WASI ms |")
    yield "|---|---|" + "---:|" * 12
    for pair in sorted(groups, key=order):
        group = groups[pair]
        other = sum(row["finish"] != "stop" for row in group)
        tokens = sum(row["prompt_tokens"] + row["completion_tokens"] for row in group)
        cells = [metrics.label(pair[0]), pair[1], str(len(group))]
        cells.extend(metrics._rate(group, k) for k in ("located", "mentioned", "correct", "compiled"))
        cells.extend((f"{other}/{len(group)}", str(tokens)))
        cells.extend(_median(group, k) for k in TIMES)
        yield "| " + " | ".join(cells) + " |"
    yield ""


def report(rows) -> str:
    attempts = [_attempt(row) for row in rows]
    if not attempts:
        raise ValueError("Expected at least one scored attempt")
    lines = [
        "## Project comparisons", "",
        "Each table groups the same attempts. Correct counts all attempts, including missed "
        "lookups. Compiled counts only submissions sent to the compiler. A dash means no "
        "measurements. Other finishes include failed selections and all unfinished replies.", "",
        "Located requires a successful exact file selection. Mentioned is a diagnostic only. "
        "It counts a first reply that names the expected file and no other .blasto file, "
        "even in prose, a path or an unfinished reply. It never changes the score.", "",
        "Tokens include all prompt and completion tokens. Times are medians. Navigation, model "
        "and checking times include skipped stages as zero. Native and WASI cover programs "
        "that ran and are already included in checking.", "",
    ]
    for first, second in (("model", "skill"), ("skill", "mode"), ("skill", "size")):
        lines.extend(_table(attempts, first, second))
    return "\n".join(lines)
