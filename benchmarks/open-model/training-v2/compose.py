"""Render the offline writing exercises. No model, evaluation tasks or execution."""
import json
from pathlib import Path
import sys
import textwrap

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from activity_code import ACTIVITY_CODE
from adjustment_code import ADJUSTMENT_CODE
from adjustments import ADJUSTMENTS
from amount_code import AMOUNT_CODE
from curriculum import ACTIVITIES, AMOUNTS, combine
from verify_teacher import training_row


def programs():
    steps = {**ACTIVITY_CODE, **AMOUNT_CODE}
    for activity in AMOUNTS + ACTIVITIES:
        for adjustment in ADJUSTMENTS:
            lesson = combine(activity, adjustment)
            body = steps[activity[0]] + "\nreturn " + ADJUSTMENT_CODE[adjustment[0]] + ";"
            helper = lesson["header"] + "\n" + textwrap.indent(body, "    ") + "\n}"
            yield training_row(lesson, helper)


def render():
    return "[\n" + ",\n".join(json.dumps(r, ensure_ascii=False) for r in programs()) + "\n]\n"


if __name__ == "__main__":
    sys.stdout.buffer.write(render().encode())
