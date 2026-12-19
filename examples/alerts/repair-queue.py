"""Check one local Blasto panic. Only --run --budget 1 permits a model and a draft PR."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import stat
import subprocess
import sys
import tempfile
import time


def require(ok, message="Use the trusted repository root on main at the deployed commit."):
    if not ok:
        raise SystemExit(message)


def options():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    for name in ("queue", "service", "handler", "revision", "file", "hidden-tests", "repo", "blasto"):
        parser.add_argument("--" + name, required=True)
    parser.add_argument("--run", action="store_true")
    parser.add_argument("--budget", choices=["1"])
    a = parser.parse_args()
    require(a.run == bool(a.budget), "Supply both --run and --budget 1 or neither.")
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,63}", a.service)
            and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]{0,63}", a.handler)
            and re.fullmatch(r"[0-9a-f]{40}", a.revision)
            and re.fullmatch(r"[A-Za-z0-9-]+/[A-Za-z0-9_][A-Za-z0-9_.-]*", a.repo)
            and re.fullmatch(r"(?:[A-Za-z0-9_][A-Za-z0-9_.-]*/)*[A-Za-z0-9_][A-Za-z0-9_.-]*\.blasto", a.file),
            "Check the service, handler, revision, personal repository and relative source path.")
    return a


def git(*args):
    # Local reads only. Don't inherit Git overrides, authentication or model keys.
    env = dict(PATH=os.environ["PATH"], GIT_NO_REPLACE_OBJECTS="1", GIT_OPTIONAL_LOCKS="0",
               GIT_ALLOW_PROTOCOL="", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
    with tempfile.TemporaryFile() as out:
        subprocess.run(["git", "-c", "core.fsmonitor=false", *args], env=env, check=True,
                       stdout=out, stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL, timeout=10)
        out.seek(0)
        data = out.read(4097)
        require(len(data) <= 4096)
        return data.decode("ascii").removesuffix("\n")


def trusted(path, *, directory=False, executable=False):
    path = Path(path).absolute()
    info = path.lstat()
    require(path.resolve(strict=True) == path and not info.st_mode & 0o022
            and (info.st_uid == os.geteuid() or (executable and info.st_uid == 0))
            and (stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode)),
            "Choose owner-controlled files and directories without symlinks.")
    return info


def checkout(a):
    trusted(".", directory=True)
    trusted(".git", directory=True)
    require(os.path.isabs(a.blasto) and os.access(a.blasto, os.X_OK), "Use the absolute path to Blasto.")
    trusted(a.blasto, executable=True)
    require(0 < trusted(a.file).st_size <= 256 * 1024 and
            0 < trusted(a.hidden_tests).st_size <= 16 * 1024, "Check source and extra test sizes.")
    require(git("rev-parse", "--show-prefix") == "" and git("symbolic-ref", "HEAD") == "refs/heads/main"
            and git("rev-parse", "--verify", "HEAD") == a.revision)
    origin = git("config", "--local", "--get-all", "remote.origin.url")
    require(origin in {prefix + a.repo + suffix for prefix in ("https://github.com/", "git@github.com:")
                       for suffix in ("", ".git")}, "Choose the personal repository matching origin.")
    blob = git("rev-parse", "--verify", a.revision + ":" + a.file)
    require(re.fullmatch(r"[0-9a-f]{40}", blob)
            and git("ls-files", "--stage", "--", a.file) == f"100644 {blob} 0\t{a.file}"
            and git("hash-object", "--no-filters", "--", a.file) == blob,
            "Use an unchanged, committed source file.")


def reserve(a):
    # Derive the one permitted filename and its exact bytes from owner inputs.
    # Never enumerate the queue, parse a log or accept a command from an alert.
    record = dict(schema="blasto.incident.v1", service=a.service, handler=a.handler,
                  revision=a.revision, event="panic")
    line = (json.dumps(record, separators=(",", ":")) + "\n").encode()
    digest = hashlib.sha256(line).hexdigest()
    claim = digest + ".claimed"
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    require(not Path(a.queue).resolve().is_relative_to(Path.cwd()), "Keep the private queue outside Git.")
    trusted(a.queue, directory=True)
    root = os.open(a.queue, flags | os.O_DIRECTORY)
    try:
        info = os.fstat(root)
        require(info.st_uid == os.geteuid() and stat.S_IMODE(info.st_mode) == 0o700, "Use a private 0700 queue.")
        try:
            entry = os.open(digest + ".json", flags, dir_fd=root)
        except FileNotFoundError:
            print("No matching panic.")
            return False
        with os.fdopen(entry, "rb") as file:
            info = os.fstat(entry)
            require(stat.S_ISREG(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o600
                    and info.st_uid == os.geteuid() and info.st_nlink == 1
                    and info.st_size == len(line) and file.read(len(line) + 1) == line,
                    "Invalid incident. No repair attempted.")
        try:
            os.stat(claim, dir_fd=root, follow_symlinks=False)
        except FileNotFoundError:
            pass
        else:
            print("Already claimed.")
            return False
        require(0 <= time.time_ns() - info.st_mtime_ns <= 900_000_000_000, "Incident outside the 15-minute window.")
        if not a.run:
            print("Preview only. A matching panic is available for verification.")
            return False
        # Never unlock a spent request, even after failure, timeout or interruption.
        try:
            fd = os.open(claim, os.O_CREAT | os.O_EXCL | os.O_WRONLY | os.O_NOFOLLOW, 0o600, dir_fd=root)
        except FileExistsError:
            print("Already claimed.")
            return False
        with os.fdopen(fd, "wb") as file:
            os.fsync(file.fileno())
        os.fsync(root)
        return True
    finally:
        os.close(root)


def main():
    a = options()
    require(sys.platform in ("linux", "darwin") and os.getuid() == os.geteuid()
            and not {"CI", "GITHUB_ACTIONS", "GITHUB_RUN_ID", "GITHUB_EVENT_NAME", "GITHUB_REF", "GITLAB_CI",
                     "BUILDKITE", "JENKINS_URL", "CIRCLECI", "TF_BUILD"}.intersection(os.environ),
            "Run locally as the repository owner, outside CI.")
    checkout(a)
    if not reserve(a):
        return
    # The CLI checks the pin again, verifies owner access and reproduces the crash.
    keep = ("PATH", "HOME", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS",
            "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "CARGO_HOME",
            "ANTHROPIC_API_KEY", "GEMINI_API_KEY", "OPENAI_API_KEY")
    env = {key: os.environ[key] for key in keep if key in os.environ}
    env["BLASTO_INCIDENT_REVISION"] = a.revision
    cmd = [a.blasto, "fix", a.file, "--configured", "--hidden-tests", a.hidden_tests,
           "--function", a.handler, "--auto-pr", a.repo]
    with subprocess.Popen(cmd, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                          stderr=subprocess.DEVNULL, start_new_session=True) as job:
        try:
            require(job.wait(timeout=300) == 0, "Attempt stopped. Check the CLI setup and drafts before taking action.")
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            os.killpg(job.pid, signal.SIGKILL)
            raise
    print("Attempt finished. Review any draft in the repository.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, UnicodeError, subprocess.SubprocessError):
        sys.exit("Could not complete the check. Verify the checkout, paths and permissions.")
