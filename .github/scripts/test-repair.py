"""Exercise CI and the manual workflow without hosted requests or GitHub credentials."""
import base64
from contextlib import contextmanager, redirect_stdout
import importlib.util
from http.server import BaseHTTPRequestHandler, HTTPServer
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Thread
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("repair", Path(__file__).with_name("repair-example.py"))
repair = importlib.util.module_from_spec(spec)
spec.loader.exec_module(repair)


@contextmanager
def rejects(message):
    try:
        yield
    except SystemExit as error:
        assert message in str(error), error
    else:
        raise AssertionError(message)


class Fixture(BaseHTTPRequestHandler):
    calls = 0
    answer = "price * quantity"

    def log_message(self, *args):
        pass

    def do_POST(self):
        Fixture.calls += 1
        assert self.path == "/v1/chat/completions"
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert data["model"] == "blasto" and "authorization" not in self.headers
        proposal = json.dumps({"replace": Fixture.answer})
        response = {"choices": [{"message": {"role": "assistant", "content": proposal},
                                 "finish_reason": "stop"}]}
        self.send_response(200)
        self.end_headers()
        self.wfile.write(json.dumps(response).encode())


def test_ci(folder):
    output, summary = folder / "ci-output", folder / "ci-summary"
    push = {"GITHUB_REPOSITORY": "blastoinc/blasto", "GITHUB_REPOSITORY_ID": "1502668050",
            "GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/heads/main", "GITHUB_SHA": "a" * 40,
            "GITHUB_OUTPUT": str(output), "GITHUB_STEP_SUMMARY": str(summary),
            "TRY_FIX": "true", "OPEN_PR": "true", "MODEL_ID": "fixture",
            **{name.upper() + "_API_KEY": "fixture" for name in repair.HOSTED}}
    link = "https://github.com/blastoinc/blasto/actions/workflows/repair.yml"
    failures = {}

    def cli(command, *, env, **kwargs):
        assert command[:2] == [repair.CLI, "test"]
        assert all(name.upper() + "_API_KEY" not in env for name in repair.HOSTED)
        expr = failures.get(command[2])
        data = {"ok": not expr, "tests": 2, "failures": [{"expr": expr}] if expr else []}
        return subprocess.CompletedProcess(command, int(bool(expr)), json.dumps(data))

    def ci(**overrides):
        summary.write_text("")
        with patch.dict(os.environ, {**push, **overrides}, clear=True), redirect_stdout(StringIO()):
            if failures:
                with rejects("Example tests failed"):
                    repair.main()
            else:
                repair.main()
        assert not output.exists()
        return summary.read_text()

    with patch.object(sys, "argv", ["repair-example.py", "ci", "examples"]), \
            patch.object(subprocess, "run", side_effect=cli) as calls:
        assert link not in ci()
        assert calls.call_count == 2 * len(repair.PROJECTS)
        tickets, web = (repair.PROJECTS[key][0] for key in ("tickets", "web"))
        failures[tickets] = "seats(1729, 2)"
        report = ci()
        assert report.count(link) == 1 and "1729" not in report
        assert "tickets.blasto` failed 1 of 2" in report and "`seats`" in report and push["GITHUB_SHA"] in report
        for change in [{"GITHUB_EVENT_NAME": "pull_request"}, {"GITHUB_EVENT_NAME": "workflow_dispatch"},
                       {"GITHUB_REF": "refs/tags/v1"}, {"GITHUB_REF": "refs/heads/feature"},
                       {"GITHUB_REPOSITORY": "fork/blasto"}, {"GITHUB_REPOSITORY_ID": "1"}]:
            assert link not in ci(**change)
        failures.clear()
        failures[web] = "hello()"
        assert link not in ci()
        failures[web] = "price(10, 20)"
        assert link in ci(TRY_FIX="false")
        with rejects("CI only checks"):
            repair.check("cart-demo", ci=True)
        summary.write_text("")
        with patch.dict(os.environ, push, clear=True), patch.object(repair, "run", side_effect=[{}, {"ok": False}]):
            with rejects("Targets disagree"):
                repair.main()
            assert not summary.read_text() and not output.exists()
        # The manual workflow can still select the first eligible helper.
        with patch.dict(os.environ, push, clear=True), redirect_stdout(StringIO()):
            repair.check("examples")
            assert output.read_text() == "candidate=web\n"


