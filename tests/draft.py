"""Linux CLI exercise with a real local Git repository, terminal and fake gh."""
import base64
import errno
from hashlib import sha256
import json
import os
from pathlib import Path
import pty
import select
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

REPO = "casey/tickets"
FILE = "cart.blasto"
BRANCH = "refs/heads/blasto-repair/"


def fake_api():
    # No real token, HTTP client or network service is involved.
    assert sys.argv[1:4] == ["api", "--hostname", "github.com"]
    assert not any(k in os.environ for k in ("GH_TOKEN", "GITHUB_TOKEN", "OPENAI_API_KEY", "BLASTO_ALERT_TOKEN"))
    state = json.loads(Path("mock.json").read_text())
    endpoint = sys.argv[4].removeprefix("repos/" + REPO + "/")
    payload = json.load(sys.stdin) if len(sys.argv) > 5 else None
    with Path("calls").open("a") as log:
        log.write(json.dumps([endpoint, payload]) + "\n")
    head, case = state["head"], state["case"]
    if endpoint.startswith("git/ref/heads/blasto-repair/"):
        return {"object": {"sha": "c" * 40}}
    if endpoint.startswith("pulls?state=all"):
        assert "casey%3Ablasto-repair%2F" + head in endpoint
        return [{"number": 1}] if case == "prior" else []
    if endpoint == "git/matching-refs/heads/blasto-repair/" + head:
        return [{"ref": BRANCH + head}] if case == "ref" else []
    if endpoint == "pulls" and case == "denied":
        sys.exit("private API error")
    return {
        "user": {"id": 1},
        "repos/" + REPO: {"full_name": REPO, "id": 4, "owner": {"id": 2 if case == "owner" else 1,
                         "login": "casey", "type": "User"}, "default_branch": "main"},
        "git/ref/heads/main": {"object": {"sha": "stale" if case == "stale" else head}},
        f"contents/{FILE}?ref={head}": {"type": "file", "sha": state["blob"], "encoding": "base64",
                                         "content": "" if case == "mismatch" else state["source"]},
        "git/commits/" + head: {"tree": {"sha": "a" * 40}},
        "git/trees": {"sha": "b" * 40},
        "git/commits": {"sha": "c" * 40},
        "git/refs": {},
        "pulls": {"draft": True, "head": {"sha": "c" * 40}, "base": {"sha": head}, "number": 7},
    }[endpoint]


def terminal(folder, env, command, case):
    master, slave = pty.openpty()
    output = b""
    prompted = False
    try:
        with subprocess.Popen(command, cwd=folder, env=env, stdin=slave, stdout=slave, stderr=slave) as child:
            os.close(slave)
            try:
                while True:
                    assert select.select([master], [], [], 60)[0], "draft timeout"
                    try:
                        chunk = os.read(master, 4096)
                    except OSError as error:
                        if error.errno == errno.EIO:
                            break
                        raise
                    if not chunk:
                        break
                    output += chunk
                    if not prompted and b"press Enter to cancel" in output:
                        prompted = True
                        assert b"- price + quantity" in output and b"+ price * quantity" in output
                        assert not (folder / "calls").exists()
                        if case == "changed":
                            (folder / "hidden").write_text("test(total(1, 1) === 1);")
                        os.write(master, b"\n" if case == "cancel" else (REPO + "\n").encode())
                assert (child.wait(timeout=5) == 0) == (case == "ok"), output
            finally:
                if child.poll() is None:
                    child.kill()
    finally:
        os.close(master)
    return output.decode()


