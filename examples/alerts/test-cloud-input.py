"""Offline CLI checks with synthetic provider envelopes only."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

SCRIPT = Path(__file__).with_name("cloud-input.py")
PANIC = {"schema": "blasto.watch.v1", "event": "panic", "handler": "seats"}
REPEATED = dict(PANIC, event="repeated_500", count=3)
SLOW = dict(PANIC, event="slow", elapsed_us=500001, budget_ms=500)


class CloudInput(unittest.TestCase):
    def collect(self, provider, data, *handlers, fails=False):
        args = [sys.executable, str(SCRIPT), provider]
        for name in handlers:
            args.extend(["--handler", name])
        if not isinstance(data, bytes):
            data = json.dumps(data).encode()
        result = subprocess.run(args, input=data, capture_output=True, timeout=5)
        self.assertNotIn(b"PRIVATE", result.stdout + result.stderr)
        if fails:
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stdout, b"")
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stderr, b"")
        return [json.loads(line) for line in result.stdout.splitlines()]

    def test_wrangler_multiline_and_compact(self):
        event = {"outcome": "ok", "event": {"request": {"url": 'PRIVATE } " { '}},
                 "logs": [{"message": [PANIC]}, {"message": [json.dumps(SLOW)]},
                          {"message": ["PRIVATE", REPEATED]}, {"message": ["panic"]}]}
        data = "PRIVATE\n" + json.dumps(event, indent=4) + "\n" + json.dumps(event) + "\n"
        self.assertEqual(self.collect("cloudflare", data.encode(), "seats"), [PANIC, SLOW] * 2)

    def test_query_shapes(self):
        watches = [PANIC, REPEATED, SLOW]
        aws = {"events": [{"message": json.dumps(w), "logStreamName": "PRIVATE"} for w in watches]}
        azure = [{"LogMessage": json.dumps(w), "TableName": "PRIVATE"} for w in watches]
        gcp = [{"jsonPayload": PANIC, "labels": {"service": "PRIVATE"}},
               {"textPayload": json.dumps(REPEATED)}, {"jsonPayload": SLOW}]
        for provider, data in [("aws", aws), ("azure", azure), ("gcp", gcp)]:
            self.assertEqual(self.collect(provider, data, "seats"), watches)
        self.assertEqual(self.collect("azure", [{"LogMessage": PANIC}], "seats"), [PANIC])

    def test_allowlist_and_optional_metrics(self):
        other = dict(PANIC, handler="waiting")
        watches = [dict(PANIC, event="slow"), dict(PANIC, event="repeated_500"), other]
        rows = [{"jsonPayload": w} for w in watches]
        self.assertEqual(self.collect("gcp", rows, "seats"), watches[:2])
        self.assertEqual(self.collect("gcp", rows, "seats", "waiting"), watches)
        self.collect("gcp", rows, fails=True)
        self.collect("gcp", rows, "bad/name", fails=True)

    def test_reject_ambiguous_or_private_content(self):
        records = [None, [], "PRIVATE panic", "PRIVATE " + json.dumps(PANIC),
                   json.dumps(PANIC).replace("{", '{"handler":"PRIVATE",'),
                   dict(PANIC, schema="other"), dict(PANIC, handler=[]), dict(PANIC, event="500"),
                   dict(PANIC, url="PRIVATE"), dict(PANIC, count=3), dict(REPEATED, count=2),
                   dict(REPEATED, count=3.0), dict(SLOW, budget_ms=True), dict(SLOW, elapsed_us=499999),
                   dict(SLOW, elapsed_us=2**53), dict(PANIC, event="slow", budget_ms=1),
                   " " * 65536 + json.dumps(PANIC), "[" * 2000 + "]" * 2000]
        rows = [{"jsonPayload": item} for item in records]
        rows.extend([{"textPayload": "PRIVATE", "jsonPayload": PANIC}, {"request": PANIC}])
        self.assertEqual(self.collect("gcp", rows, "seats"), [])
        for raw in [b"PRIVATE\xff", b'{"events":[],"events":[]}', b'{', b'[]{}']:
            self.assertEqual(self.collect("aws", raw, "seats"), [])

    def test_resource_limits(self):
        for provider in ("cloudflare", "aws"):
            self.collect(provider, b"PRIVATE" + b"x" * 1048576, "seats", fails=True)
        self.collect("gcp", [{"jsonPayload": PANIC}] * 257, "seats", fails=True)


if __name__ == "__main__":
    unittest.main()
