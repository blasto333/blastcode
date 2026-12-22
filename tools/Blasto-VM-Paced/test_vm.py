#!/usr/bin/env python3
"""Exercise the VM controls with a temporary checkout and fake CLIs only."""
import fcntl
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT=Path(__file__).resolve().parent
URL="https://github.com/blasto333/blasto.git"
PRIVATE = ("fake-private-value", "fake-server-secret", "test-only")

# Serve a synthetic account over the actual line-oriented app-server protocol.
# A fresh process may answer one rate-limit read. Everything else fails closed.
FAKE_CODEX = r'''#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys

home = Path.home()
log = home / "fake-launches"
if any(k in os.environ for k in ("GH_TOKEN", "OPENAI_API_KEY", "CODEX_API_KEY")):
    sys.exit(9)
args = sys.argv[1:]
if args == ["login", "status"]:
    print("logged out" if (home / "signed-out").exists() else "Logged in using ChatGPT")
elif args == ["exec", "--help"]:
    print("--ephemeral --strict-config --ignore-user-config --skip-git-repo-check --disable --sandbox --output-last-message")
elif args == ["app-server", "--listen", "stdio://"]:
    requested = initialized = read = False
    for line in sys.stdin:
        request = json.loads(line)
        method = request["method"]
        if method == "initialize" and not requested and request["id"] == 1:
            requested = True
            result = {"userAgent": "fake", "platformFamily": "unix", "platformOs": "linux", "codexHome": "/tmp/fake"}
        elif method == "initialized" and requested and "id" not in request:
            initialized = True
            continue
        elif method == "account/rateLimits/read" and initialized and not read and request["id"] == 2:
            read = True
            count = len(log.read_text().splitlines()) if log.exists() else 0
            mode = (home / "scenario").read_text()
            with (home / "reads").open("a") as f:
                print(mode, count, file=f)
            print("fake-server-secret", file=sys.stderr, flush=True)
            if mode == "unavailable":
                sys.exit(1)
            if mode == "invalid":
                print("{fake-server-secret", flush=True)
                sys.exit(0)
            result = json.loads((home / "quota.json").read_text())
            limits = result["rateLimits"]
            for key in ("primary", "secondary"):
                limits[key]["usedPercent"] += count
            if mode == "low":
                limits["primary"]["usedPercent"] = 99
            if mode == "exhausted":
                limits["secondary"]["usedPercent"] = 100
            if mode == "missing":
                del limits["secondary"]
            if mode == "disabled" or (mode == "revoke" and count >= 2):
                result["ordinaryUsageAllowed"] = False
        else:
            sys.exit(5)
        print(json.dumps({"id": request["id"], "result": result}), flush=True)
elif (args[:1] == ["exec"] and "--ephemeral" in args and
      'forced_login_method="chatgpt"' in args and 'sandbox_workspace_write.network_access=false' in args):
    prompt = sys.stdin.read()
    with log.open("a") as f:
        print(prompt.split("]")[0][1:], file=f)
    Path(args[args.index("--output-last-message") + 1]).write_text("Simulation only.")
else:
    sys.exit(4)
'''

def check(value, message):
    if not value:
        raise AssertionError(message)