def automatic(cli, folder, env, git, original):
    # Only the model invocation is synthetic. The embedded Git adapter,
    # native compiler, revision checker and WASI runtime execute normally.
    stub = folder / "node"
    stub.write_text(f"#!{sys.executable}\n" + """
import json, os, sys
if sys.argv[-2:] == ["ollama", "fixture"]:
    data = json.load(sys.stdin)
    assert data["failure"]["got"] == "runtime error: division by zero"
    assert "total(77, 13)" not in json.dumps(data)
    with open("models", "a") as record:
        record.write("called")
    print(json.dumps(dict(id=data["id"], rev=data["rev"], replace="price * quantity")))
else:
    node = """ + repr(shutil.which('node')) + """
    os.execv(node, [node, *sys.argv[1:]])
""")
    stub.chmod(0o700)
    subprocess.check_call([cli, "connect", "ai", "ollama", "fixture"], cwd=folder, env=env)
    command = [cli, "fix", FILE, "--hidden-tests", "hidden", "--configured", "--auto-pr", REPO]
    calls = folder / "calls"
    (folder / "hidden").write_text("test(total(77, 13) === 1001);")

    def attempt(case, expected, **variables):
        calls.unlink(missing_ok=True)
        result = subprocess.run(command, cwd=folder, env=dict(env, **variables), text=True,
                                capture_output=True, timeout=45, stdin=subprocess.DEVNULL)
        assert (result.returncode == 0) == (case == "ok"), result
        assert expected in result.stdout + result.stderr, result
        return [json.loads(line) for line in calls.read_text().splitlines()] if calls.exists() else []

    assert not attempt("wrong", "one reproduced arithmetic crash")
    broken = original.replace(b"price + quantity", b"price / quantity")
    (folder / FILE).write_bytes(broken)
    git("add", FILE)
    git("-c", "user.email=fixture@example.invalid", "-c", "user.name=Fixture", "commit", "-qm", "crash")
    head = git("rev-parse", "HEAD")
    env["BLASTO_INCIDENT_REVISION"] = head
    assert not attempt("ci", "outside CI", CI="true")
    command[-1] = "other/tickets"
    assert not attempt("pin", "exact origin")
    command[-1] = REPO
    models = folder / "models"
    for case, message in [("owner", "personal repository owner"), ("prior", "already has a branch"),
                          ("ref", "already has a branch"), ("incident", "does not match"),
                          ("ok", "Draft PR: https://github.com/casey/tickets/pull/7"),
                          ("repeat", "already attempted")]:
        state = {"head": head, "blob": git("rev-parse", "HEAD:" + FILE), "case": case,
                 "source": base64.b64encode(broken).decode()}
        (folder / "mock.json").write_text(json.dumps(state))
        revision = "0" * 40 if case == "incident" else head
        entries = attempt(case, message, BLASTO_INCIDENT_REVISION=revision)
        writes = {url: body for url, body in entries if body}
        if case == "ok":
            assert writes["git/refs"]["ref"] == BRANCH + head
            assert writes["pulls"]["draft"] is True
            assert writes["git/trees"]["tree"][0]["content"] == original.decode().replace(
                "price + quantity", "price * quantity")
        else:
            assert not writes
        assert (models.read_text() if models.exists() else "") == ("called" if case in ("ok", "repeat") else "")
        assert git("rev-parse", "HEAD") == head and (folder / FILE).read_bytes() == broken
    print("Pinned crash-only Auto PR, ownership, revision binding and deduplication passed.")


def check_cart_rule(cli, folder, env, git, original):
    # Every existing price is 2 modulo 3. This shortcut passes those examples
    # but charges $1 for an empty cart when the price is zero.
    shortcut = "price * quantity + (price + 1) % 3"
    command = [cli, "fix", FILE, "--reply", "reply", "--hidden-tests", "hidden"]
    (folder / "hidden").write_text("test(total(5, 4) === 20);\ntest(total(77, 13) === 1001);\n")
    calls = folder / "calls"
    calls.unlink(missing_ok=True)

    def suggestion(source, expression):
        reply = dict(id="total.body", rev=sha256(source).hexdigest(), replace=expression)
        (folder / "reply").write_text(json.dumps(reply))

    (folder / FILE).write_bytes(original)
    suggestion(original, shortcut)
    baseline = json.loads(subprocess.check_output(command + ["--json"], cwd=folder, env=env, timeout=45))
    assert baseline["status"] == "verified" and baseline["hidden_tests"] == 2 and baseline["tests"] == 3
    assert not baseline["applied"] and not baseline["model_called"]

    guarded = original + b"\ntest.each(0, 16, price => total(price, 0) === 0);\n"
    (folder / FILE).write_bytes(guarded)
    git("add", FILE)
    git("-c", "user.email=fixture@example.invalid", "-c", "user.name=Fixture", "commit", "-qm", "cart rule")
    head = git("rev-parse", "HEAD")
    state = dict(head=head, blob=git("rev-parse", "HEAD:" + FILE), case="ok",
                 source=base64.b64encode(guarded).decode())
    (folder / "mock.json").write_text(json.dumps(state))

    suggestion(guarded, shortcut)
    out = terminal(folder, env, command + ["--pr"], "rule")
    assert "regression" in out and "press Enter to cancel" not in out, out
    assert not calls.exists() and (folder / FILE).read_bytes() == guarded

    suggestion(guarded, "price * quantity")
    out = terminal(folder, env, command + ["--pr"], "ok")
    assert "/pull/7" in out, out
    writes = {url: body for url, body in map(json.loads, calls.read_text().splitlines()) if body}
    assert writes["pulls"]["draft"] is True
    expected = guarded.decode().replace("price + quantity", "price * quantity")
    assert writes["git/trees"]["tree"][0]["content"] == expected
    assert git("rev-parse", "HEAD") == head and (folder / FILE).read_bytes() == guarded
    print("The empty cart rule stopped a shortcut before GitHub and stayed in the corrected draft.")


