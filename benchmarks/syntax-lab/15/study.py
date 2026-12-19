"""Build the frozen manifest or emit one answer-free local request at a time."""
import hashlib
import http.client
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DATA = ROOT / "benchmarks/open-model"
sys.path.insert(0, str(DATA))
from generate import bound_prompt, writing_prompt

SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
ARMS = ("function", "expression")
READ = "fresh-reading-v2/reading.json"
WRITE = "fresh-writing-v2/tasks.json"
REPAIRS = ["cards-writing.json", "focus-writing.json", "mixed-writing.json", WRITE]
MODEL = "qwen2.5-coder-1.5b-instruct"
OPTIONS = dict(model=MODEL, temperature=0, seed=42, stream=False, cache_prompt=False)
LIMITS = {"reading": 64, "writing": 384, "repair": 384}
TEMPLATE = """Repair the Blasto helper in the broken file below. The task describes the intended behavior.
{task}

Broken file:
{broken}
Compiler diagnostic:
{diagnostic}

Only ?body may change. Preserve every other byte. Do not include main, tests, comments, Markdown or explanations.
{form}"""
FORM = {
    "function": "Return only the complete corrected helper function, including its signature and braces.",
    "expression": "Return only the replacement expression for ?body, without the function wrapper."
}
FAMILIES = {
    "arithmetic": "tiles rides receipt bottles fence tally journey gloves seedpackets league daychange",
    "number choice": "bowls elevator fare bestlap donations",
    "predicate": "hiking pencilcase woodshop",
    "threshold label": "rain sail",
    "text transformation": "headline notes fabric surnames billboard crossword",
    "text selection": "nickname coinflip",
    "text joining": "focus:birdcall attic fresh:birdcall",
}