def run():
    with tempfile.TemporaryDirectory(prefix="blasto-vm-test-") as name:
        home=Path(name).resolve()
        src=home/"blasto-source"
        state=home/".blasto-work"
        tools=home/"bin"
        tools.mkdir()
        git=shutil.which("git")
        check(git, "Git required")
        # Deliberately restrict the test PATH. No installed gh or codex can be used.
        (tools/"python3").symlink_to(sys.executable)
        # Deny all Git transports even if a future setup tries a clone.
        (tools/"git").write_text(
            "#!/usr/bin/env python3\nimport os, sys\nos.environ['GIT_ALLOW_PROTOCOL'] = ''\n"
            f"os.execv({git!r}, ['git', *sys.argv[1:]])\n")
        (tools/"git").chmod(0o700)
        env={"PATH":str(tools), "HOME":str(home), "LANG":"C.UTF-8", "GH_HOST":"do-not-use.invalid",
             "GH_TOKEN":"fake-private-value","OPENAI_API_KEY":"fake-private-value","CODEX_API_KEY":"fake-private-value",
             "GIT_CONFIG_NOSYSTEM":"1","GIT_CONFIG_GLOBAL":os.devnull,"GIT_ALLOW_PROTOCOL":"",
             "GIT_AUTHOR_NAME":"Test","GIT_AUTHOR_EMAIL":"test@example.invalid",
             "GIT_COMMITTER_NAME":"Test","GIT_COMMITTER_EMAIL":"test@example.invalid"}
        def command(*args, cwd=home, success=True):
            p=subprocess.run(args, env=env, cwd=cwd, capture_output=True, text=True, timeout=90)
            check(not any(marker in p.stdout+p.stderr for marker in PRIVATE),"private data in command output")
            check("Traceback (most recent call last)" not in p.stderr, "unexpected exception")
            check((p.returncode==0)==success, f"{args[0]} unexpected exit {p.returncode} {p.stdout[-300:]} {p.stderr[-300:]}")
            return p.stdout+p.stderr
        def vm(*args, success=True):
            return command(sys.executable,"-I",str(ROOT/"blasto_vm.py"),*args,success=success)
        shutil.copytree(ROOT/"preview", src)
        src.chmod(0o700)
        def local(*args):
            return command(git,*args,cwd=src).strip()
        local("init","-q","-b","main")
        local("remote","add","origin",URL)
        local("add",".")
        local("commit","-qm","Isolated test files")
        sha=local("rev-parse","HEAD")
        (home/"base").write_text(sha)
        (home/"pulls").write_text("[]")
        (tools/"gh").write_text("""#!/usr/bin/env python3
import os,json,sys
from pathlib import Path
d=Path.home()
if os.environ.get('GH_HOST')!='github.com' or 'GH_TOKEN' in os.environ:sys.exit(9)
if sys.argv[1:]==['api','repos/blasto333/blasto/branches/main']:
 print(json.dumps(dict(protected=not (d/'unprotected').exists(),commit=dict(sha=(d/'base').read_text()))))
elif sys.argv[1:]==['api','repos/blasto333/blasto/pulls?state=open&per_page=100']:
 print((d/'pulls').read_text())
else:sys.exit(5)
""")
        (tools/"codex").write_text(FAKE_CODEX)
        now = int(time.time())
        (home/"quota.json").write_text(json.dumps({
            "accountId": "test-only", "ordinaryUsageAllowed": True,
            "rateLimits": {
                "limitId": "codex", "planType": "plus",
                "credits": {"hasCredits": False, "unlimited": False},
                "primary": {"windowDurationMins": 300, "usedPercent": 20, "resetsAt": now + 900},
                "secondary": {"windowDurationMins": 10080, "usedPercent": 25, "resetsAt": now + 900}
            }
        }))
        scenario = home/"scenario"
        scenario.write_text("ok")
        reads = home/"reads"
        def samples():
            return reads.read_text().splitlines() if reads.exists() else []
        for file in ("gh","codex"):
            (tools/file).chmod(0o700)
        log=home/"fake-launches"
        check("BLASTO-100" in vm("plan") and not state.exists(),"plan changed state")
        check("prepared a paused queue" in vm("setup").lower(),"setup")
        vm("setup",success=False)
        check(json.loads((state/"limits.json").read_text())["jobs"]==0,"not paused")
        check("SPEC" in vm("doctor"),"doctor")
        before = len(samples())
        report=vm("usage")
        check("Weekly forecast | 73 points available" in report and "80% remaining" in report
              and "75% remaining" in report and samples()[before:]==["ok 0"], "incorrect usage forecast")
        check(not log.exists(),"usage launched a job")
        def batch(limit, reviewed=sha):
            return ("run","--reviewed",reviewed,"--limit",str(limit),"--execute","--included-only")
        args=batch(1)
        vm(*args,success=False)
        vm("set","--jobs","7",success=False)
        vm("set","--jobs","2","--ai","0")
        vm(*args[:-1],success=False)  # Legacy invocation without owner confirmation
        vm(*args[:-2],"--included-only",success=False)
        vm(*batch(1,"0"*40),success=False)
        for flag in [home/"unprotected",home/"signed-out",state/"STOP"]:
            flag.touch()
            vm(*args,success=False)
            flag.unlink()
        with (state/"lock").open("a") as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            vm(*args,success=False)
        (home/"base").write_text("f"*40)
        vm(*args,success=False)
        (home/"base").write_text(sha)
        for mode in ("low","disabled","exhausted","missing","unavailable","invalid"):
            scenario.write_text(mode)
            before = len(samples())
            vm(*args,success=False)
            check(samples()[before:]==[f"{mode} 0"], f"{mode} did not use one fresh read")
            check(not log.exists(), f"{mode} quota allowed a launch")
            # These scenarios are separate accounts with independent meters.
            # Move the synthetic observation aside before testing the next one.
            if (state/"usage.json").exists():
                (state/"usage.json").rename(home/("fixture-" + mode + ".json"))
        with (state/"usage.lock").open("a") as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            check("held" in vm("status"),"status did not show held lock")
            vm("set","--jobs","3",success=False)
            vm("set","--ai","1",success=False)
            vm(*args,success=False)
        for value in ("0","26","-1"):
            vm(*args,"--reserve",value,success=False)
        # Reserve a waiting manager, then pause it without waiting a minute.
        scenario.write_text("low")
        with subprocess.Popen([sys.executable,"-I",str(ROOT/"blasto_vm.py"),*args,
                               "--wait-minutes","1"],env=env,cwd=home,stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE,text=True) as waiting:
            try:
                count=len(samples())
                until=time.monotonic()+10
                while (not (state/"usage.json").exists() or len(samples())==count) and time.monotonic()<until:
                    time.sleep(.05)
                check((state/"usage.json").exists(),"waiting forecast was not saved")
                vm("pause")
                _,err=waiting.communicate(timeout=9)
                check(waiting.returncode!=0 and "Paused during pacing wait" in err,"pause while waiting")
            finally:
                if waiting.poll() is None:
                    waiting.kill()
        check(not log.exists(),"waiting bypassed pause")
        (state/"usage.json").rename(home/"held-fixture.json")
        vm("set","--jobs","2")
        check(json.loads((state/"limits.json").read_text())["ai"]==0,"disabled stream reopened")
        scenario.write_text("ok")
        def hold(name):
            (home/"pulls").write_text(json.dumps([{"head":{"ref":"codex/"+name}}]))
        # A coordinator hold could be on page two. Filtering must not turn a
        # full page into a short one that the queue treats as complete.
        page = [{"head": {"ref": f"codex/stream-ai-example-{i}"}} for i in range(100)]
        (home/"pulls").write_text(json.dumps(page))
        vm("doctor", success=False)
        vm(*args, success=False)
        check(not log.exists(), "incomplete PR list allowed a launch")
        (home/"pulls").write_text(json.dumps(page[:99]))
        check("BLASTO, SPEC" in vm("doctor"), "short page was rejected")
        (home/"pulls").write_text(json.dumps(page[:98] + [{"head": {"ref": "codex/coord-review"}}]))
        vm(*args, success=False)
        check(not log.exists(), "stream filtering hid a coordinator hold")
        hold("coord-review")
        vm(*args,success=False)
        check(not log.exists(),"unexpected launch")
        hold("stream-blasto-feature")
        vm(*args)
        check(len(log.read_text().splitlines())==1,"stream PR should not hold streams (owner-approved)")
        vm("pause")
        vm(*args,success=False)
        check(len(log.read_text().splitlines())==1,"pause failed")
        (home/"pulls").write_text("[]")
        # Revoke ordinary use after the first of three requested starts.
        vm("set","--jobs","1")
        scenario.write_text("revoke")
        before = len(samples())
        vm(*batch(3),"--wait-minutes","0",success=False)
        observed = samples()[before:]
        check("revoke 1" in observed and "revoke 2" in observed, "no refresh between waves")
        check(len(log.read_text().splitlines())==2,"revocation failed to stop the batch")
        scenario.write_text("ok")
        vm("set","--jobs","2")
        vm(*batch(2))
        jobs=log.read_text().splitlines()
        check(len(set(jobs))==len(jobs)==4 and not any(j.startswith("AI") for j in jobs),"duplicate or disabled stream")
        check("review=" in vm("status"),"missing status")
        (src/"unreviewed").touch()
        vm(*args,success=False)
        vm("pause")
        check(log.read_text().splitlines()==jobs,"dirty checkout allowed another job")
        for file in state.rglob("*"):
            if file.is_file() and not file.is_symlink():
                contents = file.read_bytes()
                check(not any(marker.encode() in contents for marker in PRIVATE), "private data in queue")
        print("VM checks passed. Four simulated launches, no network or model calls.")

if __name__=="__main__":
    run()
