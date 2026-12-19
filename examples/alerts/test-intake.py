"""Exercise both local formats and authenticated loopback POSTs. No third-party services."""
from contextlib import contextmanager
from hashlib import sha256
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import secrets
import select
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent
TOKEN = secrets.token_hex(32)
PRIVATE = "private-synthetic-do-not-log"
ALERT = json.loads((ROOT / "webhook.json").read_bytes())
OTLP = json.loads((ROOT / "otlp.json").read_bytes())
ENV = {**os.environ, "BLASTO_ALERT_TOKEN": TOKEN}
RECEIVER = [str(Path(sys.argv[1]).resolve(strict=True)), "alerts"]


def command(queue):
    return [*RECEIVER, "--queue", queue, "--service", ALERT["service"],
            "--handler", ALERT["handler"], "--revision", ALERT["revision"]]


def quiet(data):
    assert TOKEN.encode() not in data and PRIVATE.encode() not in data


@contextmanager
def receiver(queue):
    with subprocess.Popen([*command(queue), "--listen", "0"], env=ENV, stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        try:
            assert select.select([child.stdout], [], [], 10)[0], "Listener did not start"
            line = child.stdout.readline()
            match = re.fullmatch(rb"Listening on http://127\.0\.0\.1:([1-9]\d{0,4})\n", line)
            assert match
            yield int(match[1])
        finally:
            child.terminate()
            out, err = child.communicate(timeout=5)
            quiet(out + err)
            assert not out and not err, "Intake wrote unexpected output"


def post(port, path, payload, token=TOKEN, mime="application/json"):
    body = payload if isinstance(payload, bytes) else json.dumps(payload).encode()
    connection = HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        headers = {"Content-Type": mime}
        if token:
            headers["Authorization"] = "Bearer " + token
        connection.request("POST", path, body, headers)
        response = connection.getresponse()
        quiet(response.read())
        return response.status
    finally:
        connection.close()


def main(root):
    queue = root / "events"

    def run(*extra, data=b"", ok=False, env=ENV):
        result = subprocess.run([*command(queue), *extra], env=env, input=data,
                                timeout=5, capture_output=True)
        quiet(result.stdout + result.stderr)
        assert (result.returncode == 0) == ok

    run("--listen", "0", env={**ENV, "BLASTO_ALERT_TOKEN": "weak"})
    run("--stdin", "--handler", "other")
    run("--stdin", "--listen", "4318")
    queue.mkdir()
    queue.chmod(0o755)
    run("--stdin")
    queue.chmod(0o700)
    queue.rmdir()
    with receiver(queue) as port:
        assert queue.stat().st_mode & 0o777 == 0o700
        assert post(port, "/v1/logs", OTLP, token=None) == 401
        assert post(port, "/newrelic", ALERT, token=secrets.token_hex(32)) == 401
        assert post(port, "/alert", ALERT) == 404
        assert post(port, "/newrelic", ALERT, mime="text/plain") == 415
        assert post(port, "/datadog", b"x" * 65537) == 413
        for bad in [b"{", b"\xff", json.dumps(ALERT).encode()[:-1] + b',"handler":"seats"}',
                    {**ALERT, "stack": PRIVATE}, {**ALERT, "service": "wrong"},
                    {**ALERT, "handler": "other"}, {**ALERT, "revision": "a" * 40},
                    {**ALERT, "event": "../other"}]:
            assert post(port, "/datadog", bad) == 400
        batch = OTLP["resourceLogs"][0]
        record = batch["scopeLogs"][0]["logRecords"][0]
        for bad in [{**record, "severityNumber": 16}, {**record, "body": {"stringValue": PRIVATE}},
                    {**record, "attributes": record["attributes"] + record["attributes"][:1]}]:
            payload = {"resourceLogs": [batch, {**batch, "scopeLogs": [{"logRecords": [bad]}]}]}
            assert post(port, "/v1/logs", payload) == 400
        too_many = {**batch, "scopeLogs": [{"logRecords": [record] * n} for n in (33, 32)]}
        assert post(port, "/v1/logs", {"resourceLogs": [too_many]}) == 400
        assert not list(queue.iterdir()), "Invalid batch left an incident"
        assert post(port, "/newrelic", ALERT) == 200
        incident, = queue.iterdir()
        stamp = incident.stat().st_mtime_ns
        assert post(port, "/datadog", ALERT) == 200
        assert post(port, "/v1/logs", OTLP) == 200
        results = [post(port, "/datadog", ALERT) for _ in range(35)]
        assert 429 in results and set(results) <= {200, 429}
        assert list(queue.iterdir()) == [incident] and incident.stat().st_mtime_ns == stamp

    run("--stdin", data=b"x" * 65537)
    run("--stdin", data=b'{"schema":"blasto.watch.v1","handler":"other","event":"panic"}')
    run("--stdin", data=b'{"schema":"blasto.watch.v1","handler":"seats","event":"panic","log":"private-synthetic-do-not-log"}')
    run("--stdin", data=(ROOT / "watch.jsonl").read_bytes() * 40, ok=True)
    assert len(list(queue.iterdir())) == 3
    for name in ("panic", "repeated_500", "slow"):
        expected = {"schema": "blasto.incident.v1", **ALERT, "event": name}
        data = (json.dumps(expected, separators=(",", ":")) + "\n").encode()
        file = queue / (sha256(data).hexdigest() + ".json")
        assert file.read_bytes() == data and file.stat().st_mode & 0o777 == 0o600
    original = root / "saved"
    incident.rename(original)
    incident.symlink_to(original)
    run("--stdin", data=(ROOT / "watch.jsonl").read_bytes())
    assert incident.is_symlink()
    print("OTLP, New Relic, Datadog, local watch, privacy, bounds and deduplication passed.")


if __name__ == "__main__":
    with TemporaryDirectory() as directory:
        main(Path(directory))
