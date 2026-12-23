#!/usr/bin/env python3
"""Local controls for the reviewed Blasto queue, with no live launch by default."""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
from types import ModuleType
import shutil
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent
PREVIEW = ROOT / "preview"
HOME = Path.home().resolve()
SOURCE = HOME / "blasto-source"
STATE = HOME / ".blasto-work"
URL = "https://github.com/blastoinc/blasto.git"
QUEUE = "tools/work_queue/"
PRIORITIES = "docs/handoffs/PRIORITIES.md"
PINS = {
    QUEUE + "run.py": "33bc0af3a1eeff700a9a9fe32fd29c45018c3d1ddca00495928e8fed14b526ab",
    QUEUE + "test_run.py": "e70302732ec0eff6b82e918a739a9d30595a8e738dc4d9258d0ef9371cbe20e5",
    QUEUE + "tasks.json": "9520a88fa4c0545937119f2d8f7bf2316a62eb8e4ee85e95de8f6f26e6d476cc",
    QUEUE + "tasks-wave2.json": "af5c8db25fbe0642b5f51df772142d1180756bef32f7f4d50b94040355e61a7d",
    PRIORITIES: "bc2abb5d0de09e0015fb9a150a7bfc9ae740052859c91339487e84d32a73df8b",
}
ROLES = ("blasto", "spec", "ai")
DEFAULT = dict(jobs=0, blasto=1, spec=1, ai=1)

class Stop(Exception):
    pass

def require(condition, reason):
    if not condition:
        raise Stop(reason)

def clean_env():
    # Use a dedicated account's normal CLI logins. Never forward API keys or bot tokens.
    return {"PATH": str(ROOT / "kit-bin") + os.pathsep + os.environ.get("PATH", os.defpath), "HOME": str(HOME),
            "LANG": "C.UTF-8", "GH_HOST": "github.com", "GH_PROMPT_DISABLED": "1",
            "GH_NO_UPDATE_NOTIFIER": "1", "GIT_TERMINAL_PROMPT": "0",
            "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
            "PYTHONDONTWRITEBYTECODE": "1", "CARGO_NET_OFFLINE": "true"} | {
            k: os.environ[k] for k in ("HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY",
                                      "http_proxy", "https_proxy", "no_proxy") if k in os.environ}

def output(args, cwd=None, timeout=45):
    env = clean_env()
    # Only the public Git download gets the host's credential-free HTTPS proxy.
    if args[0] == "git" and "clone" in args:
        for name in ("HTTPS_PROXY", "https_proxy"):
            value = os.environ.get(name)
            if value:
                proxy = urlsplit(value)
                require(proxy.scheme in ("http","https") and proxy.hostname and proxy.username is None
                        and proxy.password is None and proxy.path in ("","/") and not proxy.query and not proxy.fragment,
                        "Use a trusted HTTPS proxy without embedded credentials.")
                env[name] = value
        if os.environ.get("SSL_CERT_FILE"):
            env["SSL_CERT_FILE"] = os.environ["SSL_CERT_FILE"]
    p = subprocess.run(args, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                       capture_output=True, timeout=timeout)
    require(p.returncode == 0, f"{args[0]} failed. Check installation, access and rate limits directly on the VM.")
    return p.stdout.decode("utf-8")

def private(path):
    require(path.is_dir() and not path.is_symlink() and path.stat().st_uid == os.getuid()
            and not path.stat().st_mode & 0o077, f"Need a private, owned directory at {path}.")

def verify(root):
    for name, expected in PINS.items():
        file = root / name
        require(file.resolve() == file and file.is_file()
                and hashlib.sha256(file.read_bytes()).hexdigest() == expected,
                f"{name} differs from the reviewed kit. Check upstream changes before using it.")

def source():
    private(SOURCE)
    require((SOURCE/".git").is_dir() and not (SOURCE/".git").is_symlink(), "Need a dedicated checkout.")
    git = lambda *args: output(["git", "-c", "core.hooksPath=/dev/null", *args], SOURCE).strip()
    require(git("remote", "get-url", "origin") == URL, "Unexpected repository.")
    require(not git("status", "--porcelain", "--untracked-files=all"), "Review the changed checkout first.")
    verify(SOURCE)
    sha = git("rev-parse", "HEAD")
    require(re.fullmatch("[0-9a-f]{40}", sha), "Invalid Git revision.")
    for name, pin in PINS.items():
        blob = output(["git", "show", sha + ":" + name], SOURCE)
        require(hashlib.sha256(blob.encode()).hexdigest() == pin, "Unreviewed changes in the Git revision.")
    return sha

