"""Verify the archived study offline. Use bench.py for new requests."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from archive_prompts import archived_bytes, bound_prompt, reading_prompt, writing_prompt

PROTOCOL = HERE / "protocol.json"
MODELS = json.loads((HERE / "models.json").read_bytes())
ADAPTER = "8a2b5b0da084ee00e8e2c3d08f5c36e40c04c4186b265e7a3f4d16ee564b07b5"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def tasks(skill):
    rows = json.loads((HERE / (skill + ".json")).read_bytes())
    if len(rows) != 8 or len({r["id"] for r in rows}) != 8:
        raise ValueError("Expected eight unique tasks")
    return rows


def request(model, skill, arm, row):
    reading = skill == "read"
    if arm == "public":
        guide = HERE / "llms.txt"
    else:
        name = ("reading" if arm == "examples" else "focus") if reading else "cards"
        guide = HERE.parent / "contexts" / (name + ".txt")
    if reading:
        make = reading_prompt if arm == "public" else bound_prompt
        user = make(row["source"], row["args"])
    else:
        user = writing_prompt(row, header=arm == "header")
    messages = [{"role": "system", "content": archived_bytes(guide).decode()},
                {"role": "user", "content": user}]
    return json.dumps(dict(model=model, temperature=0, seed=42,
                           max_tokens=64 if reading else 384, messages=messages)).encode()


def cells(model, adapter=False):
    if model not in MODELS or (adapter and model != "qwen15"):
        raise ValueError("Unknown model or adapter combination")
    arms = ["adapter"] if adapter else ["public", "compact", "extra"]
    # Batch by prompt prefix to minimize CPU cost. No chat history or state in requests.
    for label in arms:
        for skill in ("read", "write"):
            arm = ("examples" if skill == "read" else "header") if label == "extra" else label
            for task in tasks(skill):
                yield arm, skill, task["id"], request(model, skill, arm, task)


def design():
    hashes = {}
    for model in MODELS:
        for adapted in ([False, True] if model == "qwen15" else [False]):
            for arm, skill, key, body in cells(model, adapted):
                hashes["/".join([model, arm, skill, key])] = digest(body)
    if len(MODELS) != 6 or len(hashes) != 304:
        raise ValueError("Expected 304 independent requests")
    return {
        # Original training input for the archived adapter, before the syntax change (2c0977c).
        "files": {"../focus-train.json": "693806fdeb1be59671bc8c723931d011d233652ac3447ec72586de389b569f09",
                  **{file: digest(archived_bytes(HERE / file)) for file in
                     ("read.json", "write.json", "models.json", "llms.txt")}},
        "qwen15_focus_gguf": ADAPTER,
        "runtime": "llama.cpp b8076 Q4_K_M, 4096 context, four CPU threads, one slot, one reply.",
        "read": "Exact output, allowing one optional final newline. No fences or trimming.",
        "write": "Allow a single outer Markdown code fence. Require both native and WASI builds, "
                 "requested parameter names and types in order, five exact outputs on both targets "
                 "and any included tests passing. No required implementation.",
        "correction": "One compiler suggestion pass on rejected code. No model retries. "
                      "Score first and corrected copies separately. Unfinished answers fail.",
        "comparisons": "Within model and skill, compact vs public, examples or header vs compact, "
                       "and Qwen 1.5B reading adapter vs identical compact requests on BOTH skills. "
                       "Report wins and losses. No change of defaults on a single small panel.",
        "requests": hashes,
    }


def verify():
    if design() != json.loads(PROTOCOL.read_bytes()):
        raise ValueError("Changed tasks, model, guide, prompts or scoring protocol")


def ask(model, body):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=300)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local model returned HTTP {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    if data["model"] != model or len(data["choices"]) != 1:
        raise ValueError("Expected one response under the requested alias")
    choice, usage = data["choices"][0], data["usage"]
    if usage["prompt_tokens"] + json.loads(body)["max_tokens"] > 4096:
        raise ValueError("Short context could truncate the request or response")
    return dict(text=choice["message"]["content"], finish=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", required=True)
    parser.parse_args()
    verify()
    print("Verified 304 archived requests offline")


if __name__ == "__main__":
    main()
