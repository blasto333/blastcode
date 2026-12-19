"""Reconstruct session 04 from the pinned public exercises. No inference by default."""
import argparse
from collections import Counter
import hashlib
import http.client
import json
from pathlib import Path
import re
import sys

from spellings import lower, translate

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
sys.path.insert(0, str(DATA))
from generate import bound_prompt, writing_prompt

PLAN = HERE / "protocol.json"
ARMS = ("short", "long")
NAMES = {"str": "string", "bool": "boolean"}
TYPES = re.compile(r"\b(str|bool)\b")
MODEL = "qwen2.5-coder-1.5b-instruct"


def digest(value):
    if not isinstance(value, str):
        value = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(value.encode()).hexdigest()


def family(source):
    if re.search(r"\bfor \w+ in ", source):
        return "loop"
    if source.count("fn ") > 1:
        return "helper"
    if any(fragment in source for fragment in ("if ", "&&", "||")):
        return "branch"
    return "text-operation" if "text." in source else "other"


def select():
    """Rank by identity alone, separately for each skill and exposure."""
    training = [row for file in [*DATA.glob("*train.json"), *DATA.glob("training-v2/*/*.json")]
                for row in json.loads(file.read_text())]
    seen = {row["source"].strip() for row in training}
    tasks = {row["task"].strip() for row in training}
    suites = {
        "reading": [*DATA.glob("*-reading.json"), DATA / "reading.json",
                    DATA / "fresh-reading-v2/reading.json"],
        "writing": [*DATA.glob("*-writing.json"), DATA / "text-transfer.json",
                    DATA / "fresh-writing-v2/tasks.json", DATA / "probes.json",
                    DATA / "holdout.json", DATA / "tasks.json"],
    }
    pool, chosen = {}, {}
    for skill, paths in suites.items():
        rows, excluded = {}, Counter()
        for path in sorted(paths):
            for row in json.loads(path.read_text()):
                key = f"{path.relative_to(DATA)}:{row['id']}"
                source = row.get("source", "")
                types = set(TYPES.findall(source))
                if not source:
                    excluded["no_reference_source"] += 1
                elif not types:
                    excluded["no_relevant_type"] += 1
                elif source.strip() in seen or row.get("task", "-").strip() in tasks:
                    excluded["training"] += 1
                elif types != set(TYPES.findall(row.get("task", source))):
                    excluded["request_source_mismatch"] += 1
                else:
                    group = "dual" if len(types) == 2 else "text" if "str" in types else "boolean"
                    rows[key] = (row, group)
        pool[skill] = dict(excluded=excluded, eligible=Counter(group for _, group in rows.values()))
        chosen[skill] = {}
        for group, n in (("text", 12), ("boolean", 12), ("dual", 8)):
            ranked = sorted((k for k in rows if rows[k][1] == group), key=digest)
            if len(ranked) < n:
                raise ValueError(group)
            for key in ranked[:n]:
                chosen[skill][key] = rows[key]
    sources = [r["source"].strip() for skill in chosen.values() for r, _ in skill.values()]
    if len(set(sources)) != 64:
        raise ValueError("duplicate source")
    return pool, chosen


def wording(text, arm):
    # Only for the fixed examples and English requests audited before the run.
    return text if arm == "short" else TYPES.sub(lambda match: NAMES[match[0]], text)


def damaged(source, arm, kind):
    token = "str" if kind == "text" else "bool"
    word = token if arm == "short" else NAMES[token]
    slot = re.search(rf"\b{word}\b", source)
    if not slot or "TYPE" in source:
        raise ValueError("missing or ambiguous repair slot")
    return source[:slot.start()] + "TYPE" + source[slot.end():]