def offline_test(root):
    verify(root)
    test = "test_run.py"
    # Use only the validated source files. Ignore Python startup hooks and bytecode.
    with tempfile.TemporaryDirectory() as d:
        clean = Path(d)
        for name in PINS:
            dest = clean / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root / name, dest)
        verify(clean)
        p = subprocess.run([sys.executable, "-B", "-S", "-E", str(clean / QUEUE / test)],
                           env=clean_env(), cwd=clean, stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
        require(p.returncode == 0 and b"Ran 24 tests" in p.stderr, "Offline queue tests failed. Check Git and Python 3.11+.")
    print("24 offline queue tests passed. No live jobs.")

def read_catalog():
    rows = json.loads((PREVIEW / QUEUE / "tasks.json").read_text())
    tasks = {f"{role}-{i:03}": task for i,(role,task) in enumerate(rows,1)}
    wave2 = PREVIEW / QUEUE / "tasks-wave2.json"
    if wave2.is_file() and (STATE/"queue.json").is_file():
        # Wave 2 adds tasks numbered 101 to 200 after the finished wave 1 tasks.
        extra = json.loads(wave2.read_text())
        combined = {**tasks, **{f"{role}-{i:03}": task for i,(role,task) in enumerate(extra,101)}}
        if json.loads((STATE/"queue.json").read_text()).get("tasks") == combined:
            return combined
    return tasks

def write_new(path, data):
    with path.open("x", encoding="utf-8") as f:
        json.dump(data, f, indent=2)
        f.write("\n")

def state():
    private(STATE)
    for name in ("queue.json", "limits.json", "lock", "limits.lock", "STOP"):
        require(not (STATE / name).is_symlink(), "Linked queue controls are not supported.")
    manifest = json.loads((STATE/"queue.json").read_text())
    require(manifest["tasks"] == read_catalog() and re.fullmatch("[0-9a-f]{40}", manifest["base"]),
            "The existing queue differs from this catalog. Preserve it for review.")
    caps = json.loads((STATE/"limits.json").read_text())
    require(isinstance(caps, dict) and caps.keys() == DEFAULT.keys() and all(type(v) is int and 0 <= v <= 6 for v in caps.values()),
            "Invalid saved limits. Inspect the private queue.")
    return manifest["base"], caps

def busy(name="lock"):
    with (STATE/name).open("a") as f:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return True
        return False

def summary():
    sha, caps = state()
    print("Base", sha)
    require(not (STATE/"usage.lock").is_symlink(), "Linked usage lock.")
    print("Limits", json.dumps(caps), "| runner lock", "held" if busy() else "free",
          "| STOP", "present" if (STATE/"STOP").exists() else "absent")
    print("Paced manager lock", "held" if busy("usage.lock") else "free")
    counts = {r:dict(waiting=0, unfinished=0, blocked=0, review=0) for r in ROLES}
    for key in read_catalog():
        folder = STATE/key
        result = folder/"result.json"
        require(not folder.is_symlink() and not result.is_symlink(), "Linked job files need manual review.")
        label = "unfinished" if folder.exists() else "waiting"
        if result.exists():
            require(result.is_file() and result.stat().st_size <= 65536, "Unexpected result file.")
            label = json.loads(result.read_text())["status"]
            require(label in ("blocked","review"), "Unknown result state.")
        counts[key.split("-")[0].lower()][label] += 1
    for role,row in counts.items():
        print(role.upper(), " ".join(f"{k}={v}" for k,v in row.items()))
    print(f"Free disk {shutil.disk_usage(STATE).free / 2**30:.1f} GiB")
    return counts

def setup():
    require(not STATE.exists() and not STATE.is_symlink(),
            "Queue already exists. Use status. Never reset or duplicate it.")
    offline_test(PREVIEW)
    if not SOURCE.exists():
        require(not SOURCE.is_symlink(), "Unexpected source link.")
        with tempfile.TemporaryDirectory(dir=HOME, prefix=".blasto-clone-") as tmp:
            checkout = Path(tmp)/"source"
            output(["git", "-c", "core.hooksPath=/dev/null", "clone", "--depth", "1",
                    "--single-branch", "--branch", "main", "--no-tags", URL, str(checkout)], timeout=300)
            checkout.chmod(0o700)
            verify(checkout)
            require(not SOURCE.exists() and not SOURCE.is_symlink(), "Checkout appeared during setup.")
            checkout.rename(SOURCE)
    sha = source()
    # Reproduce the pinned runner's initial manifest and limits without calling run or --execute.
    STATE.mkdir(mode=0o700)
    write_new(STATE/"queue.json", {"base":sha, "tasks":read_catalog()})
    write_new(STATE/"limits.json", DEFAULT)
    print("Prepared a paused queue. Review this revision before a live run.")
    summary()

def readiness():
    sha, _ = state()
    require(sha == source(), "Base changed. Review unfinished work and the new main. Keep previous results.")
    for command in ["git", "gh", "codex"]:
        require(shutil.which(command), "Missing "+command)
    login = subprocess.run(["codex", "login", "status"], env=clean_env(), stdin=subprocess.DEVNULL,
                           capture_output=True, timeout=20)
    require(login.returncode == 0 and b"Logged in using ChatGPT" in login.stdout+login.stderr,
            "Owner must sign in to Codex with ChatGPT in a private VM terminal.")
    help_text = output(["codex", "exec", "--help"])
    require(all(flag in help_text for flag in ("--ephemeral", "--strict-config", "--ignore-user-config",
            "--skip-git-repo-check", "--disable", "--sandbox", "--output-last-message")),
            "Codex CLI lacks required options. Check the version.")
    # Call the exact upstream read-only checks, never the execution entry point.
    verify(PREVIEW)
    queue = ModuleType("queue_checks")
    queue.__file__ = str(PREVIEW / QUEUE / "run.py")
    # Read pinned bytes directly. Do not load a stale cache from __pycache__.
    src = (PREVIEW / QUEUE / "run.py").read_bytes()
    require(hashlib.sha256(src).hexdigest() == PINS[QUEUE+"run.py"], "Runner hash changed.")
    exec(compile(src, str(PREVIEW / QUEUE / "run.py"), "exec"), queue.__dict__)
    def checked_output(*args):
        return output(list(args), cwd=SOURCE, timeout=40)
    queue.output = checked_output
    try:
        states = queue.switches((SOURCE/PRIORITIES).read_text())
        eligible = queue.preflight(sha, states)
    except (ValueError, KeyError, TypeError) as exc:
        raise Stop("GitHub check failed. Check gh read access, protected main, handoff switches and rate limits.") from exc
    print("Verified ChatGPT login and protected main.", "Eligible by PR and handoff:", ", ".join(sorted(eligible)) or "none")
    print("Optional test tools on PATH:", ", ".join(k+"="+("yes" if shutil.which(k) else "no")
                                                for k in ("node","rustc","cargo")))
    return eligible

def runner(root, *args):
    verify(root)
    cmd=[sys.executable,"-I","-S","-B",str(root/QUEUE/"run.py"),*args]
    return subprocess.run(cmd, env=clean_env(), cwd=root, stdin=subprocess.DEVNULL).returncode

def limit(text):
    if not re.fullmatch("[0-6]", text):
        raise argparse.ArgumentTypeError("Expected 0 to 6.")
    return int(text)

def helper(name):
    # -I omits the script directory. Load only these two reviewed files.
    path = ROOT / (name + ".py")
    require(path.resolve() == path and path.is_file(), "Missing local quota helper.")
    module = ModuleType(name)
    exec(compile(path.read_bytes(), str(path), "exec"), module.__dict__)
    return module


def current_limits(reserve):
    private(STATE)
    ledger = STATE / "usage.json"
    require(not ledger.is_symlink(), "Linked usage file.")
    history = None
    if ledger.exists():
        info = ledger.stat()
        require(ledger.is_file() and info.st_uid == os.getuid() and not info.st_mode & 0o077
                and info.st_size <= 16384, "Review the private usage file.")
        history = json.loads(ledger.read_text())
        require(isinstance(history, dict) and history.get("windows"), "Review usage history.")
    try:
        meter = helper("meter")
        with tempfile.TemporaryDirectory(dir=STATE) as cwd:
            sample = meter.read_limits(clean_env(), cwd)
        saved, rows = helper("pace").evaluate(sample, history, int(time.time()), reserve)
    except ValueError as error:
        raise Stop(str(error)) from None
    for row in rows:
        name = "Weekly" if row["minutes"] == 10080 else f'{row["minutes"]} min'
        reset = time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime(row["end"]))
        print(f'{name} | {100-row["used"]}% remaining | resets {reset} | '
              f'{row["debt"]} points pending | estimate {row["cost"]} points/job')
    week = next(r for r in rows if r["minutes"] == 10080)
    hours = (week["end"] - saved["at"]) / 3600
    available = max(0, 100 - reserve - week["used"] - week["debt"])
    period = min(hours, 24)
    print(f"Weekly forecast | {available} points available over {hours:.2f} hours | "
          f"aim for {available * period / hours:.2f} points in the next {period:.2f} hours")
    print("Reserve", reserve, "points per window | quota allows up to",
          min(6, *(row["slots"] for row in rows)), "new jobs now", flush=True)
    return saved, rows


