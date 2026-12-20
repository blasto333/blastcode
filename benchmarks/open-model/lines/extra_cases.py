"""Extra cases for checking references and scoring reviewed replies. Never add these answers to a model request or training file."""


def _cases(seed):
    # Fixed boundaries and rotating examples. Reusing a seed reproduces every input.
    n = 20 + seed % 80
    letter = chr(ord("A") + seed % 26)
    return {
        "honey-stall": [
            [[flavor, str(jars)], f"{flavor.upper()}\n{8 * jars} oz"]
            for flavor, jars in [("", 0), ("Lime", 2), ("a B", 1), ("fir", n), ("Lot " + letter, 7)]
        ],
        "balloon-count": [
            [[str(n + left), str(n)], f"{left}\n{'Ready' if left >= 12 else 'Blow more'}"]
            for left in [0, 11, 12, 13, n]
        ],
        "radio-dial": [
            [[name], f"({name.strip(' ')})\n{len(name.strip(' '))}"]
            for name in ["", " West", "8 AM  ", "Café", f"  {letter}  {n} "]
        ],
        "paper-chain": [
            [[str(red), str(blue)], f"Links {red + blue}\n{'Balanced' if red == blue else 'Mixed'}"]
            for red, blue in [(n, n), (n - 1, n), (n + 1, n), (0, n), (n, 0)]
        ],
        "sound-effect": [
            [[sound, str(times)], f"{sound.lower()}\n{sound * times}!"]
            for sound, times in [("", 2), ("BOOM", 0), ("DiNg", 1), ("La ", 3), (letter, 5 + n % 6)]
        ],
        "lift-status": [
            [[str(floor), str(change)],
             f"{floor + change}\n{'Basement' if floor + change < 0 else 'Lobby or higher'}"]
            for floor, change in [(n, -n - 1), (n, -n), (-n, n + 1), (0, -n), (-1, 0)]
        ],
        "score-slip": [
            [[team, str(score)], f"{team.replace('/', '+')}\n[{score}]"]
            for team, score in [("", 0), ("A//B/C", 3), ("/", 1), ("Jays", n), (letter + "/B/", 4)]
        ],
        "beach-flag": [
            [[str(wind), str(thunder).lower()],
             f"{wind} mph\n{'Closed' if thunder or wind > 25 else 'Open'}"]
            for wind, thunder in [(0, False), (24, False), (25, True), (26, True), (n + 30, False)]
        ],
        "pet-sitting": [
            [[str(visits), str(tip)], f"{9 * visits}\n{9 * visits + tip}"]
            for visits, tip in [(0, n), (1, 0), (n, 0), (2, n), (n, n)]
        ],
        "audition-pass": [
            [[role, str(age)], f"{'Junior' if age < 16 else 'Senior'}\nRole {role}"]
            for role, age in [("Coach", 15), ("Mouse", 16), ("Child", 0), ("Twin " + letter, 17), ("Host", n)]
        ],
        "rain-gauge": [
            [[str(limit)], f"{above}\n{5 - above}"]
            for limit in [4, 5, 7, 9, n]
            for above in [sum(value > limit for value in (2, 0, 8, 3, 8))]
        ],
        "piano-streak": [
            [[str(days)], f"Days {days}\nMinutes {days * (days + 1)}"]
            for days in [3, 4, 6, 10, n]
        ],
    }


def _inputs(cases, width):
    if not isinstance(cases, list) or len(cases) != 5:
        raise ValueError("Expected five cases per writing task")
    seen = set()
    for case in cases:
        if (not isinstance(case, list) or len(case) != 2 or not isinstance(case[0], list)
                or len(case[0]) != width or not all(isinstance(arg, str) for arg in case[0])
                or not isinstance(case[1], str) or case[1].count("\n") != 1):
            raise ValueError("Expected argument strings and a two-line output")
        seen.add(tuple(case[0]))
    if len(seen) != 5:
        raise ValueError("Repeated inputs in a writing task")
    return seen


def expand(tasks, seed):
    """Replace the five original cases for each task, preserving the input list and task order."""
    if type(seed) is not int or not 1 <= seed <= 999999:
        raise ValueError("Expected an integer seed from 1 to 999999")
    extra = _cases(seed)
    if len(tasks) != len(extra) or {task["id"] for task in tasks} != set(extra):
        raise ValueError("Expected all twelve writing tasks exactly once")
    result = []
    for task in tasks:
        cases = extra[task["id"]]
        width = len(task["params"])
        if _inputs(task["cases"], width) & _inputs(cases, width):
            raise ValueError("Extra inputs overlap the original cases")
        result.append(dict(task, cases=cases))
    return result