def request(skill, row, arm, kind=None):
    source = translate(row["source"], "short", arm)
    contexts = DATA / "contexts"
    if skill == "reading":
        system = (contexts / "reading.txt").read_text()
        # Quote inputs once, using the original main signature.
        bound = bound_prompt(row["source"], row["args"])
        user = source.rstrip() + bound.removeprefix(row["source"].rstrip())
    elif skill == "writing":
        system = (contexts / "focus-write.txt").read_text()
        user = wording(writing_prompt(row), arm)
    else:
        guide = (contexts / "short-v3.txt").read_text()
        system = re.search(r"Use str for text, bool for booleans, .*?integers\.", guide)[0]
        meaning = "text" if kind == "text" else "a true or false value"
        user = (f"Fix this Blasto program. TYPE stands for {meaning}. Replace only TYPE "
                "with the correct type name. Keep everything else exactly as it is. "
                "Return the entire program without Markdown or explanation.\n\n"
                + damaged(source, arm, kind))
    return dict(model=MODEL, temperature=0, seed=42, max_tokens=64 if skill == "reading" else 384,
                messages=[dict(role="system", content=wording(system, arm)),
                          dict(role="user", content=user)])


def prepare():
    pool, selected = select()
    manifest = []
    requests = {}
    for skill in ("reading", "writing", "repair"):
        tasks = selected["reading" if skill == "repair" else skill]
        for i, (key, (row, group)) in enumerate(tasks.items()):
            source = row["source"]
            alternative = translate(source)
            if (alternative == source or alternative != wording(source, "long")
                    or lower(alternative, "long") != source or "test " in source):
                raise ValueError(key)
            for wrong, arm in ((source, "long"), (alternative, "short")):
                try:
                    lower(wrong, arm)
                except ValueError:
                    continue
                raise ValueError("accepted wrong arm")
            kind = None
            if skill == "repair":
                kind = group if group != "dual" else ("text", "boolean")[i % 2]
            item = dict(skill=skill, key=key, group=group, family=family(source),
                        source_sha256=digest(source), row_sha256=digest(row),
                        expected_sha256=digest(row["cases"] if skill == "writing"
                                               else [row["args"], row["expected"]]))
            if kind:
                item["repair_type"] = kind
            hashes = {}
            for arm in ARMS[::(-1 if i % 2 else 1)]:
                body = request(skill, row, arm, kind)
                hashes[arm] = digest(body)
                requests[skill, key, arm] = (row, body)
            if hashes["short"] == hashes["long"]:
                raise ValueError(key)
            item["request_sha256"] = hashes
            manifest.append(item)
    return dict(pool=pool, pairs=manifest), requests


def verify():
    plan = json.loads(PLAN.read_text())
    data, requests = prepare()
    if data != plan["sample"]:
        raise ValueError("frozen sample, data or requests changed")
    return plan, requests


def generate(directory, requests):
    """Reserve each request before posting. Never silently retry an interrupted call."""
    directory.mkdir(exist_ok=True)
    for (skill, key, arm), (_, body) in requests.items():
        path = directory / (digest([skill, key, arm]) + ".json")
        identifier = dict(skill=skill, key=key, arm=arm, request_sha256=digest(body))
        if path.exists():
            saved = json.loads(path.read_text())
            if not identifier.items() <= saved.items() or "text" not in saved:
                raise ValueError(f"inspect interrupted request {path}")
            continue
        with path.open("x") as file:
            conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
            try:
                conn.request("POST", "/v1/chat/completions", json.dumps(body).encode(),
                             {"Content-Type": "application/json"})
                response = conn.getresponse()
                if response.status != 200:
                    raise RuntimeError(f"local server HTTP {response.status}")
                reply = json.loads(response.read(1024 * 1024))
            finally:
                conn.close()
            answer = reply["choices"][0]
            record = dict(identifier, text=answer["message"]["content"],
                          finish=answer["finish_reason"],
                          prompt_tokens=reply["usage"]["prompt_tokens"],
                          completion_tokens=reply["usage"]["completion_tokens"])
            file.write(json.dumps(record, ensure_ascii=False) + "\n")
        print(skill, key, arm, record["finish"], record["completion_tokens"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generate", type=Path, help="opt in to loopback inference, one file per answer")
    args = parser.parse_args()
    _, requests = verify()
    print(f"Verified {len(requests)} frozen requests.")
    if args.generate:
        generate(args.generate, requests)
