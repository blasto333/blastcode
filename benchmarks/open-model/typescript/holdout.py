"""Unseen evaluation only. Never export these problems or solutions for training."""
import json
import re


def program(signature, body):
    return f"function main({signature}): void {{\n    {body}\n}}"


def tasks():
    def problem(name, params, code, cases, task="", bug=None):
        kind = "repair" if bug else "write" if task else "read"
        return dict(id=f"{kind}-{name}", skill=kind, params=params, code=code,
                    cases=cases, task=task, bug=bug)

    yield problem("kite", "wind: u32, flags: u32",
                  "console.log(wind % 4 + 2 * flags);", [(["19", "6"], "15")])
    yield problem("reef", "depth: i32",
                  'console.log(depth > -3 ? "near" : "deep");', [(["-3"], "deep")])
    yield problem("desk", "room: string",
                  'console.log(room.trim().toLowerCase().includes("ivy"));', [(["  OLIVY "], "true")])
    yield problem("ticket", "adult: boolean, escort: boolean",
                  'console.log(!adult && !escort ? "wait" : "enter");', [(["false", "true"], "enter")])
    yield problem("trail", "low: u32",
                  "let hits = 1; for (const m of [4, 6, 4]) { if (m > low) { hits++; } } console.log(hits);",
                  [(["4"], "2")])
    yield problem("beats", "n: u32",
                  "let x = n; while (x < 13) { x += 4; } console.log(x);", [(["6"], "14")])
    yield problem("steps", "top: u32",
                  "let a = 3; for (let i = 0; i < top; i++) { a += i; } console.log(a);",
                  [(["4"], "9")])
    yield problem("radio", "channel: string",
                  'console.log(`FM/${channel.trim()}!`);', [([" B8 "], "FM/B8!")])

    yield problem("porch", "posts: u32, hooks: u32",
                  "console.log((posts + 2) * hooks);",
                  [(["0", "6"], "12"), (["2", "0"], "0"), (["7", "3"], "27")],
                  "Two posts were added. Print the new number of posts times hooks. Inputs are below 50.")
    yield problem("plaza", "area: u64, booths: u64",
                  "console.log(area - booths * 3);",
                  [(["0", "0"], "0"), (["19", "5"], "4"), (["6000000011", "1"], "6000000008")],
                  "Each booth covers 3 units. Print the uncovered area. The booths always fit.")
    yield problem("label", "item: string, sold: boolean",
                  'console.log(sold ? "gone" : item.trim());',
                  [([" Hat ", "false"], "Hat"), (["cap", "true"], "gone"), ([" ", "false"], "")],
                  'Print "gone" if sold. Otherwise print item with surrounding spaces removed.')
    yield problem("salt", "sample: i32",
                  "console.log(sample < -2 || sample > 9);",
                  [(["-2"], "false"), (["9"], "false"), (["-3"], "true"), (["10"], "true")],
                  "Print true when sample is outside the inclusive range -2 to 9. Otherwise print false.")
    yield problem("spring", "label: string",
                  'console.log(label.toUpperCase().endsWith("-SAP"));',
                  [(["5-sAp"], "true"), (["SAP"], "false"), (["-SapX"], "false")],
                  'Print true if the ASCII label ends in "-sap" ignoring case. Otherwise print false.')
    yield problem("gallery", "first: u32, second: u32, third: u32",
                  "let n = 0; for (const x of [first, second, third]) { if (x % 3 === 0) { n++; } } console.log(n);",
                  [(["2", "4", "1"], "0"), (["3", "5", "9"], "2"), (["0", "0", "0"], "3")],
                  "Print how many of the three inputs are multiples of 3. Count zero.")
    yield problem("sweep", "laps: u32",
                  "for (let i = 0; i < laps; i++) { console.log(i + 4); } console.log(0);",
                  [(["0"], "0"), (["1"], "4\n0"), (["3"], "4\n5\n6\n0")],
                  "Print laps consecutive numbers starting at 4, one per line. Then print 0. At most 8 laps.")
    yield problem("trips", "dock: string, boat: string",
                  'console.log(`${boat.trim()}@${dock.toLowerCase()}`);',
                  [(["T7", " Sky "], "Sky@t7"), (["P", ""], "@p"), (["", "A"], "A@")],
                  "Trim boat. Print it followed by @ then the lowercased ASCII dock on one line. No added spaces.")

    yield problem("crew", "dancers: u32, pairs: u32", "dancers + pairs * 2",
                  [(["3", "2"], "7"), (["4", "0"], "4"), (["0", "0"], "0")],
                  "Print the number of dancers after pairs more pairs join. Inputs are below 100.", "dancers + pairs")
    yield problem("rental", "hours: u32", "hours >= 6",
                  [(["5"], "false"), (["6"], "true"), (["8"], "true")],
                  "Print true for rentals of at least six hours and false otherwise.", "hours > 6")
    yield problem("sound", "quiet: boolean, muted: boolean", "!quiet && !muted",
                  [(["true", "false"], "false"), (["false", "true"], "false"), (["false", "false"], "true")],
                  "Print true only when neither quiet nor muted. Otherwise print false.", "!quiet || !muted")
    yield problem("stripe-start", "stripe: string", 'stripe.startsWith("ax")',
                  [(["ax"], "true"), (["wax"], "false"), (["ax2"], "true"), (["AX"], "false")],
                  'Print true only for stripes starting with "ax" in lowercase.', 'stripe.endsWith("ax")')
    yield problem("cabin", "room: string", "room.trim().toUpperCase()",
                  [([" fox "], "FOX"), ([""], ""), (["Za"], "ZA")],
                  "Print room trimmed and in uppercase. Inputs are ASCII.", "room.trim().toLowerCase()")
    yield problem("box", "nails: u32", "nails % 8",
                  [(["3"], "3"), (["8"], "0"), (["20"], "4")],
                  "Print the nails remaining after filling as many packs of eight as possible.", "nails % 7")
    yield problem("jacket", "temp: i32", 'temp < 2 ? "coat" : "shirt"',
                  [(["-2"], "coat"), (["2"], "shirt"), (["9"], "shirt")],
                  'Print "coat" below 2 and "shirt" otherwise.', 'temp < 2 ? "shirt" : "coat"')
    yield problem("net", "newer: i32, older: i32", "newer - older",
                  [(["5", "-2"], "7"), (["-3", "3"], "-6"), (["1", "1"], "0")],
                  "Print the signed change from older to newer. Both inputs are between -50 and 50.", "older - newer")


