"""One Codex usage read over stdio. Keep the raw result private and in memory."""
import json
import math
import os
import selectors
import signal
import subprocess
import time


_READ_SECONDS = 30
_MAX_BYTES = 256 * 1024
_MAX_MESSAGES = 256


def _unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError
    return obj


def _finite(text):
    number = float(text)
    if not math.isfinite(number):
        raise ValueError
    return number


def _messages(stream, selector, deadline):
    """Bound total traffic, including notifications and unterminated lines."""
    left = _MAX_BYTES
    messages = _MAX_MESSAGES
    pending = bytearray()
    while left > 0:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not selector.select(remaining):
            raise TimeoutError
        chunk = os.read(stream.fileno(), min(left, 8192))
        if not chunk:
            raise EOFError
        left -= len(chunk)
        lines = chunk.split(b"\n")
        for line in lines[:-1]:
            messages -= 1
            if messages < 0 or time.monotonic() >= deadline:
                raise ValueError
            pending.extend(line)
            obj = json.loads(pending.decode("utf-8"), object_pairs_hook=_unique,
                             parse_constant=_finite, parse_float=_finite)
            pending.clear()
            if not isinstance(obj, dict) or "error" in obj:
                raise ValueError
            if "id" not in obj and "result" not in obj and isinstance(obj.get("method"), str):
                continue  # Unsolicited notification, never a usage response.
            yield obj
        pending.extend(lines[-1])
    raise ValueError


def _send(stream, message):
    # These fixed requests fit in a single atomic, nonblocking pipe write.
    data = json.dumps(message).encode("ascii") + b"\n"
    if os.write(stream.fileno(), data) != len(data):
        raise ValueError


def _response(messages, expected):
    obj = next(messages)
    if (type(obj.get("id")) is not int or obj["id"] != expected or
            "method" in obj or not isinstance(obj.get("result"), dict)):
        raise ValueError
    return obj["result"]


def _read(env, cwd):
    deadline = time.monotonic() + _READ_SECONDS
    child_env = {"HOME": env["HOME"], "PATH": env["PATH"], "LANG": "C.UTF-8"}
    child_env |= {k: env[k] for k in ("HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY",
                                      "http_proxy", "https_proxy", "no_proxy") if k in env}
    if (not os.path.isabs(cwd) or not os.path.isabs(child_env["HOME"]) or
            not all(os.path.isabs(p) for p in child_env["PATH"].split(os.pathsep))):
        raise ValueError
    proc = subprocess.Popen(
        ["codex", "app-server", "--listen", "stdio://"], cwd=cwd, env=child_env,
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        bufsize=0, start_new_session=True,
    )
    try:
        with proc.stdin, proc.stdout, selectors.DefaultSelector() as selector:
            os.set_blocking(proc.stdin.fileno(), False)
            os.set_blocking(proc.stdout.fileno(), False)
            selector.register(proc.stdout, selectors.EVENT_READ)
            messages = _messages(proc.stdout, selector, deadline)
            _send(proc.stdin, {"id": 1, "method": "initialize", "params": {
                "clientInfo": {"name": "blasto_vm", "version": "1.0.0"},
                "capabilities": {"explicitGatewayOauth": True},
            }})
            init = _response(messages, 1)
            if not all(isinstance(init.get(k), str) for k in
                       ("userAgent", "codexHome", "platformFamily", "platformOs")):
                raise ValueError
            _send(proc.stdin, {"method": "initialized"})
            _send(proc.stdin, {"id": 2, "method": "account/rateLimits/read", "params": {
                "excludeResetCreditDetails": True, "supportsLunaReserve": False,
            }})
            result = _response(messages, 2)
            if not isinstance(result.get("rateLimits"), dict):
                raise ValueError
            # Signal EOF while stdout is still open for any final notifications.
            proc.stdin.close()
            if proc.wait(timeout=2) != 0:
                raise ValueError
            return result
    finally:
        if proc.returncode is None:
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.wait(timeout=1)


def read_limits(env, cwd):
    """Return the raw rate-limit result for the caller's trusted CLI and safe cwd."""
    try:
        return _read(env, cwd)
    except Exception:
        # Keep CLI diagnostics, malformed responses and local paths out of errors.
        pass
    raise ValueError("Codex usage unavailable.")
