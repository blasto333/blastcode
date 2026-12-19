#!/usr/bin/env python3
"""Configure the public Blasto repository with the signed-in GitHub CLI.

Run python3 Blasto-GitHub.py to inspect the plan. Add --apply to make changes.
No additional Python packages required. Requires an admin login to github.com.
"""

import argparse
from copy import deepcopy
import json
import subprocess
import sys

REPO = "blasto333/blasto"
RULESET = "/rulesets/29965230"
HOSTS = ("linux-x64", "darwin-arm64", "win32-x64")
CHECKS = [f"Build and test ({host})" for host in HOSTS] + ["package"]
ACTIONS_APP_ID = 15368
FEATURES = ("secret_scanning", "secret_scanning_push_protection")


def api(path="", method="GET", body=None):
    cmd = ["gh", "api", "--hostname", "github.com", "--method", method,
           "repos/" + REPO + path]
    if body is not None:
        cmd += ["--input", "-"]
    result = subprocess.run(cmd, input=None if body is None else json.dumps(body),
                            capture_output=True, text=True)
    if result.returncode:
        raise RuntimeError(f"{method} {path or REPO} failed. {result.stderr.strip()}")
    return json.loads(result.stdout) if result.stdout.strip() else {}


def updated_rules(data):
    if (data.get("source") != REPO or data.get("target") != "branch" or
            data.get("enforcement") != "active" or data.get("bypass_actors") != [] or
            data.get("conditions") != {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}}):
        raise RuntimeError("Unexpected ruleset scope or bypass list. Review the rules manually.")
    payload = {key: data[key] for key in ("name", "target", "enforcement",
                                          "conditions", "bypass_actors", "rules")}
    rules = payload["rules"]
    kinds = {rule["type"]: rule for rule in rules}
    if len(kinds) != len(rules) or set(kinds) - {
            "pull_request", "required_status_checks", "deletion", "non_fast_forward"
    } or "pull_request" not in kinds:
        raise RuntimeError("The branch rules changed. Review the rules manually.")
    kinds["pull_request"]["parameters"]["required_review_thread_resolution"] = True
    checks = kinds.get("required_status_checks")
    if checks is None:
        checks = {"type": "required_status_checks", "parameters": {
            "strict_required_status_checks_policy": False, "required_status_checks": []}}
        rules.append(checks)
    entries = checks["parameters"]["required_status_checks"]
    for name in CHECKS:
        found = [x for x in entries if x["context"] == name]
        if not found:
            entries.append({"context": name, "integration_id": ACTIONS_APP_ID})
        elif found[0].get("integration_id") != ACTIONS_APP_ID:
            raise RuntimeError(f"Check {name} already has another source. Review it manually.")
    return payload


def configure_rules():
    current = api(RULESET)
    change = updated_rules(deepcopy(current))
    # Require only jobs that actually ran on a successful PR, even if a new
    # build on main has yet to reach the packaging step.
    runs = api("/actions/workflows/build.yml/runs?event=pull_request&status=success&per_page=1")
    if not runs["workflow_runs"]:
        raise RuntimeError("Wait for a successful PR build before requiring its checks.")
    run_id = runs["workflow_runs"][0]["id"]
    recent = api(f"/actions/runs/{run_id}/jobs?per_page=100")
    jobs = {job["name"] for job in recent["jobs"] if job["conclusion"] == "success"}
    if not jobs.issuperset(CHECKS):
        raise RuntimeError("Review the check names in the latest successful PR build first.")
    if current["rules"] != change["rules"]:
        if api(RULESET) != current:
            raise RuntimeError("The rules changed during setup. Rerun after reviewing them.")
        api(RULESET, "PUT", change)
    active = api("/rules/branches/main")
    if not any(r["type"] == "pull_request" and
               r["parameters"]["required_review_thread_resolution"] for r in active):
        raise RuntimeError("Conversation resolution is not active.")
    required = {c["context"] for r in active if r["type"] == "required_status_checks"
                for c in r["parameters"]["required_status_checks"]
                if c.get("integration_id") == ACTIONS_APP_ID}
    if not required.issuperset(CHECKS):
        raise RuntimeError("Required checks were not confirmed on main.")


def configure_secrets():
    current = api().get("security_and_analysis") or {}
    requested = {k: {"status": "enabled"} for k in FEATURES
                 if current.get(k, {}).get("status") != "enabled"}
    if requested:
        api("", "PATCH", {"security_and_analysis": requested})
    result = api().get("security_and_analysis") or {}
    if any(result.get(k, {}).get("status") != "enabled" for k in FEATURES):
        raise RuntimeError("Verify secret scanning and push protection in GitHub settings.")


def configure_dependabot():
    api("/vulnerability-alerts", "PUT")
    api("/vulnerability-alerts")
    api("/automated-security-fixes", "PUT")
    status = api("/automated-security-fixes")
    if not status.get("enabled") or status.get("paused"):
        raise RuntimeError("Verify Dependabot security updates in GitHub settings.")


def configure_codeql():
    endpoint = "/code-scanning/default-setup"
    status = api(endpoint)
    if status["state"] == "not-configured":
        api(endpoint, "PATCH", {"state": "configured"})
        status = api(endpoint)
    if status["state"] != "configured":
        raise RuntimeError("CodeQL setup may still be running. Recheck in GitHub Security.")
    print("CodeQL languages:", ", ".join(status.get("languages", [])))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    metadata = api()
    if metadata["visibility"] != "public" or metadata["default_branch"] != "main":
        raise RuntimeError("This setup is for the public Blasto repository on main only.")
    if not metadata.get("permissions", {}).get("admin"):
        raise RuntimeError("A repository admin login is required.")
    tasks = [
        ("Require resolved PR conversations and passing Linux, macOS, Windows and packaging checks", configure_rules),
        ("Enable secret scanning and push protection", configure_secrets),
        ("Enable Dependabot alerts and security updates", configure_dependabot),
        ("Enable CodeQL default setup", configure_codeql),
    ]
    print("Repository:", metadata["html_url"])
    if not args.apply:
        updated_rules(api(RULESET))
        for title, _ in tasks:
            print("Planned:", title)
        print("No changes made. Run again with --apply to enable these protections.")
        return 0
    failed = False
    for title, task in tasks:
        try:
            task()
            print("Verified:", title)
        except (RuntimeError, KeyError, ValueError) as exc:
            print("Check manually:", title, "-", exc, file=sys.stderr)
            failed = True
    return int(failed)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, RuntimeError, KeyError, ValueError) as exc:
        sys.exit(str(exc))
