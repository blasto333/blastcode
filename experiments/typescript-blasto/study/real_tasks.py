"""Ordinary TypeScript counterparts to the frozen familiar-API fixtures.

These edits apply only to our hand-written questions and reference programs.
Never apply them to model replies. No code is emitted or run by TypeScript here.
"""

import re

from tasks import tasks


# Use explicit edits for the known expressions, including the faulty starters.
# Truncate the quotient before any surrounding operations, as Blasto does.
QUOTIENTS = (
    "sticks / 7", "(low + high) / 2", "coins / guests", "pin / 10", "weeks / 13",
    "cost / diners", "(pages + 1) / 2", "n / 2", "clicks / 9", "(buckets + 3) / 4",
    "buckets / 4", "(a + b) / 2", "b / 2", "ticket / 5",
)

# Node separates console arguments with spaces. Join these pieces explicitly.
PIECES = (
    'rows, " by ", cols', '"[", pod.trim().toUpperCase(), "]"', '"cell=[", cell.trim(), "]"',
    'clean(word), "?"', 'clean(word).toUpperCase(), "!"', 'bay.trim(), " / ", code.trim().toUpperCase()',
    '"(", word.toUpperCase(), ")"', 'code, "-", label', '"@", handle.toLowerCase()',
    '"@", handle.toUpperCase()', 'hall, " ", act.trim()', 'hall, " ", act',
    'qty, " x ", item', 'item, " x ", qty',
)


def _typescript(key, source):
    # All integer inputs and intermediates in the test cases fit exactly in number.
    source = re.sub(r": [iu](?:8|16|32|64)\b", ": number", source)
    for quotient in QUOTIENTS:
        source = source.replace(quotient, f"Math.trunc({quotient})")
    for parts in PIECES:
        source = source.replace(f"console.log({parts});", f'console.log([{parts}].join(""));')
    if key == "read-case":
        # Preserve the non-ASCII letter, since toUpperCase alone changes it.
        source = source.replace("label.toUpperCase()", "label.replace(/[a-z]/g, c => c.toUpperCase())")
    return source


def real_tasks():
    for task in tasks():
        task["params"] = [[name, {"str": "string", "bool": "boolean"}.get(kind, "number")]
                          for name, kind in task["params"]]
        for field in ("source", "broken"):
            if field in task:
                task[field] = _typescript(task["id"], task[field]["familiar"])
        yield task