def main():
    with TemporaryDirectory() as name:
        folder = Path(name)
        test_ci(folder)
        output = folder / "output"
        # Never inherit model settings while exercising provider selection.
        with patch.dict(os.environ, {"MODEL_ID": ""}, clear=True):
            for provider in repair.HOSTED:
                prefix = provider.upper()
                with rejects(prefix + "_MODEL"):
                    repair.options(provider)
                os.environ[prefix + "_MODEL"] = "fixture"
                with rejects(prefix + "_API_KEY"):
                    repair.options(provider)
                os.environ[prefix + "_API_KEY"] = "fake"
                assert repair.options(provider) == ["--remote", provider, "--model", "fixture"]
                os.environ["MODEL_ID"] = "override"
                assert repair.options(provider)[-1] == "override"
                os.environ["MODEL_ID"] = ""
        with patch.dict(os.environ, {"GITHUB_OUTPUT": str(output), "TRY_FIX": "false", "OPEN_PR": "false",
                                     "GITHUB_STEP_SUMMARY": str(folder / "summary")}):
            with rejects("Try a fix was not selected"):
                repair.check("cart-demo")
            assert not output.exists()
            os.environ["TRY_FIX"] = "true"
            repair.check("cart-demo")
            assert output.read_text() == "candidate=cart-demo\n"
            with rejects("Unknown example suite"):
                repair.check("../other")
            with rejects("Choose a bundled example"):
                repair.sample("other")
            # Use an isolated checkout with copies of two public fixtures.
            cart = folder / "cart.blasto"
            extra = folder / "cart.tests"
            cart.write_bytes(repair.DEMO.read_bytes())
            extra.write_bytes(repair.EXTRA.read_bytes())
            seats = folder / "tickets.blasto"
            seats.write_text(repair.PROJECTS["tickets"][0].read_text().replace("guests + staff", "guests * staff"))
            repair.PROJECTS["tickets"] = (seats, *repair.PROJECTS["tickets"][1:])
            repair.ROOT, repair.DEMO, repair.EXTRA = folder, cart, extra
            with HTTPServer(("127.0.0.1", 18089), Fixture) as server:
                worker = Thread(target=server.serve_forever, daemon=True)
                worker.start()
                try:
                    sys.argv = ["repair-example.py", "runner", "cart-demo"]
                    Fixture.answer = "price * (quantity % 4)"
                    with rejects("No verified repair"):
                        repair.main()
                    assert not (folder / "target").exists()
                    Fixture.answer = "price * quantity"
                    os.environ["OPEN_PR"] = "true"
                    repair.main()
                    assert output.read_text() == "candidate=cart-demo\n"
                    os.environ["OPEN_PR"] = "false"
                    saved = folder / "target/repair-review"
                    assert "+    return price * quantity;" in (saved / "suggestion.patch").read_text()
                    assert json.loads((saved / "report.json").read_text())["hidden_tests"] == 1
                    assert "price + quantity" in cart.read_text()
                    saved.rename(folder / "demo")
                    Fixture.answer = "guests + staff"
                    sys.argv[-1] = "tickets"
                    with rejects("A working example failed"):
                        repair.main()
                    assert "+    return guests + staff;" in (saved / "suggestion.patch").read_text()
                    assert "guests * staff" in seats.read_text()
                    saved.rename(folder / "manual")
                    output.write_text("")
                    os.environ["OPEN_PR"] = "true"
                    repair.main()
                    key, encoded = output.read_text().strip().split("=", 1)
                    assert key == "reply"
                    response = json.loads(base64.b64decode(encoded, validate=True))
                    assert response["replace"] == "guests + staff"
                    assert set(response) == {"id", "rev", "replace"}
                    output.write_text("")
                    sys.argv[1] = "recheck"
                    os.environ["REPAIR_REPLY"] = encoded
                    repair.main()
                    key, fixed = output.read_text().strip().split("=", 1)
                    assert key == "source"
                    assert base64.b64decode(fixed, validate=True) == seats.read_bytes().replace(
                        b"guests * staff", b"guests + staff")
                    assert "guests * staff" in seats.read_text()
                    output.write_text("")
                    for edit in [{"rev": "0" * 64}, {"id": "price.body"},
                                 {"replace": "staff + guests; console.log(1)"},
                                 {"replace": "guests + staff + guests / 4"}]:
                        os.environ["REPAIR_REPLY"] = base64.b64encode(
                            json.dumps({**response, **edit}).encode()).decode()
                        with rejects("No verified repair"):
                            repair.main()
                    os.environ["REPAIR_REPLY"] = "x\nsource=unverified"
                    with rejects("Invalid encoded"):
                        repair.main()
                    sys.argv[-1] = "cart-demo"
                    with rejects("demo cannot"):
                        repair.main()
                    assert not output.read_bytes()
                    assert Fixture.calls == 4
                finally:
                    server.shutdown()
                    worker.join()
    print("Example selection, test-only mode, provider defaults, extra checks and patch review passed.")


if __name__ == "__main__":
    main()