def save_reservation(data):
    with tempfile.NamedTemporaryFile("w", dir=STATE, delete=False) as f:
        json.dump(data, f)
        f.flush()
        os.fsync(f.fileno())
    os.replace(f.name, STATE/"usage.json")
    fd = os.open(STATE, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def paced_run(args):
    require(1 <= args.limit <= 100, "Limit must be between 1 and 100.")
    require(0 <= args.wait_minutes <= 10080, "Wait must be 0 to 10080 minutes.")
    remaining = args.limit
    wait_left = args.wait_minutes * 60
    while remaining:
        sha, caps = state()
        require(args.reviewed == sha, "Use the full SHA you reviewed.")
        require(not busy() and not (STATE/"STOP").exists(), "Runner busy or STOP present.")
        require(caps["jobs"] > 0, "Paused. Use set only after owner authorization.")
        counts = summary()
        require(not any(c["blocked"] or c["unfinished"] for c in counts.values()),
                "Inspect blocked or unfinished jobs first.")
        if not any(c["waiting"] for c in counts.values()):
            print("Queue complete.")
            break
        eligible = readiness()
        slots = sum(min(caps[r], counts[r]["waiting"]) for r in ROLES if r.upper() in eligible)
        require(slots, "No eligible waiting tasks under current limits.")
        saved, rows = current_limits(args.reserve)
        n = min(remaining, caps["jobs"], slots, *(r["slots"] for r in rows))
        if not n:
            save_reservation(saved)
            wait = max(r["wait"] for r in rows)
            print("Pacing hold. Recheck in about", wait, "seconds.")
            require(wait_left > 0, "No wave fits now. Use usage later to recheck.")
            delay = min(wait_left, max(30, wait))
            wait_left -= delay
            until = time.monotonic() + delay
            while (left := until - time.monotonic()) > 0:
                time.sleep(min(left, 5))
                require(state()[1]["jobs"] > 0 and not (STATE/"STOP").exists(),
                        "Paused during pacing wait.")
            continue
        require(state() == (sha, caps) and not busy() and not (STATE/"STOP").exists(),
                "Queue changed during allowance check.")
        require(all(r["end"] > time.time() + 60 for r in rows), "Reset imminent. Read usage again.")
        before = {key for key in read_catalog() if (STATE/key).exists()}
        helper("pace").book(saved, rows, n)
        save_reservation(saved)
        print("Starting up to", n, "jobs from this allowance reading.", flush=True)
        result = runner(SOURCE, "run", "--state", str(STATE), "--count", "100",
                        "--limit", str(n), "--execute")
        after = {key for key in read_catalog() if (STATE/key).exists()}
        started = len(after - before)
        if result == 0 and started <= n and before <= after:
            helper("pace").finish(saved, rows, started, int(time.time()))
            save_reservation(saved)
        require(result == 0 and 0 < started <= n and before <= after,
                "A wave stopped or no work started. Check status before resuming.")
        remaining -= started
        if started < n:
            print("Eligibility or capacity changed. Stopped after the smaller wave.")
            break
    print("New tasks started", args.limit - remaining)
    return 0


def manage(args):
    state()
    lock = STATE/"usage.lock"
    require(not lock.is_symlink(), "Linked usage lock.")
    with lock.open("a") as f:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise Stop("A paced run is active. Use status or pause.") from None
        return paced_run(args)


def main():
    os.umask(0o077)
    sys.dont_write_bytecode = True
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    commands = parser.add_subparsers(dest="action",required=True)
    for command in ("test","plan","setup","doctor","status","pause"):
        commands.add_parser(command,allow_abbrev=False)
    tune = commands.add_parser("set", allow_abbrev=False)
    for field in DEFAULT:
        tune.add_argument("--"+field,type=limit)
    live = commands.add_parser("run",allow_abbrev=False)
    live.add_argument("--limit",type=int,required=True)
    live.add_argument("--reviewed",required=True,metavar="FULL_SHA")
    live.add_argument("--execute",action="store_true",required=True)
    live.add_argument("--included-only", action="store_true", required=True,
                      help="Confirm you disabled paid overage and automatic credit purchases.")
    live.add_argument("--wait-minutes", type=int, default=0,
                      help="Total optional foreground pacing wait, never a schedule")
    usage = commands.add_parser("usage",allow_abbrev=False)
    for cmd in (usage,live):
        cmd.add_argument("--reserve", type=int, default=2, metavar="POINTS",
                         help="Keep 1 to 25 percentage points in each window (default 2).")
    args=parser.parse_args()
    if hasattr(args,"reserve"):
        require(1 <= args.reserve <= 25, "Reserve must be 1 to 25 percentage points.")
    require(sys.version_info >= (3,11), "Use Python 3.11 or newer.")
    require(os.geteuid()!=0, "Use a dedicated non-root account.")
    require(all(part.startswith("/") for part in clean_env()["PATH"].split(os.pathsep)),
            "Use absolute, trusted directories in PATH.")
    verify(PREVIEW)
    if args.action=="test":
        offline_test(PREVIEW)
    elif args.action=="plan":
        print("Catalog only. Preview defaults below do not reflect saved limits or current PRs.", flush=True)
        return runner(PREVIEW,"plan","--count","100")
    elif args.action=="setup":
        setup()
    elif args.action=="status":
        summary()
    elif args.action in ("pause","set"):
        _, current = state()
        flags = ["--jobs","0"] if args.action=="pause" else [
            value for name in DEFAULT if getattr(args,name) is not None
            for value in ("--"+name,str(getattr(args,name)))]
        require(flags,"Choose at least one limit.")
        increase = args.action == "set" and any(
            getattr(args, k) is not None and getattr(args,k) > current[k] for k in DEFAULT)
        if increase:
            lock = STATE/"usage.lock"
            require(not lock.is_symlink(), "Linked usage lock.")
            with lock.open("a") as control:
                try:
                    fcntl.flock(control, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    raise Stop("Wait for the paced run to finish before increasing limits.") from None
                require(not busy(), "Wait for the runner before increasing limits.")
                return runner(PREVIEW,"set","--state",str(STATE),*flags)
        return runner(PREVIEW,"set","--state",str(STATE),*flags)
    elif args.action=="doctor":
        summary()
        readiness()
        print("Verify isolation, active human assignments and usage separately. No new jobs launched.")
    elif args.action=="usage":
        state()
        login = subprocess.run(["codex", "login", "status"], env=clean_env(), stdin=subprocess.DEVNULL,
                               capture_output=True, timeout=20)
        require(login.returncode == 0 and b"Logged in using ChatGPT" in login.stdout+login.stderr,
                "Sign in privately with ChatGPT before reading usage.")
        _, rows = current_limits(args.reserve)
        wait = max(row["wait"] for row in rows)
        if wait:
            print("Pacing hold. Recheck in about", wait, "seconds.")
        print("Estimate only. No launches. Check local limits separately.")
    else:
        return manage(args)
    return 0

if __name__=="__main__":
    try:
        sys.exit(main())
    except Stop as exc:
        sys.exit("Stopped. "+str(exc))
    except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError):
        sys.exit("Stopped. Check the VM prerequisites, private queue files and connection. No automatic retries.")
