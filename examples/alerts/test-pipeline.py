"""Linux rehearsal with a real web server, compiler, queue and local Git checkout."""
import base64
from contextlib import contextmanager
from hashlib import sha256
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import re
import runpy
import select
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Thread

HERE = Path(__file__).resolve().parent
DRAFT = HERE.parents[1] / "tests/draft.py"
FIXTURE = runpy.run_path(str(DRAFT))
FILE, REPO = FIXTURE["FILE"], FIXTURE["REPO"]
SOURCE = (HERE / "empty-cart.blasto").read_text()
REPLY = HERE / "empty-cart-reply.json"
EXTRA = "test(total(77, 13) === 1001);\n"
EMPTY = "/cart?price=41377&quantity=0"


class Ollama(BaseHTTPRequestHandler):
    timeout = 5

    def log_message(self, *args):
        pass

    def do_POST(self):
        size = int(self.headers["Content-Length"])
        assert self.path == "/api/chat" and 0 < size <= 65536
        assert "Authorization" not in self.headers
        data = json.loads(self.rfile.read(size))
        self.server.requests.append(data)
        proposal = json.dumps({"replace": json.loads(REPLY.read_text())["replace"]})
        response = json.dumps({"message": {"role": "assistant", "content": proposal}, "done": True}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(response)))
        self.end_headers()
        self.wfile.write(response)


def isolate(root, port):
    # No inherited tokens, Git config, provider settings, real gh or default
    # model port. Only expose the public crate cache for the offline HTTP build.
    tools, home = root / "bin", root / "home"
    tools.mkdir()
    home.mkdir()
    registry = Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")) / "registry"
    for kind in ("cache", "index"):
        target = home / ".cargo/registry" / kind
        target.mkdir(parents=True)
        for folder in (registry / kind).glob("index.crates.io-*"):
            (target / folder.name).symlink_to(folder.resolve())
    env = dict(HOME=str(home), PATH=str(tools), GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="",
               CARGO_NET_OFFLINE="true", CARGO_INCREMENTAL="0")
    rust = dict(env, RUSTUP_HOME=os.getenv("RUSTUP_HOME", str(Path.home() / ".rustup")),
                RUSTUP_AUTO_INSTALL="0")
    if "RUSTUP_TOOLCHAIN" in os.environ:
        rust["RUSTUP_TOOLCHAIN"] = os.environ["RUSTUP_TOOLCHAIN"]
    sysroot = subprocess.check_output([shutil.which("rustc"), "--print", "sysroot"],
                                      env=rust, text=True, timeout=15).strip()
    for tool in ("cargo", "rustc"):
        (tools / tool).symlink_to(Path(sysroot) / "bin" / tool)
    for tool in ("git", "cc", "as", "ld"):
        (tools / tool).symlink_to(shutil.which(tool, path=os.defpath))

    # Run the real embedded Node adapter. Redirect only its expected local
    # Ollama fetch to this test's private port. Any other fetch must fail.
    bridge = tools / "fixture.cjs"
    bridge.write_text(f"""
const request = globalThis.fetch
globalThis.fetch = (url, options) => {{
  if (url !== 'http://127.0.0.1:11434/api/chat') throw Error('unexpected URL')
  return request('http://127.0.0.1:{port}/api/chat', options)
}}
""")
    shebang = f"#!{sys.executable} -I\n"
    node = shutil.which("node")
    (tools / "node").write_text(shebang + f"""
import os, sys
os.execv({node!r}, [{node!r}, "--require", {str(bridge)!r}, *sys.argv[1:]])
""")
    (tools / "gh").write_text(shebang + DRAFT.read_text())
    for tool in ("node", "gh"):
        (tools / tool).chmod(0o700)
    return env


