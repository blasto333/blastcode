"""Exploratory follow-up. Keep the published holdout and both scores unchanged."""
import json

# Independent public examples of the starter's failure. Never take a case or
# expected output from the holdout. Two tasks have no other failing inputs.
DEMONSTRATIONS = {
    "repair-crew": (["2", "3"], "5", "8"),
    "repair-stripe-start": (["axle"], "false", "true"),
    "repair-cabin": ([" Bee "], "bee", "BEE"),
    "repair-box": (["10"], "3", "2"),
    "repair-jacket": (["1"], "shirt", "coat"),
    "repair-net": (["7", "3"], "-4", "4"),
}

# These supplemental probes were authored AFTER reading the original answers.
# Keep the primary results fixed. All new values are hidden from both arms.
EXTRA = {
    "repair-crew": [(["0", "1"], "2"), (["8", "0"], "8")],
    "repair-rental": [(["0"], "false"), (["7"], "true")],
    "repair-sound": [(["true", "true"], "false")],
    "repair-stripe-start": [([""], "false"), (["aX"], "false"), (["axt"], "true")],
    "repair-cabin": [([" b z  "], "B Z"), (["tea"], "TEA")],
    "repair-box": [(["7"], "7"), (["15"], "7"), (["0"], "0")],
    "repair-jacket": [(["0"], "coat"), (["3"], "shirt")],
    "repair-net": [(["-50", "50"], "-100"), (["-8", "-9"], "1")],
}


def add_example(body, task):
    values, wrong, right = DEMONSTRATIONS[task["id"]]
    inputs = ", ".join(f"{p.split(':')[0]}={json.dumps(x) if 'string' in p else x}"
                       for p, x in zip(task["params"].split(", "), values, strict=True))
    body["messages"][1]["content"] += (f"\nPublic example: {inputs}. This prints {json.dumps(wrong)}. "
                                       f"It should print {json.dumps(right)}. Return the corrected function.")
