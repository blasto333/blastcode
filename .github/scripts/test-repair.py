"""Exercise the manual workflow locally. No hosted requests or GitHub credentials."""
from contextlib import contextmanager
import importlib.util
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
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


def main():
    with TemporaryDirectory() as name:
        folder = Path(name)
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
        with patch.dict(os.environ, {"GITHUB_OUTPUT": str(output), "TRY_FIX": "false",
                                     "GITHUB_STEP_SUMMARY": str(folder / "summary")}):
            with rejects("Try a fix was not selected"):
                repair.check("cart-demo")
            assert not output.exists()
            os.environ["TRY_FIX"] = "true"
            repair.check("examples")
            assert not output.exists()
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
                    repair.main()
                    saved = folder / "target/repair-review"
                    assert "+    price * quantity" in (saved / "suggestion.patch").read_text()
                    assert json.loads((saved / "report.json").read_text())["hidden_tests"] == 1
                    assert "price + quantity" in cart.read_text()
                    saved.rename(folder / "demo")
                    Fixture.answer = "guests + staff"
                    sys.argv[-1] = "tickets"
                    with rejects("A working example failed"):
                        repair.main()
                    assert "+    guests + staff" in (saved / "suggestion.patch").read_text()
                    assert "guests * staff" in seats.read_text()
                    assert Fixture.calls == 3
                finally:
                    server.shutdown()
                    worker.join()
    print("Example selection, test-only mode, provider defaults, extra checks and patch review passed.")


if __name__ == "__main__":
    main()
