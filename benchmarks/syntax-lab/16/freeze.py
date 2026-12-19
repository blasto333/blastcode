"""Materialize the design before inference. Verify it on every replay."""
from collections import Counter
from hashlib import sha256
import json

import study as s


def fingerprint(path):
    return sha256(path.read_bytes()).hexdigest()


def encoded(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def material():
    training = sorted(s.DATA.glob("*train.json")) + sorted((s.DATA / "training-v2").rglob("*.json"))
    rows = [r for f in training for r in json.loads(f.read_bytes())]
    sources = {r["source"].strip() for r in rows}
    prompts = {r["task"].strip() for r in rows}
    ids = {r["id"] for r in rows}
    tasks = {}
    for skill in s.FILES:
        group = s.tasks(skill)
        assert len(group) == len({r["id"] for r in group}) == 32
        assert sorted(Counter(r["group"] for r in group).values()) == [8]*4
        for r in group:
            assert r["source"].strip() not in sources
            assert r["id"] not in ids
            assert r.get("task", "-").strip() not in prompts
            sources.add(r["source"].strip())
            if skill == "writing":
                assert [t for _, t in s.fields(r)] == r["params"]
                assert len({tuple(a) for a, _ in r["cases"]}) == 5
            key = f'{skill}/{r["id"]}'
            tasks[key] = [r["group"], s.block(skill, r), s.digest(encoded(s.cases(r)))]
    requests = {}
    originals = {}
    for key, skill, row, lang in s.cells():
        src = s.reference(skill, row, lang)
        assert s.header(row, lang) in src and src.endswith("\n"), key
        if skill != "repair":
            originals[key] = s.digest(src)
        payload = s.request(skill, row, lang)
        if skill == "writing":
            # Editing the private controls or answer key cannot change the request.
            assert payload == s.request(skill, {"task": row["task"]}, lang)
        requests[key] = s.digest(encoded(payload))
    assert len(requests) == 384
    paths = [*s.FILES.values(), *training, s.DATA / "contexts/reading.txt", s.DATA / "contexts/cards.txt",
             s.HERE / "reading.json", s.HERE / "writing.json", s.HERE / "study.py",
             s.HERE.parents[2] / "tests/wasi.mjs"]
    return {
        "session": 16, "protocol_commit": s.RULES, "branch": "codex/syntax-16",
        "base_main_compiler_data": s.BASE, "arms": list(s.LANGS),
        "sample": "All fresh v2 evaluation rows. Four families of eight per skill. No training. "
                  "Writing and repair share exercises. IDs are scoped by skill.",
        "excluded": [],
        "blocks": "Always complete both blocks once. Repeat on distinct families in block 2 "
                  "(helpers and loops) after words/choices or formatting/conditions. "
                  "Show both and pooled estimates. No opportunistic retries or additional sampling.",
        "local": {"model": s.MODEL, "adapter": None, "quant": "Q4_K_M",
                  "gguf_sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
                  "llama.cpp": "b8076", "archive_sha256": "76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44",
                  "cpu_threads": 4, "context": 4096, "slots": 1, "temperature": 0, "seed": 42,
                  "answers_per_cell": 1, "limits": s.BUDGETS},
        "prompts": "study.py request(), one user message, rotate languages per task. "
                   "One matched age example from contexts/reading.txt or pages from contexts/cards.txt. "
                   "No example for repair. No tests, scores, diagnostics, prior messages or writing solutions.",
        "runtime": "All saved argv in order. Unchanged Blasto build on native and wasm32-wasip1 via Node, "
                   "CPython byte compilation then execution, tsc --strict --noEmitOnError ES2022 CommonJS "
                   "then Node, rustc edition 2021 native with overflow checks. No transpile-only credit.",
        "review": "Inspect every reply before any compilation. No unsafe runs. Disposable offline isolation "
                  "without credentials or repository, with resource bounds and timeouts. Preserve every failure.",
        "scoring": {
            "all": "Require finish=stop. Count missing, unfinished, unsafe and failed builds as failures. "
                   "Read answers literally. For code only remove one enclosing Markdown fence, allow one optional final LF.",
            "reading": "Expected text with or without one final LF. Verify against executed references.",
            "writing": "Count builds separately. Complete requires exit 0, empty stderr and exact UTF-8 stdout "
                       "including final LF on every input on every required target, typed entry as requested, "
                       "no extra driver, imports or tests. Inspect helper name, signature, purity, calls and use of "
                       "result, required loop kind, nesting and actual work. Reject bypasses, hardcoding and type suppression.",
            "repair": "Remove ) at end of first output call. Model returns entire source once. Require same number "
                      "of lines and byte equality outside that one line. Protected wrappers and cases stay external. "
                      "Apply writing criteria to the result. Report raw exact and code exact separately from "
                      "behavior and collateral edits. No live changes.",
            "assistance": "No assistance on primary scores. Separately try one Blasto check --suggest pass "
                          "on rejected writing builds and on damaged controls. Review edits before rerunning the "
                          "same checks on copies. No model retry. No other language gets automated fixes.",
            "cost": "Count prompt and completion tokens including failures per success. For each reference, "
                    "tokenize typed functions alone and whole source with fixed CLI adapter using local tokenizer "
                    "without special tokens. Show delta independently of model performance.",
            "comparison": "Pair by skill and ID. List both, neither, Blasto-only gains and peer-only losses. "
                          "Show 95% Wilson intervals and exact two-sided paired sign tests on discordances, "
                          "descriptive only due to related families and multiple comparisons.",
            "decision": "Defer if parity verification or paired coverage is incomplete. Advance for independent "
                        "confirmation only if Blasto reaches 26/32 reading and writing (at most one compiler pass), "
                        "shows no net unassisted loss to any peer on any skill in either block and has a strict "
                        "gain on at least one skill in both blocks against the same peer. Otherwise keep current "
                        "language and defer any superiority claim. Repair has no project threshold."
        },
        "file_sha256": {str(p.relative_to(s.HERE.parents[2])): fingerprint(p) for p in paths},
        "tasks_family_block_cases_sha256": tasks,
        "source_sha256": originals, "request_sha256": requests
    }


def verify():
    if material() != json.loads((s.HERE / "protocol.json").read_bytes()):
        raise ValueError("Materials differ from the pre-inference freeze")


if __name__ == "__main__":
    plan = s.HERE / "protocol.json"
    if not plan.exists():
        plan.write_text(json.dumps(material(), indent=2) + "\n")
    verify()
    print("Verified 384 requests across 64 exercises")
