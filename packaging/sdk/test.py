"""Unpack a local SDK and use just its tools, independent of the build host PATH."""
from http.client import HTTPConnection
import json
from pathlib import Path
from selectors import DefaultSelector, EVENT_READ
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory


def verify(sdk, work):
    cli = sdk / "bin/blasto"
    source = sdk / "examples/web.blasto"
    env = {"PATH": "", "HOME": str(work), "TMPDIR": str(work)}
    options = dict(cwd=work, env=env, text=True)

    def run(*args):
        return subprocess.check_output([cli, *args], timeout=90, **options).strip()

    print(run("doctor"))
    assert json.loads(run("check", source, "--json")) == {"ok": True}
    docs = json.loads(run("doc", source, "--json"))
    assert docs["functions"][1]["route"]["path"] == "/price"
    tests = json.loads(run("test", source, "--json"))
    assert tests["ok"] and tests["tests"] == 5
    assert run("run", source) == "50"
    run("build", source, "--release", "--target", "wasm32-wasip1", "-o", "web.wasm")
    assert (work / "web.wasm").read_bytes()[:4] == b"\0asm"

    run("build", source, "--emit=server", "--release", "-o", "web")
    # Launch the compiled application without any development tools on PATH.
    with subprocess.Popen([work / "web", "--port", "0"], stdout=subprocess.PIPE, **options) as server:
        try:
            with DefaultSelector() as selector:
                selector.register(server.stdout, EVENT_READ)
                assert selector.select(timeout=10), "server did not start"
            ready = server.stdout.readline().strip()
            prefix = "Listening on http://127.0.0.1:"
            assert ready.startswith(prefix), ready
            client = HTTPConnection("127.0.0.1", int(ready[len(prefix):]), timeout=5)
            try:
                client.request("GET", "/price?cents=101&pct=50")
                response = client.getresponse()
                assert response.status == 200
                assert json.load(response) == {"cents": 50}
            finally:
                client.close()
        finally:
            server.terminate()
            server.wait(timeout=5)
    print("SDK checks, docs, native tests, native run, WASI build and HTTP passed on an empty PATH.")


if __name__ == "__main__":
    archive = Path(sys.argv[1])
    with TemporaryDirectory(prefix="blasto sdk ") as directory:
        tmp = Path(directory)
        with tarfile.open(archive, "r:xz") as package:
            package.extractall(tmp, filter="data")
        work = tmp / "client"
        work.mkdir()
        verify(tmp / archive.name.removesuffix(".tar.xz"), work)
