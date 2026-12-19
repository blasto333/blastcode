"""Request one local correction for each compile failure. Never run a new reply."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PROMPT = ("Write a complete Blasto program in a single .blasto file. "
          "Return only source code, without Markdown or explanation. ")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    parser.add_argument("--reviewed", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--port", type=int, default=18437)
    parser.add_argument("--restart", action="store_true", help="Retry with the diagnostic and no failed answer")
    args = parser.parse_args()
    context = (args.reviewed / "llms.txt").read_bytes()
    digest = hashlib.sha256(context).hexdigest()
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "llms.txt").write_bytes(context)
    from score import source
    for task in json.loads((HERE / "fresh-writing.json").read_text(encoding="utf-8")):
        name = task["id"] + ".json"
        raw = (args.reviewed / name).read_bytes()
        first = json.loads(raw)
        if first["id"] != task["id"] or first["context_sha256"] != digest:
            raise ValueError("Wrong task or context")
        with tempfile.TemporaryDirectory() as tmp:
            file = Path(tmp) / "main.blasto"
            file.write_text(source(first["text"]), encoding="utf-8")
            check = subprocess.run([args.blasto.resolve(), "check", file, "--json"],
                                   cwd=tmp, capture_output=True, timeout=30)
            info = json.loads(check.stdout)
        if not check.returncode and info["ok"]:
            (args.out / name).write_bytes(raw)
            continue
        if info.get("code") not in ("parse", "compile"):
            raise RuntimeError(f"Unexpected compiler error in {name}")
        diagnostic = {k: info[k] for k in ("line", "column", "message", "hint") if k in info}
        messages = [
            {"role": "system", "content": context.decode()},
            {"role": "user", "content": PROMPT + task["task"]},
            {"role": "assistant", "content": first["text"]},
            {"role": "user", "content": "Fix the compiler error. Return only the complete corrected Blasto source. "
             + json.dumps(diagnostic, ensure_ascii=False)},
        ]
        if args.restart:
            messages = messages[:2]
            messages[1]["content"] += ("\nA previous answer failed Blasto's compiler. "
                                      "Try a new solution that avoids this mistake. "
                                      + json.dumps(diagnostic, ensure_ascii=False))
        request = {"model": first["model"], "temperature": 0, "seed": 42, "max_tokens": 384,
                   "messages": messages}
        conn = http.client.HTTPConnection("127.0.0.1", args.port, timeout=240)
        try:
            conn.request("POST", "/v1/chat/completions", json.dumps(request).encode(),
                         {"Content-Type": "application/json"})
            response = conn.getresponse()
            if response.status != 200:
                raise RuntimeError(f"Local model returned HTTP {response.status}")
            result = json.loads(response.read(1024 * 1024))
        finally:
            conn.close()
        answer = result["choices"][0]
        reply = {"id": first["id"], "context_sha256": digest, "model": first["model"],
                 "diagnostic": diagnostic, "usage": result["usage"],
                 "finish": answer["finish_reason"], "text": answer["message"]["content"]}
        (args.out / name).write_text(json.dumps(reply, ensure_ascii=False) + "\n", encoding="utf-8")
        print(task["id"], info["code"], answer["finish_reason"], flush=True)


if __name__ == "__main__":
    main()
