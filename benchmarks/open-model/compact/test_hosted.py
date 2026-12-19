"""Offline fixtures. No keys, network, or provider libraries required."""
import json
from pathlib import Path
import sys
import traceback
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import hosted

KEY = "PRIVATE-fixture-key"
MODEL = "example-1.5"
MESSAGES = [dict(role="system", content="guide"), dict(role="user", content="task")]
TEXT = "  answer\n\n"
MESSAGE = dict(type="message", role="assistant", status="completed",
               content=[dict(type="output_text", text=TEXT)])
OPENAI = dict(status="completed", error=None, incomplete_details=None,
              output=[dict(type="reasoning", summary=["PRIVATE"]), MESSAGE],
              usage=dict(input_tokens=20, output_tokens=12, output_tokens_details=dict(reasoning_tokens=7)))
CLAUDE = dict(type="message", role="assistant", stop_reason="end_turn",
              content=[dict(type="thinking", thinking="PRIVATE"), dict(type="redacted_thinking", data="PRIVATE"),
                       dict(type="text", text=TEXT)],
              usage=dict(input_tokens=12, cache_read_input_tokens=5, cache_creation_input_tokens=3, output_tokens=12))
CANDIDATE = dict(finishReason="STOP", content=dict(role="model", parts=[
    dict(thought=True, text="PRIVATE"), dict(text=TEXT, thoughtSignature="PRIVATE")]))
GEMINI = dict(candidates=[CANDIDATE], usageMetadata=dict(promptTokenCount=20, candidatesTokenCount=5,
                                                        thoughtsTokenCount=7, totalTokenCount=32))


