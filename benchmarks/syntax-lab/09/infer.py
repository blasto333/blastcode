"""Send frozen prompts once, in order, to the local server. No program execution."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path

MODEL = "qwen2.5-coder-1.5b-instruct"
BUDGET = {"read": 64, "write": 384, "repair": 384}


def validate(rows):
    pairs = {}
    for row in rows:
        if set(row) != {"skill", "id", "variant", "system", "user", "max_tokens"}:
            raise ValueError("Unexpected request fields")
        key = row["skill"], row["id"]
        if row["max_tokens"] != BUDGET[key[0]]:
            raise ValueError(f"Unexpected budget for {key}")
        variants = pairs.setdefault(key, set())
        if row["variant"] in variants:
            raise ValueError(f"Duplicate attempt for {key}")
        variants.add(row["variant"])
    if not pairs or any(v != {"if", "ternary"} for v in pairs.values()):
        raise ValueError("Supply both spellings for each exercise")


def complete(row):
    messages = [{"role": role, "content": row[role]} for role in ("system", "user")]
    encoded = json.dumps(messages, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    record = {k: row[k] for k in ("skill", "id", "variant")}
    record["messages_sha256"] = hashlib.sha256(encoded.encode("utf-8")).hexdigest()
    request = {"model": MODEL, "temperature": 0, "seed": 42,
               "max_tokens": row["max_tokens"], "messages": messages}

    # HTTPConnection connects directly. No proxy, redirects, history or retries.
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", "/v1/chat/completions", json.dumps(request).encode(),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise ValueError(f"HTTP {response.status}")
        result = json.loads(response.read(1024 * 1024))
        answer, = result["choices"]
        record.update(finish=answer["finish_reason"], text=answer["message"]["content"],
                      usage=result["usage"])
    except (OSError, http.client.HTTPException, ValueError, KeyError, TypeError) as exc:
        record.update(finish="error", text="", usage=None, error=str(exc))
    finally:
        conn.close()
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("requests", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--sha256", required=True, help="Frozen digest of the request file")
    args = parser.parse_args()
    data = args.requests.read_bytes()
    if hashlib.sha256(data).hexdigest() != args.sha256:
        parser.error("Request file differs from the freeze")
    rows = json.loads(data)
    validate(rows)
    with args.out.open("x", encoding="utf-8") as log:
        for index, row in enumerate(rows, 1):
            record = complete(row)
            print(json.dumps(record, ensure_ascii=False), file=log, flush=True)
            print(index, row["skill"], row["id"], row["variant"], record["finish"], flush=True)
            if record["finish"] == "error":
                raise SystemExit("Local server failed. Keep this attempt and investigate.")


if __name__ == "__main__":
    main()