def digest(x):
    if isinstance(x, str):
        x = x.encode()
    if not isinstance(x, bytes):
        x = json.dumps(x, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()
    return hashlib.sha256(x).hexdigest()


def exercises():
    for skill, paths in (("repair", REPAIRS), ("reading", [READ]), ("writing", [WRITE])):
        for path in paths:
            for row in json.loads((DATA / path).read_bytes()):
                if skill == "repair" and not row.get("helper"):
                    continue
                key = path.split("-")[0] + ":" + row["id"]
                family = row["group"]
                stage = "controls"
                if skill == "repair":
                    family, = (k for k, v in FAMILIES.items()
                               if key in v.split() or row["id"] in v.split())
                    stage = "repeat" if "str" in row["params"] else "primary"
                yield skill + "/" + key, stage, family, path, row


def damage(row):
    lines = row["source"].splitlines(keepends=True)
    assert lines[0].startswith("fn " + row["helper"] + "(")
    assert lines[0].endswith(" !pure {\n") and lines[1].startswith("    ")
    assert lines[2:4] == ["}\n", "\n"] and lines[4].startswith("fn main(")
    lines[1] = "    ?body\n"
    return "".join(lines)


def diagnostic(broken):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "hole.blasto"
        path.write_bytes(broken.encode())
        reports = []
        for flags in ([], ["--suggest"]):
            p = subprocess.run([ROOT / "target/release/blasto", "check", path.name, "--json", *flags],
                               cwd=tmp, capture_output=True, timeout=10)
            assert p.returncode == 1 and not p.stderr and path.read_bytes() == broken.encode()
            reports.append(json.loads(p.stdout))
        report = reports[0]
        assert report == reports[1] and not report.get("edits")
        core = {k: report[k] for k in ("code", "line", "column", "message")}
        assert core == dict(code="parse", line=2, column=5, message="unresolved expression hole")
        return core


def request(skill, row, arm, core):
    if skill == "reading":
        system = (DATA / "contexts/reading.txt").read_text()
        user = bound_prompt(row["source"], row["args"])
    elif skill == "writing":
        system = (DATA / "contexts/cards.txt").read_text()
        user = writing_prompt({"task": row["task"]})
    else:
        cards = (DATA / "contexts/cards.txt").read_text()
        system = cards[cards.index("For a helper,"):]
        user = TEMPLATE.format(task=row["task"], broken=damage(row),
                               diagnostic=json.dumps(core), form=FORM[arm])
    return dict(OPTIONS, max_tokens=LIMITS[skill],
                messages=[dict(role="system", content=system), dict(role="user", content=user)])


def manifest():
    train = [row for p in [*DATA.glob("*train.json"), *(DATA/"training-v2").rglob("*.json")]
             for row in json.loads(p.read_bytes())]
    prompts = {x["task"].strip() for x in train if x.get("task")}
    sources = {x["source"].strip() for x in train}
    items = []
    core = None
    for key, stage, family, path, row in exercises():
        skill = key.split("/")[0]
        assert row["source"].strip() not in sources and row.get("task", "").strip() not in prompts
        item = dict(id=key, stage=stage, family=family, file=path, source_sha256=digest(row["source"]),
                    behavior_sha256=digest(row["cases"] if "cases" in row else [[row["args"], row["expected"]]]))
        if skill == "repair":
            broken = damage(row)
            core = diagnostic(broken)
            start = broken.encode().index(b"?body")
            item.update(broken_sha256=digest(broken), region=[start, start + 5])
        item["requests"] = {arm: digest(request(skill, row, arm, core)) for arm in ARMS}
        items.append(item)
    assert len(items) == len(set(i["id"] for i in items)) == 96
    files = [READ, *REPAIRS, "generate.py", "contexts/reading.txt", "contexts/cards.txt"]
    return dict(session=15, branch="codex/syntax-15", base="main", snapshot=SNAPSHOT,
                shared="56f31debff0de19be12265c1f33cfac3e9c2ea23", arms=ARMS,
                model_sha256="cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
                llama_cpp="b8076 d61290111", context=4096, threads=4, options=OPTIONS, limits=LIMITS,
                files={f: digest((DATA/f).read_bytes()) for f in files}, training_rows_checked=len(train),
                prompts=dict(reading="contexts/reading.txt + generate.bound_prompt(source, args)",
                             writing="contexts/cards.txt + generate.writing_prompt(task)",
                             repair="contexts/cards.txt from 'For a helper,' + template",
                             template=TEMPLATE, form=FORM, diagnostic=core),
                rules=json.loads((HERE/"protocol.json").read_bytes())["rules"], items=items)


def requests(stage):
    plan = json.loads((HERE/"protocol.json").read_bytes())
    tasks = {k: row for k, _, _, _, row in exercises()}
    for i, item in enumerate(plan["items"]):
        if item["stage"] != stage:
            continue
        key = item["id"]
        for arm in ARMS[::(-1 if i % 2 else 1)]:
            data = request(key.split("/")[0], tasks[key], arm, plan["prompts"]["diagnostic"])
            if digest(data) != item["requests"][arm]:
                raise ValueError("request changed: " + key)
            yield key, arm, data


def collect(stage, out):
    if stage not in ("primary", "controls", "repeat"):
        raise ValueError(stage)
    with out.open("x") as f:
        for key, arm, data in requests(stage):
            client = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
            try:
                client.request("POST", "/v1/chat/completions", json.dumps(data), {"Content-Type": "application/json"})
                response = client.getresponse()
                obj = json.loads(response.read())
                if response.status != 200:
                    raise RuntimeError(response.status)
                choice, = obj["choices"]
                usage = obj["usage"]
                record = dict(id=key, arm=arm, request=digest(data), answer=choice["message"]["content"],
                              finish=choice["finish_reason"], prompt=usage["prompt_tokens"],
                              completion=usage["completion_tokens"])
            finally:
                client.close()
            print(json.dumps(record, ensure_ascii=False), file=f, flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["plan"]:
        print(json.dumps(manifest(), indent=2, ensure_ascii=False))
    elif len(sys.argv) == 4 and sys.argv[1] == "collect":
        collect(sys.argv[2], Path(sys.argv[3]))
    else:
        sys.exit("Use plan, or collect {primary,controls,repeat} NEW_FILE")