@contextmanager
def server(cli, source, env):
    app = source.with_suffix(".server")
    subprocess.run([cli, "build", source, "--emit=server", "-o", app], env=env, cwd=source.parent,
                   stdin=subprocess.DEVNULL, check=True, timeout=180)
    with subprocess.Popen([app, "--port", "0", "--watch-ms", "5000"], env=env, cwd=source.parent,
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        try:
            assert select.select([child.stdout], [], [], 10)[0], "Server did not start"
            ready = re.fullmatch(rb"Listening on http://127\.0\.0\.1:(\d+)\n", child.stdout.readline())
            assert ready
            yield int(ready[1]), child.stderr
        finally:
            child.terminate()


def request(port, path):
    connection = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        return response.status, json.load(response)
    finally:
        connection.close()


def exercise(cli, root, model):
    env = isolate(root, model.server_port)
    repo = root / "repo"
    repo.mkdir()
    source = repo / FILE
    source.write_text(SOURCE)
    hidden = root / "extra.tests"
    hidden.write_text(EXTRA)

    def run(*args, data=b""):
        return subprocess.check_output(args, cwd=repo, env=env, input=data, timeout=90).decode().strip()

    run("git", "init", "--template=", "-q", "-b", "main")
    run("git", "remote", "add", "origin", "https://github.com/" + REPO + ".git")
    run("git", "add", FILE)
    run("git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "cart")
    head = run("git", "rev-parse", "HEAD")
    state = dict(head=head, blob=run("git", "rev-parse", "HEAD:" + FILE), case="ok",
                 source=base64.b64encode(source.read_bytes()).decode())
    (repo / "mock.json").write_text(json.dumps(state))
    calls = repo / "calls"
    queue = root / "queue"
    mapping = ["--service", "shop", "--handler", "total", "--revision", head, "--queue", queue]
    check = [sys.executable, "-I", HERE / "repair-queue.py", *mapping, "--file", FILE,
             "--hidden-tests", hidden, "--repo", REPO, "--blasto", cli]
    attempt = [*check, "--run", "--budget", "1"]

    with server(cli, source, env) as (original, stream):
        assert request(original, EMPTY) == (500, {"error": "calculation_failed"})
        assert select.select([stream], [], [], 5)[0], "Missing panic"
        event = stream.readline()
        assert json.loads(event) == {"schema": "blasto.watch.v1", "handler": "total", "event": "panic"}
        run(cli, "alerts", "--stdin", *mapping, data=event)
        receipt, = queue.iterdir()
        raw = receipt.read_bytes()
        assert receipt.name == sha256(raw).hexdigest() + ".json"
        assert json.loads(raw) == dict(schema="blasto.incident.v1", service="shop", handler="total",
                                       revision=head, event="panic")

        # Replay from the invented test alone, with no credentials or model.
        replay = json.loads(run(cli, "fix", FILE, "--reply", REPLY, "--json"))
        assert replay["status"] == "verified" and replay["tests"] == 2
        assert replay["targets"] == ["native", "wasm32-wasip1"]
        assert replay["model_called"] is False and replay["applied"] is False
        assert replay["replace"] == "price * quantity" and source.read_text() == SOURCE
        assert replay["crash"] == dict(line=6, expr="total(5, 0)", got="runtime error: division by zero", want="0")

        run(cli, "connect", "ai", "ollama", "fixture")
        assert "Preview only" in run(*check)
        assert not model.requests and not calls.exists()
        assert "Attempt finished" in run(*attempt)
        first = calls.read_bytes()
        run(cli, "alerts", "--stdin", *mapping, data=event)
        assert "Already claimed" in run(*attempt)
        assert receipt.read_bytes() == raw and calls.read_bytes() == first
        prompt, = model.requests
        assert prompt["model"] == "fixture"
        evidence = json.loads(prompt["messages"][1]["content"])
        assert evidence == {
            "signature": "function total(price: u32, quantity: u32): u32",
            "expression": "price / quantity",
            "failure": replay["crash"],
        }
        assert "41377" not in json.dumps(prompt) and "77, 13" not in json.dumps(prompt)
        assert b"41377" not in first and b"77, 13" not in first
        writes = [(route, body) for route, body in map(json.loads, first.splitlines()) if body is not None]
        assert [route for route, _ in writes] == ["git/trees", "git/commits", "git/refs", "pulls"]
        tree, commit, ref, pr = [body for _, body in writes]
        change, = tree["tree"]
        assert change["path"] == FILE and change["content"] == SOURCE.replace("price / quantity", "price * quantity")
        assert commit["parents"] == [head] and ref["ref"] == FIXTURE["BRANCH"] + head
        assert pr["draft"] is True and pr["base"] == "main" and "refs/heads/" + pr["head"] == ref["ref"]
        assert run("git", "rev-parse", "HEAD") == head and source.read_text() == SOURCE
        assert not (repo / (FILE + ".bak")).exists() and hidden.read_text() == EXTRA

        # A separate server runs the exact proposed file. The first stays unchanged.
        candidate = root / "candidate.blasto"
        candidate.write_text(change["content"])
        with server(cli, candidate, env) as (preview, _):
            assert request(preview, EMPTY) == (200, {"total": 0})
            assert request(preview, "/cart?price=5&quantity=3") == (200, {"total": 15})
            assert request(original, EMPTY)[0] == 500


if __name__ == "__main__":
    if not __debug__ or sys.platform != "linux":
        sys.exit("Run with Python 3.11+ on Linux without -O.")
    os.umask(0o077)
    with TemporaryDirectory() as folder, HTTPServer(("127.0.0.1", 0), Ollama) as stub:
        stub.requests = []
        worker = Thread(target=stub.serve_forever, daemon=True)
        worker.start()
        try:
            exercise(Path(sys.argv[1]).resolve(strict=True), Path(folder).resolve(), stub)
        finally:
            stub.shutdown()
            worker.join()
    print("One panic, one simulated draft. The preview returned 0 and 15. The original server stayed unchanged.")