class Hosted(unittest.TestCase):
    def setUp(self):
        mock = patch.object(hosted.http.client, "HTTPSConnection")
        self.connect = mock.start()
        self.addCleanup(mock.stop)
        self.conn = self.connect.return_value
        self.response = self.conn.getresponse.return_value
        self.response.status = 200

    def call(self, provider, data):
        self.connect.reset_mock()
        self.response.read.return_value = data if isinstance(data, bytes) else json.dumps(data).encode()
        try:
            return hosted.ask(provider, MODEL, KEY, MESSAGES, 256)
        finally:
            self.connect.assert_called_once()
            self.conn.request.assert_called_once()
            self.conn.close.assert_called_once()

    def test_requests_and_usage(self):
        for provider, response, host, path, auth, payload in [
            ("openai", OPENAI, "api.openai.com", "/v1/responses", {"Authorization": "Bearer " + KEY},
             dict(model=MODEL, store=False, max_output_tokens=256, instructions="guide", input="task")),
            ("anthropic", CLAUDE, "api.anthropic.com", "/v1/messages",
             {"x-api-key": KEY, "anthropic-version": "2023-06-01"},
             dict(model=MODEL, system="guide", messages=MESSAGES[1:], max_tokens=256)),
            ("gemini", GEMINI, "generativelanguage.googleapis.com", "/v1beta/models/example-1.5:generateContent",
             {"x-goog-api-key": KEY}, dict(systemInstruction={"parts": [{"text": "guide"}]},
                                          contents=[{"role": "user", "parts": [{"text": "task"}]}],
                                          generationConfig={"maxOutputTokens": 256}))
        ]:
            with self.subTest(provider=provider):
                expected = dict(text=TEXT, finish="stop", prompt_tokens=20, completion_tokens=12)
                if provider != "anthropic":
                    expected["reasoning_tokens"] = 7
                self.assertEqual(self.call(provider, response), expected)
                self.connect.assert_called_once_with(host, timeout=60)
                method, target, body, headers = self.conn.request.call_args.args
                self.assertEqual((method, target, json.loads(body)), ("POST", path, payload))
                self.assertEqual(headers, {"Content-Type": "application/json", "Accept-Encoding": "identity", **auth})
                self.response.read.assert_called_once_with(65537)

    def test_incomplete_and_blocked(self):
        for provider, data, finish in [
            ("openai", dict(OPENAI, status="incomplete", incomplete_details={"reason": "max_output_tokens"},
                            output=[dict(MESSAGE, status="incomplete")]), "length"),
            ("openai", dict(OPENAI, status="incomplete", incomplete_details={"reason": "content_filter"},
                            output=[]), "blocked"),
            ("openai", dict(OPENAI, output=[dict(MESSAGE, content=[dict(type="refusal", refusal=KEY)])]), "blocked"),
            ("anthropic", dict(CLAUDE, stop_reason="max_tokens"), "length"),
            ("anthropic", dict(CLAUDE, stop_reason="refusal"), "blocked"),
            ("gemini", dict(GEMINI, candidates=[dict(CANDIDATE, finishReason="MAX_TOKENS")]), "length"),
            ("gemini", dict(GEMINI, candidates=[dict(finishReason="SAFETY")]), "blocked"),
            ("gemini", dict(promptFeedback=dict(blockReason="SAFETY"), usageMetadata=dict(promptTokenCount=20)), "blocked")
        ]:
            with self.subTest(provider=provider, finish=finish):
                row = self.call(provider, data)
                self.assertEqual((row["finish"], row["text"]), (finish, ""))
                self.assertEqual(row["prompt_tokens"], 20)

    def failure(self, provider, data):
        with self.assertRaises(RuntimeError) as caught:
            self.call(provider, data)
        self.assertNotIn("PRIVATE", "".join(traceback.format_exception(caught.exception)))
        self.assertIsNone(caught.exception.__context__)

    def test_no_redirect_retry_or_provider_errors(self):
        for status in (301, 307, 400, 429, 500):
            self.response.status = status
            self.failure("openai", {"error": KEY})
            self.response.read.assert_not_called()
        self.response.status = 200
        self.response.read.side_effect = TimeoutError(KEY)
        self.failure("openai", OPENAI)

    def test_bad_replies_and_tools(self):
        for data in [
            b"PRIVATE", b"\xff", b" " * 65536 + json.dumps(OPENAI).encode(),
            b'{"error":"PRIVATE",' + json.dumps(OPENAI).encode()[1:],
            dict(OPENAI, error=dict(message=KEY)), dict(OPENAI, status="failed"),
            dict(OPENAI, output=[MESSAGE, MESSAGE]), dict(OPENAI, output=[]),
            dict(OPENAI, output=[MESSAGE, dict(type="function_call")]),
            dict(OPENAI, output=[dict(MESSAGE, function_call={})]),
            dict(OPENAI, output=[dict(MESSAGE, content=[dict(type="output_text", text=KEY)])]),
            dict(OPENAI, usage=dict(input_tokens=1, output_tokens=True)),
            dict(OPENAI, usage=dict(input_tokens=-1, output_tokens=1)),
        ]:
            self.failure("openai", data)
        self.failure("anthropic", dict(CLAUDE, content=CLAUDE["content"] + [dict(type="tool_use")]))
        self.failure("anthropic", dict(CLAUDE, stop_reason="tool_use"))
        self.failure("gemini", dict(GEMINI, candidates=[CANDIDATE, CANDIDATE]))
        self.failure("gemini", dict(GEMINI, candidates=[
            dict(CANDIDATE, content=dict(role="model", parts=[dict(text=TEXT, functionCall={})]))]))

    def test_invalid_request_never_connects(self):
        defaults = dict(provider="openai", model=MODEL, key=KEY, messages=MESSAGES, max_tokens=64)
        bad = [dict(provider="local"), dict(provider="gemini", model="../x"), dict(model="x:do"),
               dict(model="model?q"), dict(model=KEY), dict(model="a" * 129), dict(key=""), dict(key=KEY + "\n"),
               dict(messages=MESSAGES[::-1]), dict(messages=MESSAGES[:1]),
               dict(messages=[MESSAGES[0], dict(MESSAGES[1], hidden=KEY)]),
               dict(messages=[MESSAGES[0], dict(MESSAGES[1], content="x" * 65536)]),
               dict(messages=[MESSAGES[0], dict(MESSAGES[1], content=KEY)]),
               dict(max_tokens=63), dict(max_tokens=4097), dict(max_tokens=64.0)]
        for change in bad:
            with self.assertRaises(ValueError) as caught:
                hosted.ask(**(defaults | change))
            self.assertNotIn("PRIVATE", str(caught.exception))
        self.connect.assert_not_called()


if __name__ == "__main__":
    unittest.main()
