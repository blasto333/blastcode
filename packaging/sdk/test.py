"""Unpack a local SDK and use just its tools, independent of the build host PATH."""
from hashlib import sha256
from http.client import HTTPConnection
import json
from pathlib import Path
from selectors import DefaultSelector, EVENT_READ
from shutil import which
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

    assert run("run", examples / "remove-item.blasto") == 'No second item.\n["Milk"]'
    assert run("test", examples / "empty-cart.blasto") == "17 passed, 0 failed"
    run("build", examples / "pantry.blasto", "-o", "pantry")
    saved = subprocess.check_output([work / "pantry", "Bread"], input='["Milk"]\n',
                                    timeout=10, **options)
    assert saved.strip() == '["Milk","Bread"]'
    bad = subprocess.run([work / "pantry", "Bread"], input='["Milk",7]\n',
                         capture_output=True, timeout=10, **options)
    assert bad.returncode != 0 and not bad.stdout and "Milk" not in bad.stderr
    assert "invalid JSON list at item 2: expected a string" in bad.stderr

    # Check the translated helper, without invoking PHP or modifying the fixture.
    for name, case in (("add", "add(2, 3) === 5"), ("typed", "due(101, 50) === 50")):
        php = examples / "migration" / f"{name}.php"
        result = json.loads(run("import", "php", php, "--json"))
        assert result["ok"] and result["language"] == "php"
        program = work / f"{name}.blasto"
        program.write_text(result["source"] + f"\ntest({case});\n")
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
    original_reply = reply.read_bytes()
    cart_tests = sdk / "examples/repair/cart.tests"
    generation = sdk / "examples/generation"
    quote = generation / "quote.blasto"
    original_quote = quote.read_bytes()

    def isolated(*args, ok=True):
        result = subprocess.run([cli, *args, "--json", "--isolate"], cwd=work, text=True,
                                capture_output=True, timeout=125)
        assert result.returncode == (0 if ok else 1), (result.stdout, result.stderr)
        data = json.loads(result.stdout)
        if ok and args[0] == "replay" and "--reply" not in args:
            # A replay request describes a failure. It hasn't verified a fix.
            assert "ok" not in data, data
        else:
            assert data["ok"] == ok, data
        assert source.read_bytes() == original
        assert reply.read_bytes() == original_reply
        assert quote.read_bytes() == original_quote
        assert not (work / "before.blasto.bak").exists()
        assert not quote.with_suffix(".blasto.bak").exists()
        return data

    gate = sdk / "examples/gate.blasto"
    for target in ([], ["--target", "wasm32-wasip1"]):
        assert isolated("test", gate, "--release", *target)["tests"] == 2
    assert isolated("test", source, ok=False)["failures"][0]["got"] == "8"
    replay = ["replay", source, "--function", "total"]
    request = isolated(*replay)
    assert request == {
        "schema": 1, "id": "total.body", "rev": sha256(original).hexdigest(),
        "signature": "function total(price: u32, quantity: u32): u32",
        "line": 3, "expression": "price + quantity",
        "failure": {"line": 6, "expr": "total(5, 3)", "got": "8", "want": "15"},
    }, request
    with_reply = [*replay, "--reply", reply]
    verified = isolated(*with_reply)
    assert verified == {
        **request, "ok": True, "replace": "price * quantity", "tests": 3,
        "targets": ["native", "wasm32-wasip1"], "applied": False,
    }, verified
    # The container supplies Node. Compare with a direct run when the host
    # also has a supported Node version, without requiring one to test the SDK.
    node = which("node")
    if node and int(subprocess.check_output([node, "-p", "parseInt(process.versions.node)"],
                                            env={}, timeout=10)) >= 22:
        for args, expected in ((replay, request), (with_reply, verified)):
            direct = subprocess.check_output([cli, *args, "--json"], cwd=work, timeout=90)
            assert json.loads(direct) == expected
        # Only the host adapter gets a simulated loopback model. Both
        # reproduction and verification use fresh isolated SDK workers.
        bridge = Path(__file__).resolve().parents[2] / "tests/propose.mjs"
        subprocess.run([node, bridge, cli, "--isolate"], cwd=work, check=True, timeout=720)
    stale = work / "stale.json"
    different_rev = sha256(original + b"\n").hexdigest()
    stale_bytes = json.dumps({**json.loads(original_reply), "rev": different_rev}).encode()
    stale.write_bytes(stale_bytes)
    assert isolated(*replay, "--reply", stale, ok=False)["code"] == "stale"
    assert stale.read_bytes() == stale_bytes

    answer = isolated("fix", source, "--function", "total", "--reply", reply)
    assert answer["targets"] == ["native", "wasm32-wasip1"]
    assert answer["tests"] == 3 and not answer["model_called"] and not answer["applied"]
    bad = work / "bad.json"
    proposal = json.loads(reply.read_text())
    proposal["replace"] = "15"
    bad.write_text(json.dumps(proposal))
    assert isolated("fix", source, "--reply", bad, ok=False)["code"] == "regression"
    assert isolated(*replay, "--reply", bad, ok=False)["code"] == "regression"
    # A reply may replace only the calculation. It cannot add tests or print.
    for edit in ("price * quantity; } test(total(1, 1) === 0);", "console.log(price)"):
        proposal["replace"] = edit
        bad.write_text(json.dumps(proposal))
        assert isolated(*replay, "--reply", bad, ok=False)["code"] == "expression"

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
    print("Isolated native and WASI tests, replay, saved fixes, generation and hidden checks passed.")


def verify(sdk, work):
    cli = sdk / "bin/blasto"
    source = sdk / "examples/web.blasto"
    env = {"PATH": "", "HOME": str(work), "TMPDIR": str(work)}
    options = dict(cwd=work, env=env, text=True)

    def run(*args):
        return subprocess.check_output([cli, *args], timeout=90, **options).strip()

    print(run("doctor"))
    room = Path(__file__).resolve().parents[2] / "spec/room.blastospec"
    assert json.loads(run("spec", "check", room)) == {"state": "valid", "examples": 2}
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
