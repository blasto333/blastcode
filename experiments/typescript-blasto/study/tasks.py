"""Evaluation only. The reference solutions and test cases are never training examples.

Write each question once. The three renderings share the inputs, hand-calculated
answers, statement order and (for repair) the location and nature of the defect.
"""

ARMS = ("current", "syntax", "familiar")


def tasks():
    versions = [_examples(arm) for arm in ARMS]
    for group in zip(*versions, strict=True):
        task = dict(group[0])
        fields = ["source", "broken"] if task["skill"] == "repair" else ["source"]
        for field in fields:
            task[field] = {arm: version.pop(field) for arm, version in zip(ARMS, group)}
        if not all(item == group[0] for item in group):
            raise ValueError(f"Unmatched versions of {task['id']}")
        yield task


def _examples(arm):
    ts = arm != "current"
    familiar = arm == "familiar"
    const = "const" if ts else "let"
    mutable = "let" if ts else "let mut"
    eq = "===" if ts else "=="

    def types(params):
        return params.replace(": str", ": string").replace(": bool", ": boolean") if ts else params

    def out(*pieces):
        call = "console.log" if familiar else "print"
        return f"{call}({', '.join(pieces)});"

    def choose(test, yes, no):
        return f"{test} ? {yes} : {no}" if ts else f"if {test} {{ {yes} }} else {{ {no} }}"

    def branch(test):
        return f"if ({test}) {{" if ts else f"if {test} {{"

    def each(name, items):
        return f"for (const {name} of {items}) {{" if ts else f"for {name} in {items} {{"

    def count(limit):
        return f"for (let i = 0; i < {limit}; i++) {{" if ts else f"for i in 0..{limit} {{"

    def repeat(test):
        return f"while ({test}) {{" if ts else f"while {test} {{"

    def text(op, value, *args):
        methods = {"trim": "trim", "upper": "toUpperCase", "lower": "toLowerCase",
                   "contains": "includes", "starts_with": "startsWith",
                   "ends_with": "endsWith", "replace": "replaceAll"}
        if familiar:
            return f"{value}.{methods[op]}({', '.join(args)})"
        return f"text.{op}({', '.join((value, *args))})"

    def helper(name, params, result, value):
        if ts:
            result = {"str": "string", "bool": "boolean"}.get(result, result)
            return (f"function {name}({types(params)}): {result} {{", f"    return {value};", "}", "")
        return (f"fn {name}({params}) -> {result} !pure {{", f"    {value}", "}", "")

    def example(skill, name, params, request, cases, body, prefix=(), defect=None):
        opening = f"function main({types(params)}): void {{" if ts else f"fn main({params}) {{"
        lines = [*prefix, opening, *("    " + line for line in body), "}"]
        arguments = [pair.split(": ") for pair in params.split(", ")] if params else []
        tests = [[[str(s) for s in args], str(answer) + "\n"] for args, answer in cases]
        task = dict(id=skill + "-" + name, skill=skill, request=request, params=arguments,
                    source="\n".join(lines) + "\n", cases=tests)
        if defect:
            number, bad_line = defect
            lines[number - 1] = "    " + bad_line
            task.update(line=number, broken="\n".join(lines) + "\n")
        return task

    def read(name, params, args, answer, *body, prefix=()):
        return example("read", name, params, "Predict the exact output.", [(args, answer)], body, prefix)

    def write(name, params, request, cases, *body, prefix=()):
        return example("write", name, params, request, cases, body, prefix)

    def repair(name, params, request, cases, number, bad_line, *body, prefix=()):
        return example("repair", name, params, request, cases, body, prefix, (number, bad_line))

    # Reading. Bind the inputs to names, then predict the printed lines.
    yield read("locker", "aisle: u16, slot: u16", [7, 4], 704,
               out("aisle * 100 + slot"))
    yield read("chalk", "sticks: u32", [29], "5\n1",
               f"{const} packs = sticks / 7;", out("packs + 1"), out("sticks % 7"))
    yield read("median", "low: i32, high: i32", [-10, 3], -3,
               out("(low + high) / 2"))
    yield read("rounds", "points: u32, bonus: u32", [9, 2], 33,
               out("triple(points + bonus)"),
               prefix=helper("triple", "n: u32", "u32", "n * 3"))
    yield read("layout", "rows: u32, cols: u32", [4, 0], "4 by 0\n0",
               out("rows", '" by "', "cols"), out("rows * cols"))
    yield read("bytes", "pages: u64", [5000000], 5120000000,
               out("pages * 1024"))
    yield read("lift", "level: i32, floors: i32", [-2, 5], "3\n2",
               f"{mutable} stop = level + floors;", out("stop"), "stop = stop - 1;", out("stop"))
    yield read("split", "coins: u32, guests: u32", [8, 0], 8,
               out(choose(f"guests {eq} 0", "coins", "coins / guests")))

    yield read("park", "closed: bool, guided: bool", ["true", "true"], "true",
               out("!closed || guided"))
    yield read("dock", "weight: u32", [85], "amber",
               branch("weight > 85"), "    " + out('"red"'), "} else {", "    " + out('"amber"'), "}")
    yield read("pass", "visits: u32, guest: bool", [4, "true"], 6,
               f"{const} fee = " + choose("visits >= 4 && !guest", "2", "6") + ";", out("fee"))
    yield read("defer", "paid: bool, late: bool", ["false", "false"], "Wait",
               out(choose("paid || late", '"Decide"', '"Wait"')))
    yield read("tide", "cm: i32", [-5], "low\ntrue",
               out(choose("cm < 0", '"low"', '"high"')), out("cm <= -5"))
    yield read("mail", "area: str", ["NE"], "East",
               out(choose(f'area {eq} "NE"', '"East"', '"West"')))
    yield read("ramp", "left: u32, right: u32", [3, 7], 4,
               out("gap(left, right)"),
               prefix=helper("gap", "a: u32, b: u32", "u32", choose("a > b", "a - b", "b - a")))
    yield read("flags", "ready: bool, signed: bool, free: bool", ["true", "false", "true"], "true\nfalse",
               out("ready && (signed || free)"), out("!ready || signed"))

    yield read("pod", "pod: str", ["  y-8  "], "[Y-8]",
               out('"["', text("upper", text("trim", "pod")), '"]"'))
    yield read("trail", "path: str", ["a::B:c"], "a//B/c",
               out(text("replace", "path", '":"', '"/"')))
    yield read("case", "label: str", ["Café"], "CAFé\ncafé",
               out(text("upper", "label")), out(text("lower", "label")))
    yield read("alarm", "note: str", ["LOST key"], "true\nfalse",
               out(text("contains", "note", '"key"')), out(text("contains", "note", '"lost"')))
    yield read("shade", "paint: str", ["blue "], "No",
               out(choose(text("ends_with", "paint", '"ue"'), '"Yes"', '"No"')))
    yield read("empty", "cell: str", [""], "cell=[]",
               out('"cell=["', text("trim", "cell"), '"]"'))
    yield read("reef", "tag: str", ["  RED50"], "true",
               f"{const} clean = " + text("lower", text("trim", "tag")) + ";",
               out(text("starts_with", "clean", '"red"')))
    yield read("reply", "word: str", [" Up "], "Up?\nUP!",
               out("clean(word)", '"?"'), out(text("upper", "clean(word)"), '"!"'),
               prefix=helper("clean", "raw: str", "str", text("trim", "raw")))

    yield read("fund", "seed: u32", [5], 24,
               f"{mutable} balance = seed;", f"{const} gifts = [seed, 3, 11];",
               each("gift", "gifts"), "    balance = balance + gift;", "}", out("balance"))
    yield read("odds", "n: u32", [3], "1\n3\n5",
               count("n"), "    " + out("i * 2 + 1"), "}")
    yield read("blank", "rows: u32", [0], "Done",
               count("rows"), "    " + out('"Next"'), "}", out('"Done"'))
    yield read("mix", "a: str, b: str", ["b", "A"], "A\nB\nA",
               f"{const} queue = [b, a, b];", each("word", "queue"), "    " + out(text("upper", "word")), "}")
    yield read("spill", "litres: u32", [15], "9\n3",
               f"{mutable} tank = litres;", repeat("tank >= 6"), "    tank = tank - 6;", "    " + out("tank"), "}")
    yield read("powers", "limit: u32", [9], 16,
               f"{mutable} size: u32 = 1;", repeat("size < limit"), "    size = size * 2;", "}", out("size"))
    yield read("cold", "cutoff: i32", [0], 2,
               f"{const} readings = [-1, 2, -3, 0];", f"{mutable} hits = 0;",
               each("temp", "readings"), "    " + branch("temp < cutoff"), "        hits = hits + 1;",
               "    }", "}", out("hits"))
    yield read("bounce", "steps: u32", [4], "true",
               f"{mutable} high = true;", count("steps"), "    high = !high;", "}", out("high"))

    # Writing. Score behavior and the requested parameter types separately.
    yield write("ribbon", "boxes: u32, bow: u32",
                "Each box needs 24 cm of ribbon plus bow cm. Print total cm. Both inputs are at most 500.",
                [([0, 20], 0), ([6, 0], 144), ([7, 11], 245), ([8, 1], 200)],
                out("boxes * (24 + bow)"))
    yield write("pin", "pin: u16",
                "Print the tens digit of pin on one line and the ones digit on the next.",
                [([0], "0\n0"), ([4], "0\n4"), ([394], "9\n4"), ([1020], "2\n0")],
                out("pin / 10 % 10"), out("pin % 10"))
    yield write("seasons", "weeks: u32",
                "Print the number of full 13-week seasons followed by the number of weeks left, on separate lines.",
                [([0], "0\n0"), ([12], "0\n12"), ([39], "3\n0"), ([98], "7\n7")],
                out("weeks / 13"), out("weeks % 13"))
    yield write("altitude", "ground: i32, ladder: i32, pit: i32",
                "Print ground plus ladder minus pit. All three heights are between -500 and 500.",
                [([0, 0, 0], 0), ([-9, 8, 4], -5), ([17, 4, -8], 29), ([0, 4, 0], 4)],
                out("ground + ladder - pit"))
    yield write("bundles", "boxes: u64, loose: u64",
                "There are 4096 beads in each box. Print the bead count including loose beads. Inputs are at most 10000000.",
                [([0, 0], 0), ([3, 20], 12308), ([2000000, 2], 8192000002)],
                out("boxes * 4096 + loose"))
    yield write("shift", "slots: u32, start: u32, moves: u32",
                "Slots run from 0 to slots minus 1. Move forward moves steps from start and wrap around. "
                "Print the final slot. Slots is positive, start is valid and inputs are at most 500.",
                [([7, 2, 0], 2), ([8, 6, 2], 0), ([5, 4, 17], 1), ([1, 0, 6], 0)],
                out("(start + moves) % slots"))
    yield write("lunch", "diners: u32, cost: u32",
                "Print the whole cost per diner, rounded down. If diners is zero print 0.",
                [([0, 9], 0), ([2, 19], 9), ([3, 0], 0), ([8, 32], 4)],
                out(choose(f"diners {eq} 0", "0", "cost / diners")))
    yield write("games", "wins: u32, draws: u32",
                "A win earns 5 points and a draw earns 2. Print the points and then the total games "
                "on separate lines. There are no losses. Inputs are at most 100.",
                [([0, 0], "0\n0"), ([7, 0], "35\n7"), ([0, 2], "4\n2"), ([4, 3], "26\n7")],
                out("wins * 5 + draws * 2"), out("wins + draws"))

    yield write("oven", "heat: i32",
                'Print "warm" if heat is between 36 and 44 inclusive or "adjust" otherwise.',
                [([-1], "adjust"), ([36], "warm"), ([40], "warm"), ([44], "warm"), ([45], "adjust")],
                out(choose("heat >= 36 && heat <= 44", '"warm"', '"adjust"')))
    yield write("pickup", "paid: bool, voucher: bool, frozen: bool",
                "Print true if either paid or voucher is true and the order is not frozen. Otherwise print false.",
                [(["true", "false", "false"], "true"), (["false", "true", "false"], "true"),
                 (["true", "true", "true"], "false"), (["false", "false", "false"], "false")],
                out("(paid || voucher) && !frozen"))
    yield write("valve", "open: bool, leak: bool",
                'Print "Close" when both inputs are true, "Open" when both are false or "Hold" otherwise.',
                [(["false", "false"], "Open"), (["true", "true"], "Close"),
                 (["false", "true"], "Hold"), (["true", "false"], "Hold")],
                branch("open && leak"), "    " + out('"Close"'), "} else {",
                "    " + out(choose("open || leak", '"Hold"', '"Open"')), "}")
    yield write("heats", "red: u32, blue: u32",
                'If red and blue are equal print "Tie". Otherwise print the higher score.',
                [([0, 0], "Tie"), ([15, 15], "Tie"), ([3, 16], 16), ([6, 2], 6)],
                branch(f"red {eq} blue"), "    " + out('"Tie"'), "} else {",
                "    " + out(choose("red > blue", "red", "blue")), "}")
    yield write("lanes", "lane: u16",
                'Print "inside" for an even lane number, including 0. Print "outside" for an odd number.',
                [([0], "inside"), ([1], "outside"), ([128], "inside"), ([65535], "outside")],
                out(choose(f"lane % 2 {eq} 0", '"inside"', '"outside"')))
    yield write("carry", "pages: u32, duplex: bool",
                "Print how many sheets to load. Use one page per sheet or two if duplex is true. "
                "A partial sheet counts as one. Pages is at most 10000.",
                [([0, "true"], 0), ([5, "false"], 5), ([5, "true"], 3), ([10, "true"], 5)],
                out(choose("duplex", "(pages + 1) / 2", "pages")))
    yield write("rebill", "rate: u32, minutes: u32",
                "The first 3 minutes are free. Each later minute costs rate. "
                "Print the total cost. Inputs are at most 1000.",
                [([6, 0], 0), ([3, 3], 0), ([2, 4], 2), ([6, 9], 36)],
                out(choose("minutes > 3", "(minutes - 3) * rate", "0")))
    yield write("quota", "count: u32, goal: u32",
                'Print "met" or "short" on the first line depending on whether count reached goal. '
                "Print the absolute difference on the second line.",
                [([0, 0], "met\n0"), ([2, 5], "short\n3"), ([9, 1], "met\n8")],
                out(choose("count >= goal", '"met"', '"short"')),
                out(choose("count >= goal", "count - goal", "goal - count")))

    yield write("docktag", "bay: str, code: str",
                'Trim the spaces from both ends of each input. Print bay followed by " / " and code in uppercase. '
                "Use ASCII. Keep bay case unchanged.",
                [([" B7 ", "t1"], "B7 / T1"), (["", " u "], " / U"), (["east", " 3x "], "east / 3X")],
                out(text("trim", "bay"), '" / "', text("upper", text("trim", "code"))))
    yield write("stamp", "word: str",
                'Print the ASCII word in lowercase on one line and in uppercase inside parentheses on the next.',
                [(["LiMe"], "lime\n(LIME)"), (["A3"], "a3\n(A3)"), ([""], "\n()")],
                out(text("lower", "word")), out('"("', text("upper", "word"), '")"'))
    yield write("parts", "sku: str",
                'Print true if the ASCII sku begins with "ax-" ignoring case, otherwise false.',
                [(["ax-"], "true"), (["Ax-6"], "true"), (["tax-4"], "false"), ([""], "false")],
                out(text("starts_with", text("lower", "sku"), '"ax-"')))
    yield write("green", "note: str",
                'Print "ok" if note contains "lime" but does not contain "red". Print "check" otherwise. '
                "Match case exactly.",
                [(["lime"], "ok"), (["Lime"], "check"), (["lime red"], "check"), (["slime"], "ok")],
                f"{const} lime = " + text("contains", "note", '"lime"') + ";",
                f"{const} red = " + text("contains", "note", '"red"') + ";",
                out(choose("lime && !red", '"ok"', '"check"')))
    yield write("journal", "entry: str",
                'Remove spaces from both ends. Replace each remaining space with a plus sign. Print the result.',
                [(["   "], ""), (["a  b  "], "a++b"), ([" x y z "], "x+y+z"), (["hi"], "hi")],
                out(text("replace", text("trim", "entry"), '" "', '"+"')))
    yield write("prefix", "code: str, label: str",
                'If code starts with "Q", print label alone. Otherwise print code followed by "-" and label. '
                "Match case exactly.",
                [(["Q9", "Toy"], "Toy"), (["q", "Pen"], "q-Pen"), (["", ""], "-"), (["Q", "Q"], "Q")],
                branch(text("starts_with", "code", '"Q"')), "    " + out("label"), "} else {",
                "    " + out("code", '"-"', "label"), "}")
    yield write("parcelid", "code: str",
                'Print "Local" if the trimmed code ends in "-L" and "Send" otherwise. Match case exactly.',
                [([" P-L "], "Local"), (["P-l"], "Send"), (["-L9"], "Send"), ([""], "Send")],
                out(choose(text("ends_with", text("trim", "code"), '"-L"'), '"Local"', '"Send"')))
    yield write("quiet", "word: str",
                'Replace every "!" by ".". Then print the result in lowercase. Use ASCII.',
                [(["STOP!!"], "stop.."), (["Oh!No"], "oh.no"), ([""], ""), (["Yes"], "yes")],
                out(text("lower", text("replace", "word", '"!"', '"."'))))

    yield write("rungs", "steps: u32",
                'Print successive multiples of 3 starting at 3, one per line, for steps lines. '
                'Then print "Top". Steps is at most 10.',
                [([0], "Top"), ([1], "3\nTop"), ([3], "3\n6\n9\nTop"), ([5], "3\n6\n9\n12\n15\nTop")],
                count("steps"), "    " + out("(i + 1) * 3"), "}", out('"Top"'))
    yield write("decay", "size: u32",
                "Print size, then repeatedly halve it rounding down, printing each result up to and including "
                "the first zero. Use one line per number.",
                [([0], "0"), ([1], "1\n0"), ([6], "6\n3\n1\n0"), ([16], "16\n8\n4\n2\n1\n0")],
                f"{mutable} n = size;", out("n"), repeat("n > 0"), "    n = n / 2;", "    " + out("n"), "}")
    yield write("drops", "a: i32, b: i32, c: i32",
                "Print the sum of only the negative inputs. Inputs are between -100 and 100. Print 0 for no negatives.",
                [([3, 0, 3], 0), ([-1, -2, -3], -6), ([4, -8, -2], -10), ([-9, 7, 0], -9)],
                f"{mutable} sum: i32 = 0;", f"{const} values = [a, b, c];",
                each("v", "values"), "    " + branch("v < 0"), "        sum = sum + v;", "    }", "}", out("sum"))
    yield write("wave", "turns: u32",
                'Print "up" and "down" on alternating lines starting with "up" for turns lines. '
                'Then print "stop". Turns is at most 10.',
                [([0], "stop"), ([2], "up\ndown\nstop"), ([3], "up\ndown\nup\nstop")],
                count("turns"), "    " + out(choose(f"i % 2 {eq} 0", '"up"', '"down"')), "}", out('"stop"'))
    yield write("trio", "one: str, two: str, three: str",
                'Trim surrounding spaces on each input and print it on a separate line in order. '
                'Skip empty results. Finish with a line containing ".".',
                [(["", "", ""], "."), (["cat ", " ", " dog"], "cat\ndog\n."), (["a", "b", "b"], "a\nb\nb\n.")],
                f"{const} words = [one, two, three];", each("word", "words"),
                f"    {const} clean = " + text("trim", "word") + ";",
                "    " + branch(f'!(clean {eq} "")'), "        " + out("clean"), "    }", "}", out('"."'))
    yield write("grow", "hours: u32",
                "You start with 3 cells. Every hour each cell becomes two cells. Print the final number after "
                "the given number of hours. The input is at most 12.",
                [([0], 3), ([1], 6), ([5], 96), ([12], 12288)],
                f"{mutable} cells: u32 = 3;", count("hours"), "    cells = cells * 2;", "}", out("cells"))
    yield write("track", "low: u32, high: u32",
                "Print how many of 2, 4, 4, 7, 10 are within the inclusive range from low to high. Count both fours.",
                [([0, 0], 0), ([4, 4], 2), ([1, 10], 5), ([5, 10], 2)],
                f"{const} marks = [2, 4, 4, 7, 10];", f"{mutable} hits = 0;",
                each("mark", "marks"), "    " + branch("mark >= low && mark <= high"), "        hits = hits + 1;",
                "    }", "}", out("hits"))
    yield write("zigzag", "n: u32",
                "Start at 0. Add 1, subtract 2, add 3 and so on through n inclusive. Print the final value. "
                "The input is at most 50.",
                [([0], 0), ([1], 1), ([2], -1), ([5], 3), ([12], -6)],
                f"{mutable} total: i32 = 0;", f"{mutable} step: i32 = 1;", count("n"),
                "    total = total + step;", "    step = " + choose("step > 0", "-step - 1", "-step + 1") + ";",
                "}", out("total"))

    # Repair. Each starter compiles but fails at least one shared test.
    yield repair("fence", "width: u32, depth: u32",
                 "Print the perimeter of a rectangle. Both sides are at most 10000.",
                 [([0, 3], 6), ([2, 2], 8), ([6, 5], 22), ([30, 0], 60)],
                 2, out("width + depth * 2"), out("(width + depth) * 2"))
    yield repair("shoes", "pairs: u32",
                 "Print the number of shoes in up to 100 pairs. Each pair has two shoes.",
                 [([0], 0), ([1], 2), ([2], 4), ([15], 30)],
                 2, "return n + 2;" if ts else "n + 2", out("shoes(pairs)"),
                 prefix=helper("shoes", "n: u32", "u32", "n * 2"))
    yield repair("crate", "full: u64, singles: u64",
                 "Each full crate has 30 pieces. Print the piece count including singles. Inputs are at most 200000000.",
                 [([0, 5], 5), ([7, 2], 212), ([200000000, 0], 6000000000)],
                 2, f"{const} pieces = full + singles * 30;",
                 f"{const} pieces = full * 30 + singles;", out("pieces"))
    yield repair("reset", "clicks: u32",
                 "A counter starts at 0 and returns to 0 on every ninth click. Print its final value.",
                 [([0], 0), ([3], 3), ([9], 0), ([20], 2)],
                 2, out("clicks / 9"), out("clicks % 9"))
    yield repair("west", "east: i32, west: i32",
                 "Print the net steps towards the west. A net move east gives a negative result. Inputs are 0 to 100.",
                 [([4, 0], -4), ([4, 4], 0), ([5, 8], 3)],
                 2, out("east - west"), out("west - east"))
    yield repair("meter", "stored: u32, used: u32",
                 "Print remaining power, then used power on the next line. Used never exceeds stored.",
                 [([0, 0], "0\n0"), ([9, 9], "0\n9"), ([10, 6], "4\n6")],
                 3, out("stored"), out("stored - used"), out("used"))
    yield repair("sand", "buckets: u16",
                 "Each bag holds 4 buckets of sand. Round up and print the number of bags needed for at most 500 buckets.",
                 [([0], 0), ([1], 1), ([4], 1), ([13], 4)],
                 2, out("buckets / 4"), out("(buckets + 3) / 4"))
    yield repair("warmth", "hot: i32, cold: i32",
                 "Print the average of hot and cold, truncating toward zero. Inputs are between -100 and 100.",
                 [([-1, -8], -4), ([6, 0], 3), ([21, 7], 14)],
                 2, "return a + b / 2;" if ts else "a + b / 2", out("mean(hot, cold)"),
                 prefix=helper("mean", "a: i32, b: i32", "i32", "(a + b) / 2"))

    yield repair("sprout", "day: u32",
                 'Print "ready" starting on day 8 and "wait" before then.',
                 [([0], "wait"), ([7], "wait"), ([8], "ready"), ([9], "ready")],
                 2, branch("day > 8"), branch("day >= 8"), "    " + out('"ready"'),
                 "} else {", "    " + out('"wait"'), "}")
    yield repair("switch", "first: bool, second: bool",
                 "Print true only if both switches are on. Print false otherwise.",
                 [(["false", "true"], "false"), (["true", "false"], "false"),
                  (["true", "true"], "true"), (["false", "false"], "false")],
                 2, out("first || second"), out("first && second"))
    yield repair("basket", "amount: u32, maximum: u32",
                 "Print amount capped at maximum.",
                 [([0, 1], 0), ([6, 2], 2), ([8, 8], 8), ([4, 0], 0)],
                 2, out(choose("amount > maximum", "amount", "maximum")),
                 out(choose("amount > maximum", "maximum", "amount")))
    yield repair("archive", "days: u32, pinned: bool",
                 'Print "keep" for pinned notes or notes at most 30 days old. Print "file" otherwise.',
                 [([0, "false"], "keep"), ([30, "false"], "keep"), ([31, "true"], "keep"), ([41, "false"], "file")],
                 2, f"{const} keep = !pinned || days <= 30;",
                 f"{const} keep = pinned || days <= 30;", out(choose("keep", '"keep"', '"file"')))
    yield repair("zero", "delta: i32",
                 "Print true for negative values and false for all other values.",
                 [([-8], "true"), ([0], "false"), ([1], "false")],
                 2, "return n <= 0;" if ts else "n <= 0", out("below(delta)"),
                 prefix=helper("below", "n: i32", "bool", "n < 0"))
    yield repair("grade", "mark: u16",
                 'Print "B" from 70 up to but excluding 80. Print "Other" for all other marks.',
                 [([68], "Other"), ([70], "B"), ([76], "B"), ([80], "Other")],
                 2, branch("mark >= 70 || mark < 80"), branch("mark >= 70 && mark < 80"),
                 "    " + out('"B"'), "} else {", "    " + out('"Other"'), "}")
    yield repair("cancel", "busy: bool, urgent: bool",
                 'Print "later" when busy unless urgent. In all other cases print "now".',
                 [(["true", "false"], "later"), (["true", "true"], "now"), (["false", "false"], "now")],
                 2, out(choose("busy && urgent", '"later"', '"now"')),
                 out(choose("busy && !urgent", '"later"', '"now"')))
    yield repair("multiple", "ticket: u32",
                 "Print true if ticket is a multiple of five including zero and false otherwise.",
                 [([0], "true"), ([1], "false"), ([15], "true"), ([22], "false")],
                 2, out(f"ticket / 5 {eq} 0"), out(f"ticket % 5 {eq} 0"))

    yield repair("entry", "handle: str",
                 'Print "@" followed by the ASCII handle in lowercase. Keep punctuation.',
                 [(["PINE!"], "@pine!"), ([""], "@"), (["Az2"], "@az2")],
                 2, out('"@"', text("upper", "handle")), out('"@"', text("lower", "handle")))
    yield repair("marquee", "act: str, room: str",
                 'Print room followed by one space and act, with spaces trimmed from both ends of each input.',
                 [(["Duo", "Z "], "Z Duo"), (["  A", " R1 "], "R1 A"), (["", ""], " ")],
                 3, out("hall", '" "', "act"),
                 f"{const} hall = " + text("trim", "room") + ";", out("hall", '" "', text("trim", "act")))
    yield repair("dash", "key: str",
                 'Print key with all underscores changed to dashes. Preserve original dashes.',
                 [(["a_b_c"], "a-b-c"), (["--"], "--"), ([""], ""), (["__"], "--")],
                 2, out(text("replace", "key", '"-"', '"_"')), out(text("replace", "key", '"_"', '"-"')))
    yield repair("record", "name: str",
                 'Print true if name ends with ".log" or false otherwise. Match case exactly.',
                 [([".log"], "true"), (["host.log"], "true"), ([".log.txt"], "false"), (["X.LOG"], "false")],
                 2, out(text("starts_with", "name", '".log"')), out(text("ends_with", "name", '".log"')))
    yield repair("bird", "word: str",
                 'Print true if the ASCII word contains "owl" anywhere, ignoring case. Print false otherwise.',
                 [(["FOWL"], "true"), (["howler"], "true"), (["Owl"], "true"), ([""], "false")],
                 2, f"{const} folded = " + text("trim", "word") + ";",
                 f"{const} folded = " + text("lower", "word") + ";", out(text("contains", "folded", '"owl"')))
    yield repair("receipt", "qty: u16, item: str",
                 'Print qty followed by " x " and item exactly as supplied.',
                 [([0, "Lamp"], "0 x Lamp"), ([4, ""], "4 x "), ([16, "A B"], "16 x A B")],
                 2, out("item", '" x "', "qty"), out("qty", '" x "', "item"))
    yield repair("notes", "raw: str",
                 "Print the original text on the first line. On the second line remove surrounding spaces and "
                 "change ASCII letters to uppercase.",
                 [([" hi "], " hi \nHI"), (["a B"], "a B\nA B"), ([""], "\n")],
                 3, out(text("upper", "raw")), out("raw"), out(text("upper", text("trim", "raw"))))
    yield repair("blank", "reply: str",
                 'Print "skip" if reply is empty or contains only spaces. Otherwise print "next".',
                 [([""], "skip"), (["  "], "skip"), ([" x "], "next")],
                 2, branch(f'reply {eq} ""'), branch(text("trim", "reply") + f' {eq} ""'),
                 "    " + out('"skip"'), "} else {", "    " + out('"next"'), "}")

    yield repair("trains", "trips: u32",
                 'Print the trip numbers from 1 through trips on separate lines, then print "End". Trips is at most 12.',
                 [([0], "End"), ([1], "1\nEnd"), ([3], "1\n2\n3\nEnd")],
                 3, "    " + out("i"), count("trips"), "    " + out("i + 1"), "}", out('"End"'))
    yield repair("tiles", "a: u32, b: u32, c: u32",
                 "Print the sum of all three inputs. Each input is at most 1000.",
                 [([0, 0, 0], 0), ([5, 2, 1], 8), ([0, 4, 0], 4), ([7, 0, 6], 13)],
                 2, f"{const} tiles = [a, a, c];",
                 f"{const} tiles = [a, b, c];", f"{mutable} sum: u32 = 0;", each("tile", "tiles"),
                 "    sum = sum + tile;", "}", out("sum"))
    yield repair("drain", "litres: u32",
                 "Keep removing full buckets of 7 litres. Print the leftover litres. Start with at most 500 litres.",
                 [([0], 0), ([6], 6), ([7], 0), ([18], 4), ([21], 0)],
                 3, repeat("left > 7"), f"{mutable} left = litres;", repeat("left >= 7"),
                 "    left = left - 7;", "}", out("left"))
    yield repair("rev", "start: u32, times: u32",
                 "Start with start points. Triple the points repeatedly as specified by times and print the final count. "
                 "Start is at most 20 and times is at most 10.",
                 [([0, 1], 0), ([3, 0], 3), ([2, 3], 54), ([4, 1], 12)],
                 4, "    points = points + 3;", f"{mutable} points = start;", count("times"),
                 "    points = points * 3;", "}", out("points"))
    yield repair("triple", "a: str, b: str, c: str",
                 "Print all three inputs in order, one per line. Remove surrounding spaces and keep letter case.",
                 [(["a", " b ", " C"], "a\nb\nC"), (["", "X", ""], "\nX\n"), (["K", "K", "K"], "K\nK\nK")],
                 4, "    " + out(text("upper", "s")),
                 f"{const} names = [a, b, c];", each("s", "names"), "    " + out(text("trim", "s")), "}")
    yield repair("sensors", "a: i32, b: i32, c: i32",
                 "Print the number of inputs equal to zero.",
                 [([0, 0, 0], 3), ([-1, 0, 1], 1), ([7, 8, -3], 0), ([0, 1, 0], 2)],
                 5, "    " + branch("n <= 0"), f"{const} values = [a, b, c];", f"{mutable} hits = 0;",
                 each("n", "values"), "    " + branch(f"n {eq} 0"), "        hits = hits + 1;", "    }", "}",
                 out("hits"))
    yield repair("clock", "ticks: u32",
                 "A light starts off. It changes state once per tick. Print true if it ends on and false otherwise. "
                 "Ticks is at most 500.",
                 [([0], "false"), ([1], "true"), ([6], "false"), ([9], "true")],
                 2, f"{mutable} light = true;", f"{mutable} light = false;", count("ticks"),
                 "    light = !light;", "}", out("light"))
    yield repair("stripe", "length: u32",
                 "Print the numbers starting at length and decreasing by 1 down through 1. Print one number per line, "
                 'then print "Done". Length is at most 12.',
                 [([0], "Done"), ([1], "1\nDone"), ([4], "4\n3\n2\n1\nDone")],
                 4, "    " + out("length"), f"{mutable} left = length;", repeat("left > 0"),
                 "    " + out("left"), "    left = left - 1;", "}", out('"Done"'))
