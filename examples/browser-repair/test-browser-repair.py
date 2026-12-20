"""Test the local assertion bridge. Add --browser to exercise headless Chromium."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Thread

BRIDGE = Path(__file__).resolve().with_name("browser-repair.py")
SOURCE = BRIDGE.with_name("seats.blasto").read_bytes()
PAGE = b'''<!doctype html><button disabled>Count seats</button><output></output>
<script type="module">
import { handle } from "./worker.mjs"
const button = document.querySelector("button")
button.onclick = async () => {
  const request = new Request(new URL("/seats?guests=3&staff=1", location.href))
  const {result} = await handle(request).json()
  document.querySelector("output").textContent = result
}
button.disabled = false
</script>'''


def browser_result(cli, program, broken):
    from playwright.sync_api import sync_playwright

    # Serve only this synthetic fixture. The browser loads the generated WASM
    # binary itself, replacing the Cloudflare-specific module import.
    bundle = program.with_suffix(".worker")
    subprocess.run([cli, "build", program, "--emit=worker", "-o", bundle], check=True, timeout=90)
    adapter = (bundle / "worker.mjs").read_bytes().replace(
        b"import program from './program.wasm'",
        b"const program = await WebAssembly.compileStreaming(fetch('./program.wasm'))", 1)
    files = {"/": ("text/html", PAGE), "/worker.mjs": ("text/javascript", adapter),
             "/program.wasm": ("application/wasm", (bundle / "program.wasm").read_bytes())}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            if self.path not in files:
                self.send_error(404)
                return
            mime, content = files[self.path]
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.end_headers()
            self.wfile.write(content)

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server, sync_playwright() as playwright:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            browser = playwright.chromium.launch(
                executable_path=shutil.which("chromium") or shutil.which("google-chrome"),
                args=["--disable-background-networking", "--disable-dev-shm-usage"])
            page = browser.new_page()
            page.set_default_timeout(8000)
            page.goto(f"http://127.0.0.1:{server.server_port}/")
            page.get_by_role("button", name="Count seats").click()
            actual = int(page.locator("output:not(:empty)").inner_text())
            browser.close()
        finally:
            server.shutdown()
            thread.join()
    try:
        assert actual == 4
    except AssertionError:
        if not broken or actual != 3:
            raise
        print("Browser assertion failed as expected. Three guests and one staff member got 3 seats.")
    else:
        assert not broken
        print("Browser assertion passed. The same group now gets 4 seats.")
    return actual


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("blasto", type=Path)
    parser.add_argument("--browser", action="store_true")
    args = parser.parse_args()
    cli = args.blasto.resolve(strict=True)
    with TemporaryDirectory() as temp:
        root = Path(temp)
        program, report = root / "seats.blasto", root / "failure.json"
        program.write_bytes(SOURCE)
        actual = browser_result(cli, program, True) if args.browser else 3
        failure = dict(function="seats", inputs=[3, 1], expected=4, actual=actual)

        assert failure == json.loads(BRIDGE.with_name("failure.json").read_bytes())

        def invoke(out, *options, accept=False):
            result = subprocess.run([sys.executable, BRIDGE, program, report, "--function", "seats",
                                     "--blasto", cli, "--out", out, *options],
                                    cwd=root, capture_output=True, timeout=90)
            assert (result.returncode == 0) == accept, result.stderr
            assert b"private-fixture" not in result.stdout + result.stderr
            assert program.read_bytes() == SOURCE and not program.with_suffix(".blasto.bak").exists()

        request, reply, candidate = root / "request.json", root / "reply.json", root / "candidate.blasto"
        for invalid in [{"log": "private-fixture"}, {"function": "other"}, {"inputs": ["3", 1]},
                        {"actual": True}, {"expected": -1}, {"actual": 9}, {"expected": 3},
                        {"inputs": [2**32]}, {"inputs": [0] * 9}, {"expected": 4.0}]:
            report.write_text(json.dumps({**failure, **invalid}))
            invoke(request)
            assert not request.exists()
        report.write_text(json.dumps(failure) + " " * 2048)
        invoke(request)
        assert not request.exists()
        report.write_text(json.dumps(failure)[:-1] + ',"actual":3}')
        invoke(request)
        assert not request.exists()
        report.write_text(json.dumps(failure))
        invoke(request, accept=True)
        repair = json.loads(request.read_bytes())
        saved = {"id": repair["id"], "rev": repair["rev"], "replace": "guests + staff"}
        assert saved == json.loads(BRIDGE.with_name("reply.json").read_bytes())
        for invalid in [{"rev": "0" * 64}, {"replace": "4"}, {"replace": "4; console.log(4)"}]:
            reply.write_text(json.dumps({**saved, **invalid}))
            invoke(candidate, "--reply", reply)
            assert not candidate.exists()
        reply.write_text(json.dumps(saved))
        invoke(candidate, "--reply", reply, accept=True)
        invoke(candidate, "--reply", reply)  # A rerun cannot overwrite an existing file.
        assert candidate.read_bytes() == SOURCE.replace(b"    return guests;\n", b"    return guests + staff;\n")
        if args.browser:
            browser_result(cli, candidate, False)
        print("Strict reports, reproduction, revision checks and independent candidate passed.")


if __name__ == "__main__":
    main()
