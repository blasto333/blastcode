"""Build and run reviewed, normalized Blasto inside the session's offline container.

Read one JSON record per line from stdin. Each record requires id, source,
source_sha256, and cases (argument arrays paired with expected text before
the final newline). An inspector supplies the digest of the approved source.
Optional fields are params, helper, check_only and embedded_tests.
"""

import argparse
from contextlib import suppress
import hashlib
import json
import os
from pathlib import Path
import resource
import signal
import subprocess
import sys
import tempfile


MIB = 1024 * 1024
OUTPUT_LIMIT = 16 * 1024
BUILD_TIMEOUT = 20
CASE_TIMEOUT = 4
TMP = Path("/tmp")
TARGETS = {"native": (), "wasi": ("--target", "wasm32-wasip1")}


def require_container():
    status = dict(line.split(":", 1) for line in Path("/proc/self/status").read_text().splitlines())
    if (os.getuid() == 0 or int(status["CapEff"], 16) != 0
            or status["NoNewPrivs"].strip() != "1" or status["Seccomp"].strip() != "2"):
        raise ValueError("run in the unprivileged session container with seccomp and no capabilities")
    interfaces = {line.split(":", 1)[0].strip() for line in Path("/proc/net/dev").read_text().splitlines()[2:]}
    if interfaces != {"lo"} or not os.statvfs("/").f_flag & os.ST_RDONLY:
        raise ValueError("require a read-only root filesystem and no network interfaces beyond loopback")
    mounts = [line.split(" - ", 1) for line in Path("/proc/self/mountinfo").read_text().splitlines()]
    if not any(before.split()[4] == str(TMP) and after.startswith("tmpfs ") for before, after in mounts):
        raise ValueError("require a disposable /tmp tmpfs")
    limits = {
        resource.RLIMIT_NPROC: 48,
        resource.RLIMIT_NOFILE: 128,
        resource.RLIMIT_CPU: 15,
        resource.RLIMIT_FSIZE: 64 * MIB,
    }
    for limit, maximum in limits.items():
        _, hard = resource.getrlimit(limit)
        if not 0 < hard <= maximum:
            raise ValueError(f"require a bounded {limit.name} of at most {maximum}")


def capture(stream):
    stream.seek(0)
    data = stream.read(OUTPUT_LIMIT + 1)
    return data[:OUTPUT_LIMIT], len(data) > OUTPUT_LIMIT


def command(work, args, *, timeout=BUILD_TIMEOUT, memory_mib=2048, case=False):
    env = {
        "PATH": os.environ.get("PATH", "/opt/rust/bin:/usr/local/bin:/usr/bin:/bin"),
        "HOME": str(work),
        "TMPDIR": str(work),
        "LANG": "C.UTF-8",
        "RUSTUP_AUTO_INSTALL": "0",
        "RUSTUP_HOME": "/usr/local/rustup",
        "CARGO_HOME": "/usr/local/cargo",
        "NODE_OPTIONS": "--disable-wasm-trap-handler --max-old-space-size=128",
    }

    def bound_resources():
        size = memory_mib * MIB
        resource.setrlimit(resource.RLIMIT_AS, (size, size))
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        if case:
            resource.setrlimit(resource.RLIMIT_FSIZE, (MIB, MIB))

    with tempfile.TemporaryFile(dir=work) as stdout, tempfile.TemporaryFile(dir=work) as stderr:
        process = subprocess.Popen(
            args, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
            start_new_session=True, preexec_fn=bound_resources,
        )
        timed_out = False
        try:
            process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            with suppress(ProcessLookupError):
                os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        out, out_truncated = capture(stdout)
        err, err_truncated = capture(stderr)
    report = {
        "returncode": process.returncode,
        "timed_out": timed_out,
        "stdout": out.decode("utf-8", errors="replace"),
        "stderr": err.decode("utf-8", errors="replace"),
        "stdout_truncated": out_truncated,
        "stderr_truncated": err_truncated,
    }
    return report, out


def compiler_json(report):
    if report["timed_out"] or report["stdout_truncated"]:
        return None
    try:
        value = json.loads(report["stdout"])
    except json.JSONDecodeError:
        return None
    return value if isinstance(value, dict) else None


