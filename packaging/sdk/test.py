"""Unpack a local SDK and use just its tools, independent of the build host PATH."""
from hashlib import sha256
from http.client import HTTPConnection
import json
from pathlib import Path
from selectors import DefaultSelector, EVENT_READ
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory


def verify_examples(examples, work, run, options):
    gate = examples / "gate.blasto"
    assert run("run", gate, "--", "Alex", "4", "3") == "Alex"
    run("build", gate, "--release", "-o", "gate")
    output = subprocess.check_output([work / "gate", "Alex", "4", "5"], timeout=10, **options)
    assert output.strip() == "Waitlist"
    assert run("run", examples / "eligibility.blasto") == "true\nAdmit"

    # Check the translated helper, without invoking PHP or modifying the fixture.
    for name, case in (("add", "add(2, 3) == 5"), ("typed", "due(101, 50) == 50")):
        php = examples / "migration" / f"{name}.php"
        result = json.loads(run("import", "php", php, "--json"))
        assert result["ok"] and result["language"] == "php"
        program = work / f"{name}.blasto"
        program.write_text(result["source"] + f"\ntest {case}\n")
        tests = json.loads(run("test", program, "--json"))
        assert tests["ok"] and tests["tests"] == 1

    # Saved replies must match the exact source bytes. Checking the bundle
    # doesn't require the separate Node.js runtime for running these replies.
    for source, reply in (
        ("cart.blasto", "repair/cart-reply.json"),
        ("repair/price.blasto", "repair/reply.json"),
        ("generation/quote.blasto", "generation/reply.json"),
    ):
        revision = sha256((examples / source).read_bytes()).hexdigest()
        assert json.loads((examples / reply).read_text())["rev"] == revision, reply


def verify_isolation(sdk, work):
    # Docker stays on the host. Inputs cross stdin only after the worker
    # verifies the kernel controls, before the SDK parses the program.
    cli = sdk / "bin/blasto"
    source = work / "before.blasto"
    original = (sdk / "examples/cart.blasto").read_bytes()
    source.write_bytes(original)
    reply = sdk / "examples/repair/cart-reply.json"
    cart_tests = sdk / "examples/repair/cart.tests"
    generation = sdk / "examples/generation"
    quote = generation / "quote.blasto"
    original_quote = quote.read_bytes()

    def isolated(*args, ok=True):
        result = subprocess.run([cli, *args, "--json", "--isolate"], cwd=work, text=True,
                                capture_output=True, timeout=125)
        assert result.returncode == (0 if ok else 1), (result.stdout, result.stderr)
        data = json.loads(result.stdout)
        assert data["ok"] == ok, data
        assert source.read_bytes() == original
        assert quote.read_bytes() == original_quote
        assert not (work / "before.blasto.bak").exists()
        assert not quote.with_suffix(".blasto.bak").exists()
        return data

    gate = sdk / "examples/gate.blasto"
    for target in ([], ["--target", "wasm32-wasip1"]):
        assert isolated("test", gate, "--release", *target)["tests"] == 2
    assert isolated("test", source, ok=False)["failures"][0]["got"] == "8"
    answer = isolated("fix", source, "--function", "total", "--reply", reply)
    assert answer["targets"] == ["native", "wasm32-wasip1"]
    assert answer["tests"] == 3 and not answer["model_called"] and not answer["applied"]
    bad = work / "bad.json"
    proposal = json.loads(reply.read_text())
    proposal["replace"] = "15"
    bad.write_text(json.dumps(proposal))
    assert isolated("fix", source, "--reply", bad, ok=False)["code"] == "regression"

    fixed = isolated("fix", source, "--reply", reply, "--hidden-tests", cart_tests)
    assert fixed == {**answer, "hidden_tests": 1}
    generated = isolated("generate", quote, "--function", "quote",
                         "--reply", generation / "reply.json",
                         "--hidden-tests", generation / "quote.tests")
    assert generated["targets"] == answer["targets"] and not generated["applied"]
    assert generated["tests"] == 3 and generated["hidden_tests"] == 1

    # All public quantities are below four. This reply charges zero for four items.
    proposal["replace"] = "price * (quantity % 4)"
    bad.write_text(json.dumps(proposal))
    assert isolated("fix", source, "--reply", bad)["tests"] == 3
    rejected = isolated("fix", source, "--reply", bad, "--hidden-tests", cart_tests, ok=False)
    assert rejected["code"] == "hidden_regression", rejected
    print("Isolated native and WASI tests, saved fixes, generation and hidden checks passed.")


def verify(sdk, work):
    cli = sdk / "bin/blasto"
    source = sdk / "examples/web.blasto"
    env = {"PATH": "", "HOME": str(work), "TMPDIR": str(work)}
    options = dict(cwd=work, env=env, text=True)

    def run(*args):
        return subprocess.check_output([cli, *args], timeout=90, **options).strip()

    print(run("doctor"))
    verify_examples(sdk / "examples", work, run, options)
    assert json.loads(run("check", source, "--json")) == {"ok": True}
    docs = json.loads(run("doc", source, "--json"))
    assert docs["functions"][1]["route"]["path"] == "/price"
    tests = json.loads(run("test", source, "--json"))
    assert tests["ok"] and tests["tests"] == 5
    assert run("run", source) == "50"
    run("build", source, "--release", "--target", "wasm32-wasip1", "-o", "web.wasm")
    assert (work / "web.wasm").read_bytes()[:4] == b"\0asm"

    run("build", sdk / "examples/migration/cart.blasto", "--release", "--emit=worker", "-o", "worker")
    worker = work / "worker"
    assert (worker / "program.wasm").read_bytes()[:4] == b"\0asm"
    assert json.loads((worker / "routes.json").read_text())[0]["path"] == "/cart"
    assert json.loads((worker / "wrangler.jsonc").read_text())["main"] == "worker.mjs"
    assert (worker / "worker.mjs").is_file()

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
    print("SDK examples, arguments, PHP imports, docs, native tests, WASI build and HTTP passed on an empty PATH.")


if __name__ == "__main__":
    archive = Path(sys.argv[1])
    with TemporaryDirectory(prefix="blasto sdk ") as directory:
        tmp = Path(directory)
        with tarfile.open(archive, "r:xz") as package:
            package.extractall(tmp, filter="data")
        work = tmp / "client"
        work.mkdir()
        sdk = tmp / archive.name.removesuffix(".tar.xz")
        verify(sdk, work)
        if "--isolate" in sys.argv[2:]:
            verify_isolation(sdk, work)