def run(cli, folder):
    examples = Path(__file__).resolve().parents[1] / "examples"
    original = (examples / FILE).read_bytes()
    (folder / FILE).write_bytes(original)
    (folder / "reply").write_bytes((examples / "repair/cart-reply.json").read_bytes())
    stub = folder / "gh"
    stub.write_text(f"#!{sys.executable}\n" + Path(__file__).read_text())
    stub.chmod(0o700)
    env = {key: os.environ[key] for key in ("CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN")
           if key in os.environ}
    env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
    env.update(HOME=str(folder), PATH=f"{folder}:{os.environ['PATH']}", GIT_CONFIG_NOSYSTEM="1",
               GIT_ALLOW_PROTOCOL="", OPENAI_API_KEY="fixture", GH_TOKEN="fixture", BLASTO_ALERT_TOKEN="fixture")

    def git(*args):
        return subprocess.check_output(["git", *args], cwd=folder, env=env, text=True).strip()

    git("init", "-q", "-b", "main")
    git("remote", "add", "origin", "https://github.com/" + REPO + ".git")
    git("add", FILE)
    git("-c", "user.email=fixture@example.invalid", "-c", "user.name=Fixture", "commit", "-qm", "test")
    state = {"head": git("rev-parse", "HEAD"), "blob": git("rev-parse", "HEAD:" + FILE),
             "source": base64.b64encode(original).decode()}
    calls = folder / "calls"
    command = [cli, "fix", FILE, "--reply", "reply", "--hidden-tests", "hidden", "--pr"]
    cases = {"ok": "/pull/7", "cancel": "cancelled", "owner": "personal repository owner",
             "stale": "GitHub main changed", "mismatch": "committed GitHub file",
             "changed": "hidden tests changed", "denied": "/compare/main...blasto-repair/",
             "regression": "hidden_regression", "repeat": "separate input",
             "staged": "staged edits", "wrong_host": "one github.com"}
    for case, expected in cases.items():
        calls.unlink(missing_ok=True)
        (folder / "mock.json").write_text(json.dumps(dict(state, case=case)))
        extra = {"repeat": "test(total(05,3) === 15);", "regression": "test(total(77, 13) === 999);"}
        (folder / "hidden").write_text(extra.get(case, "test(total(77, 13) === 1001);"))
        if case == "staged":
            (folder / FILE).write_bytes(original + b"\n")
            git("add", FILE)
            (folder / FILE).write_bytes(original)
        if case == "wrong_host":
            git("remote", "set-url", "origin", "https://github.com.example.invalid/" + REPO)
        out = terminal(folder, env, command, case)
        assert expected in out and "private API error" not in out, (case, out)
        assert (folder / FILE).read_bytes() == original and not (folder / (FILE + ".bak")).exists()
        assert git("rev-parse", "HEAD") == state["head"]
        if case == "staged":
            git("add", FILE)
        if case not in ("ok", "owner", "stale", "mismatch", "denied"):
            assert not calls.exists()
            continue
        assert "total(77, 13)" not in out and "total(77, 13)" not in calls.read_text()
        writes = [(url, body) for url, body in map(json.loads, calls.read_text().splitlines()) if body]
        if case not in ("ok", "denied"):
            assert not writes
            continue
        assert [url for url, body in writes] == ["git/trees", "git/commits", "git/refs", "pulls"]
        tree, commit, ref, pr = [body for url, body in writes]
        assert tree == {"base_tree": "a" * 40, "tree": [{"mode": "100644", "type": "blob", "path": FILE,
                        "content": original.decode().replace("price + quantity", "price * quantity")}]}
        assert commit["parents"] == [state["head"]] and ref["ref"].startswith(BRANCH)
        assert pr["draft"] is True and pr["base"] == "main" and "refs/heads/" + pr["head"] == ref["ref"]
    print(f"{len(cases)} interactive draft cases passed with fake GitHub responses.")
    git("remote", "set-url", "origin", "git@github.com:" + REPO + ".git")
    automatic(cli, folder, env, git, original)
    check_cart_rule(cli, folder, env, git, original)


if __name__ == "__main__":
    if Path(sys.argv[0]).name == "gh":
        print(json.dumps(fake_api()))
    else:
        with TemporaryDirectory(prefix="blasto-draft-") as tmp:
            run(Path(sys.argv[1]).resolve(), Path(tmp))