def param_types(signature):
    _, _, tail = signature.partition("(")
    params, _, _ = tail.partition(")")
    return [param.rsplit(":", 1)[-1].strip() for param in params.split(",") if param.strip()]


def run_target(work, cli, wasi, path, flags, cases, embedded_tests):
    destination = work / ("program.wasm" if flags else "program")
    build, _ = command(work, [cli, "build", path, *flags, "-o", destination])
    compiled = build["returncode"] == 0 and not build["timed_out"] and destination.is_file()
    result = {"build": build, "compiled": compiled, "cases": []}
    if not compiled:
        return result

    program = ["node", "--no-warnings", wasi, destination] if flags else [destination]
    for inputs, expected in cases:
        with tempfile.TemporaryDirectory(dir=work, prefix="case-") as case_dir:
            outcome, raw = command(Path(case_dir), [*program, *inputs], timeout=CASE_TIMEOUT,
                                   memory_mib=2048 if flags else 512, case=True)
        outcome["matched"] = (outcome["returncode"] == 0 and not outcome["timed_out"]
                              and not outcome["stdout_truncated"] and raw == (expected + "\n").encode())
        result["cases"].append(outcome)
    if embedded_tests:
        tests, _ = command(work, [cli, "test", path, *flags, "--json"])
        result["embedded_tests"] = {
            "passed": tests["returncode"] == 0 and not tests["timed_out"],
            "report": tests,
        }
    return result


def validate(work, cli, wasi, row):
    code = row["source"].encode("utf-8")
    digest = hashlib.sha256(code).hexdigest()
    if digest != row["source_sha256"]:
        raise ValueError("source does not match the reviewed SHA-256")
    path = work / "main.blasto"
    path.write_bytes(code)
    cases = row["cases"]
    result = {"id": row["id"], "source_sha256": digest, "compiled": False,
              "passed": 0, "cases": len(cases), "targets": {}}

    check, _ = command(work, [cli, "check", path, "--json", "--suggest"])
    diagnostic = compiler_json(check)
    result["check"] = check
    result["diagnostic"] = diagnostic
    result["check_passed"] = check["returncode"] == 0 and bool(diagnostic and diagnostic.get("ok"))
    if not result["check_passed"] or row.get("check_only"):
        return result

    if "params" in row or row.get("helper"):
        docs, _ = command(work, [cli, "doc", path, "--json"])
        result["docs"] = compiler_json(docs)
        functions = (result["docs"] or {}).get("functions", [])
        if "params" in row:
            main = next((fn["signature"] for fn in functions if fn["name"] == "main"), None)
            result["params_match"] = main is not None and param_types(main) == row["params"]
    if row.get("helper"):
        affected, _ = command(work, [cli, "doc", path, "--affected", row["helper"], "--json"])
        result["affected"] = compiler_json(affected)
        result["helper_used"] = "main" in (result["affected"] or {}).get("direct_callers", [])

    for name, flags in TARGETS.items():
        result["targets"][name] = run_target(work, cli, wasi, path, flags, cases,
                                             row.get("embedded_tests", False))
    native, wasm = (result["targets"][target] for target in TARGETS)
    result["compiled"] = native["compiled"] and wasm["compiled"]
    result["passed"] = sum(a["matched"] and b["matched"] for a, b in zip(native["cases"], wasm["cases"]))
    if result["compiled"]:
        result["case_status_disagreement"] = any(a["matched"] != b["matched"]
                                                 for a, b in zip(native["cases"], wasm["cases"]))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    parser.add_argument("--wasi", required=True, type=Path)
    args = parser.parse_args()
    try:
        require_container()
        cli = args.blasto.resolve(strict=True)
        wasi = args.wasi.resolve(strict=True)
    except (OSError, ValueError) as error:
        parser.error(str(error))

    for line_number, line in enumerate(sys.stdin, 1):
        try:
            row = json.loads(line)
            with tempfile.TemporaryDirectory(dir=TMP, prefix="syntax-03-") as work:
                report = validate(Path(work), cli, wasi, row)
        except (KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
            parser.error(f"review record {line_number}: {error}")
        print(json.dumps(report, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
