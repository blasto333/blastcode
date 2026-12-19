"""Syntax-only repair gate for a single pure helper followed by main."""

import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

MARK = b"?body"


def _parse(data):
    probe = Path(os.environ["BLASTO_SPAN"]).resolve(strict=True)
    with tempfile.TemporaryDirectory() as work:
        result = subprocess.run([probe], input=data, stdout=subprocess.PIPE, check=True,
                                cwd=work, env={}, timeout=5)
    return json.loads(result.stdout)


def _region(data):
    # Same length mask as src/generation.rs. The compiler must select exactly
    # this marker, never a substring, an argument, a comment or a statement.
    if data.count(MARK) != 1:
        raise ValueError("expected exactly one ?body")
    spans = _parse(data.replace(MARK, b"_hole"))
    if not spans or data[spans[0]:spans[1]] != MARK:
        raise ValueError("marker must be the whole pure helper result")
    return spans


def locate(source):
    """Return the half-open UTF-8 byte range on the verified broken file."""
    start, end, _ = _region(source.encode())
    return start, end


def _reject(reason, collateral=False):
    return {"candidate": None, "collateral": collateral, "reason": reason}


def evaluate(broken, arm, reply):
    """Check a raw unfenced, outer-trimmed answer. Never fix or run it."""
    if arm not in ("function", "expression"):
        raise ValueError("unknown arm")
    data = broken.encode()
    start, end, fn_end = _region(data)
    if not reply or len(reply.encode()) > 16384 or '"""' in reply:
        return _reject("empty, oversized or block string")
    # Classify explicit scope violations even when the program cannot parse.
    # Ordinary quoted text may itself contain //, semicolons or keywords.
    tokens = re.sub(r'"(?:[^"\\\r\n]|\\.)*"', '""', reply)
    if "//" in tokens or re.search(r"\b(?:test|record|let|for|while)\b|@GET", tokens):
        return _reject("comment, statement or declaration", True)
    if len(re.findall(r"\bfn\b", tokens)) > int(arm == "function"):
        return _reject("extra function", True)
    replacement = reply.encode()
    if arm == "function":
        if not re.match(r"fn\b", reply) or not reply.endswith("}"):
            return _reject("incomplete function")
        prefix, suffix = data[:start], data[end:fn_end]
        if not replacement.startswith(prefix) or not replacement.endswith(suffix):
            return _reject("protected function bytes", True)
        replacement = replacement[start:len(replacement) - len(suffix)]
    if re.search(r";\s*[^}\s]", tokens):
        return _reject("extra statement", True)
    candidate = data[:start] + replacement + data[end:]
    spans = _parse(candidate)
    if spans is None:
        return _reject("invalid syntax")
    # An additional binding, statement, or even padding next to the result
    # changes the parsed boundaries. Also verify the helper's closing brace.
    after = start + len(replacement)
    if spans != [start, after, after + fn_end - end]:
        return _reject("outside final expression", True)
    return {"candidate": candidate.decode(), "collateral": False, "reason": "in bounds"}
