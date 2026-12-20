"""Exercise the queue in private temporary directories with fake Git and Blasto."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

SCRIPT = Path(__file__).resolve().with_name("repair-queue.py")
REV = "a" * 40
OPT_IN = ["--run", "--budget", "1"]
CLI = """import json, os, sys
from pathlib import Path
root = Path.cwd().parent
with (root / 'calls').open('a') as out:
    print(json.dumps([sys.argv[1:], os.environ.get('BLASTO_INCIDENT_REVISION')]), file=out)
assert not any(name in os.environ for name in ['BLASTO_ALERT_TOKEN', 'GITHUB_TOKEN', 'GIT_DIR', 'NODE_OPTIONS'])
print('PRIVATE' * 100000)
sys.exit(int((root / 'fail').exists()))
"""
GIT = """import sys
from pathlib import Path
ref = 'a' * 40
blob = 'b' * 40
outputs = {
    'rev-parse --show-prefix': '',
    'symbolic-ref HEAD': 'refs/heads/main',
    'rev-parse --verify HEAD': ref,
    'config --local --get-all remote.origin.url': 'https://github.com/owner/demo.git',
    'rev-parse --verify ' + ref + ':src/room.blasto': blob,
    'ls-files --stage -- src/room.blasto': '100644 ' + blob + ' 0\\tsrc/room.blasto',
    'hash-object --no-filters -- src/room.blasto': blob
}
assert sys.argv[1:3] == ['-c', 'core.fsmonitor=false']
command = ' '.join(sys.argv[3:])
bad = Path('../bad')
print('PRIVATE' if bad.exists() and command.startswith(bad.read_text()) else outputs[command])
"""


def test(root):
    repo, queue = root / "checkout", root / "queue"
    queue.mkdir(mode=0o700)
    repo.mkdir(mode=0o700)
    (repo / ".git").mkdir(mode=0o700)  # Empty fixture, never accessed by real Git.
    (repo / "src").mkdir()
    (repo / "src/room.blasto").write_text("function main(): void {}")
    extra = root / "room.tests"
    extra.write_text("test(seats(4, 3) === 1);\n")
    for name, stub in [("blasto", CLI), ("git", GIT)]:
        tool = root / name
        tool.write_text("#!" + sys.executable + "\n" + stub)
        tool.chmod(0o700)

    def incident(event):
        raw = ('{"schema":"blasto.incident.v1","service":"demo","handler":"seats","revision":"'
               + REV + '","event":"' + event + '"}\n').encode()
        dest = queue / (hashlib.sha256(raw).hexdigest() + ".json")
        dest.write_bytes(raw)
        dest.chmod(0o600)
        return dest

    args = [sys.executable, "-I", SCRIPT, "--queue", queue, "--service", "demo", "--handler", "seats",
            "--revision", REV, "--file", "src/room.blasto", "--hidden-tests", extra,
            "--repo", "owner/demo", "--blasto", root / "blasto"]
    env = dict(PATH=str(root), HOME=str(root), GITHUB_TOKEN="PRIVATE", BLASTO_ALERT_TOKEN="PRIVATE",
               GIT_DIR="PRIVATE", NODE_OPTIONS="PRIVATE")

    def launch(flags=OPT_IN, more_env=None):
        return subprocess.Popen([*args, *flags], env={**env, **(more_env or {})},
                                cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    def check(child, ok=True):
        out = child.communicate(timeout=30)[0]
        assert b"PRIVATE" not in out and (child.returncode == 0) == ok, out[:200]
        return out

    calls = root / "calls"
    incident("slow")
    incident("repeated_500")
    assert b"No matching" in check(launch())
    alert = incident("panic")
    line = alert.read_bytes()
    for flags in [[], ["--run"], ["--budget", "1"], ["--run", "--budget", "2"]]:
        check(launch(flags), ok=not flags)
    for name in ("CI", "GITHUB_ACTIONS", "GITHUB_RUN_ID", "GITHUB_EVENT_NAME"):
        check(launch(more_env={name: "pull_request"}), ok=False)
    for command in ("symbolic-ref HEAD", "rev-parse --verify HEAD", "config", "ls-files", "hash-object"):
        (root / "bad").write_text(command)
        check(launch(), ok=False)
    (root / "bad").unlink()
    for bad in (line + b"PRIVATE", line.replace(b"seats", b"other"), b"x" * 65536):
        alert.write_bytes(bad)
        check(launch(), ok=False)
    alert.write_bytes(line)
    for delta in (-901, 60):
        then = time.time() + delta
        os.utime(alert, (then, then))
        check(launch(), ok=False)
    alert.unlink()
    alert.symlink_to(extra)
    check(launch(), ok=False)
    alert.unlink()
    incident("panic").chmod(0o644)
    check(launch(), ok=False)
    alert.chmod(0o600)
    queue.chmod(0o755)
    check(launch(), ok=False)
    queue.chmod(0o700)
    assert b"Preview" in check(launch([]))
    assert not calls.exists() and not list(queue.glob("*.claimed"))
    jobs = [launch() for _ in range(4)]
    for job in jobs:
        check(job)
    assert b"Already claimed" in check(launch())
    assert json.loads(calls.read_text()) == [[
        "fix", "src/room.blasto", "--configured", "--hidden-tests", str(extra),
        "--function", "seats", "--auto-pr", "owner/demo"
    ], REV]
    assert alert.read_bytes() == line
    assert len(list(queue.glob("*.claimed"))) == 1

    # A separate synthetic queue lets us observe failure without resetting a claim.
    queue = root / "other"
    queue.mkdir(mode=0o700)
    args[4] = queue
    incident("panic")
    (root / "fail").touch()
    check(launch(), ok=False)
    assert b"Already claimed" in check(launch())
    assert len(calls.read_text().splitlines()) == 2


if __name__ == "__main__":
    os.umask(0o077)
    with tempfile.TemporaryDirectory() as folder:
        test(Path(folder).resolve())
    print("Preview, alert validation, checkout pin, racing jobs and failed attempts passed.")
