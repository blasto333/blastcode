"""Filter local cloud CLI output into Blasto watch JSON lines. No network or files."""
import argparse
import json
import re
import sys

LIMIT = 1024 * 1024
SCHEMA = "blasto.watch.v1"


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate key")
    return obj


def decode(raw):
    try:
        if isinstance(raw, (bytes, bytearray)):
            raw = raw.decode("utf-8")
        return json.loads(raw, object_pairs_hook=unique)
    except (ValueError, RecursionError):
        return None


def documents(stream, provider):
    if provider != "cloudflare":
        batch = stream.read(LIMIT + 1)
        if len(batch) > LIMIT:
            raise SystemExit("Query exceeds 1 MiB. Reduce the time window or record count.")
        yield decode(batch)
        return

    # Wrangler prints individual, possibly multi-line objects. Flush each
    # invocation without waiting for EOF. Never scan inside unstructured text.
    buf = bytearray()
    depth = 0
    while line := stream.readline(LIMIT + 1):
        if len(buf) + len(line) > LIMIT:
            raise SystemExit("Tail event exceeds 1 MiB. Narrow the log stream.")
        if not buf and not line.lstrip().startswith(b"{"):
            continue
        buf.extend(line)
        quoted = escaped = False
        for char in line:
            if escaped:
                escaped = False
            elif quoted and char == 92:
                escaped = True
            elif char == 34:
                quoted = not quoted
            elif not quoted:
                depth += (char == 123) - (char == 125)
        if depth <= 0 or quoted:
            yield decode(buf)
            buf.clear()
            depth = 0


def messages(provider, doc):
    if provider in ("cloudflare", "aws"):
        if not isinstance(doc, dict):
            return
        rows = doc.get("logs" if provider == "cloudflare" else "events")
    else:
        rows = doc
    if not isinstance(rows, list):
        return
    if len(rows) > 256:
        raise SystemExit("More than 256 log entries. Narrow the query.")
    for row in rows:
        if not isinstance(row, dict):
            continue
        if provider == "cloudflare":
            args = row.get("message")
            if isinstance(args, list) and len(args) == 1:
                yield args[0]
        elif provider == "aws":
            yield row.get("message")
        elif provider == "azure":
            yield row.get("LogMessage")
        elif ("jsonPayload" in row) != ("textPayload" in row):
            yield row.get("jsonPayload", row.get("textPayload"))


def watch(data, allowed):
    if isinstance(data, str):
        if len(data.encode("utf-8", "surrogatepass")) > 65536:
            return
        data = decode(data)
    if not isinstance(data, dict) or data.get("schema") != SCHEMA:
        return
    name, event = data.get("handler"), data.get("event")
    if not isinstance(name, str) or name not in allowed or event not in ("panic", "slow", "repeated_500"):
        return
    # Rebuild only permitted fields. A provider envelope can carry metadata,
    # but the embedded watch record must match the receiver's exact schema.
    clean = {"schema": SCHEMA, "event": event, "handler": name}
    if event == "repeated_500" and "count" in data:
        if type(data["count"]) is not int or data["count"] != 3:
            return
        clean["count"] = 3
    if event == "slow" and "elapsed_us" in data:
        budget, elapsed = data.get("budget_ms"), data["elapsed_us"]
        if type(budget) is not int or type(elapsed) is not int:
            return
        if not (0 < budget <= 4294967295 and budget * 1000 <= elapsed <= 9007199254740991):
            return
        clean.update(budget_ms=budget, elapsed_us=elapsed)
    if clean.keys() == data.keys():
        return clean


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("provider", choices=("cloudflare", "aws", "azure", "gcp"))
    parser.add_argument("--handler", required=True, action="append", help="allowed Blasto function")
    args = parser.parse_args()
    if not all(re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]{0,63}", name) for name in args.handler):
        parser.error("expected an ASCII handler identifier up to 64 characters")
    allowed = set(args.handler)
    for doc in documents(sys.stdin.buffer, args.provider):
        for message in messages(args.provider, doc):
            record = watch(message, allowed)
            if record:
                print(json.dumps(record, separators=(",", ":")), flush=True)


if __name__ == "__main__":
    main()
