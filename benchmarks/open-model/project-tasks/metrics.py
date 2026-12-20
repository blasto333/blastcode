"""Summarize scored project attempts without publishing prompts or answers."""
from collections import defaultdict
from math import ceil
import re
from statistics import median


SIZES = ("small", "medium", "large")
SKILLS = ("read", "build", "repair")
MODES = ("files", "saved", "cli", "direct", "none")
COUNTS = ("elapsed_ms", "context_ms", "verify_ms", "prompt_tokens", "completion_tokens")


def _rate(group, field):
    measured = [r[field] for r in group if r[field] is not None]
    return f"{sum(measured)}/{len(measured)}" if measured else "—"


def _time(group, field):
    times = sorted(r[field] for r in group if r.get(field) is not None)
    if not times:
        return "—"
    return f"{median(times)} / {times[ceil(.95 * len(times)) - 1]}"


def label(model):
    # Keep model labels in a single Markdown cell.
    return re.sub(r"[\\|`&<>!\[\]*]", lambda m: f"&#{ord(m[0])};", " ".join(model.splitlines()))


def validate(r):
    runs = (r.get("native_ms"), r.get("wasi_ms"))
    if (r["size"] not in SIZES or r["skill"] not in SKILLS or r["mode"] not in MODES
            or not isinstance(r["model"], str) or not r["model"].strip()
            or not isinstance(r["finish"], str) or not r["finish"]
            or type(r["correct"]) is not bool
            or any(r[k] is not None and type(r[k]) is not bool for k in ("located", "compiled"))
            or (r["located"] is None) != (r["skill"] == "build" or r["mode"] == "direct")
            or (runs != (None, None) and (r["compiled"] is not True
                                          or any(type(t) is not int or t < 0 for t in runs)))
            or any(type(r[k]) is not int or r[k] < 0 for k in COUNTS)):
        raise ValueError("Invalid project attempt")


def report(rows) -> str:
    groups = defaultdict(list)
    for r in rows:
        validate(r)
        key = (r["model"], SIZES.index(r["size"]), SKILLS.index(r["skill"]), MODES.index(r["mode"]))
        groups[key].append(r)
    if not groups:
        raise ValueError("Expected at least one scored attempt")

    lines = [
        "## Project tasks", "",
        "Check requested code structure separately. Behavior counts the observable requirements. "
        "A single attempt can change a group's results substantially.", "",
        "| Model | Size | Skill | Mode | Located | Behavior passed | Compiled | Other finishes | "
        "Navigation ms | Model ms | Checking ms | Native ms | WASI ms | Prompt tokens | Completion tokens |",
        "|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for (model, size, skill, mode), group in sorted(groups.items()):
        other = sum(r["finish"] != "stop" for r in group)
        lines.append(
            f"| {label(model)} | {SIZES[size]} | {SKILLS[skill]} | {MODES[mode]} | "
            f"{_rate(group, 'located')} | {_rate(group, 'correct')} | {_rate(group, 'compiled')} | "
            f"{other}/{len(group)} | {_time(group, 'context_ms')} | {_time(group, 'elapsed_ms')} | "
            f"{_time(group, 'verify_ms')} | {_time(group, 'native_ms')} | {_time(group, 'wasi_ms')} | "
            f"{sum(r['prompt_tokens'] for r in group)} | "
            f"{sum(r['completion_tokens'] for r in group)} |")
    lines += [
        "",
        "The Behavior passed and Other finishes columns use all attempts. Other finishes include all outcomes "
        "except `stop`. Located shows successful lookups out of all lookup tasks. Compiled shows "
        "successful builds out of all attempted builds. A dash means no applicable attempts.", "",
        "Times show the median / nearest-rank p95. Navigation covers map and file access. Model time "
        "includes selection. Checking covers isolation, compilation, inline tests and execution. "
        "These three columns count skipped stages as zero. Token counts are totals.", "",
        "Native and WASI show time across all cases per program that ran, including process startup "
        "and output capture. They exclude compilation and inline tests. Checking already includes "
        "these times. Startup can dominate short runs.", "",
    ]
    return "\n".join(lines)