def fixture(task, arm):
    data = dict(task, cases=list(task["cases"]))
    if arm == "typescript":
        data["params"] = re.sub(r"\b[ui]\d+\b", "number", data["params"])
    for field in ("code", "bug"):
        if body := data[field]:
            if data["skill"] == "repair":
                body = f"console.log({body});"
            data[field] = program(data["params"], body)
    return data


def messages(task, arm):
    task = fixture(task, arm)
    name, number = ("Blasto", "u32") if arm == "blasto" else ("TypeScript", "number")
    guide = (f"Use {name}. Use exactly the function signature given. Example:\n"
             f"function main(size: {number}): void {{\n    console.log(size + 3);\n}}\n"
             "Use console.log for one line. No imports. Return only the requested answer, no Markdown or explanation.")
    if task["skill"] == "read":
        args, _ = task["cases"][0]
        values = ", ".join(f"{p.split(':')[0]} = {json.dumps(x) if 'string' in p else x}"
                           for p, x in zip(task["params"].split(", "), args, strict=True))
        user = f"Predict the exact printed output only. Inputs: {values}\n{task['code']}"
    elif task["skill"] == "write":
        user = f"Write the full function. {task['task']}\nStart with:\nfunction main({task['params']}): void {{"
    else:
        user = ("Return the entire corrected function. Change only the expression inside console.log. "
                f"{task['task']}\n{task['bug']}")
    return [{"role": "system", "content": guide}, {"role": "user", "content": user}]
