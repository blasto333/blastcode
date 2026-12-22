#!/usr/bin/env python3
"""Move Blasto's six Windows signing variables into the protected GitHub environment."""
import argparse
import json
import os
import shutil
import subprocess
import sys

REPO = "blastoinc/blasto"
OWNER = 2765230
REPO_OWNER = 372207722
BASE = "repos/" + REPO
ENV = "blasto-windows-signing"
DEST = BASE + "/environments/" + ENV
SOURCE = BASE + "/actions/variables"
TARGET = DEST + "/variables"
NAMES = (
    "AZURE_CERTIFICATE_PROFILE",
    "AZURE_CLIENT_ID",
    "AZURE_SIGNING_ACCOUNT",
    "AZURE_SIGNING_ENDPOINT",
    "AZURE_SUBSCRIPTION_ID",
    "AZURE_TENANT_ID",
)


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def api(path, method="GET", body=None):
    # Keep values out of command arguments, files, debug output and error messages.
    args = ["gh", "api", "--hostname", "github.com", "--method", method, path]
    if body is not None:
        args.extend(["--input", "-"])
    env = dict(os.environ, GH_HOST="github.com", GH_PROMPT_DISABLED="1", GH_NO_UPDATE_NOTIFIER="1")
    for key in ("GH_DEBUG", "DEBUG", "GODEBUG", "GH_FORCE_TTY"):
        env.pop(key, None)
    result = subprocess.run(args, input=json.dumps(body) if body else "", text=True,
                            env=env, timeout=40, capture_output=True)
    require(result.returncode == 0, f"GitHub could not complete {method} {path}. "
            "Check gh auth status, admin access and the signing environment. Rerun without --apply.")
    return json.loads(result.stdout or "{}")


def check_destination():
    require(api("user")["id"] == OWNER, "Sign into gh as blasto333.")
    repo = api(BASE)
    require(repo["id"] == 1502668050 and repo["owner"]["id"] == REPO_OWNER and
            repo["full_name"] == REPO and repo["permissions"]["admin"],
            "Expected admin access to blastoinc/blasto.")
    current = api(DEST)
    rules = current["protection_rules"]
    reviewers = [v for r in rules if r["type"] == "required_reviewers" for v in r["reviewers"]]
    require(current["name"] == ENV and (not reviewers or (
        len(reviewers) == 1 and reviewers[0]["type"] == "User" and reviewers[0]["reviewer"]["id"] == OWNER)),
        "Check required reviewers for blasto-windows-signing. Expected none or only blasto333.")
    policy = current.get("deployment_branch_policy") or {}
    require(policy.get("custom_branch_policies") and not policy.get("protected_branches"),
            "Select only the main branch for blasto-windows-signing.")
    allowed = api(DEST + "/deployment-branch-policies?per_page=100")
    require(allowed["total_count"] == 1 and
            [(p["type"], p["name"]) for p in allowed["branch_policies"]] == [("branch", "main")],
            "Check deployment restrictions. Expected just the main branch.")
    return current["id"], current.get("can_admins_bypass")


def variables(path):
    data = api(path + "?per_page=100")
    require(data["total_count"] == len(data["variables"]), "Incomplete variable list. Stopped.")
    return {v["name"]: v["value"] for v in data["variables"] if v["name"] in NAMES}


def migrate(apply):
    print(f"GitHub {REPO}  →  {ENV}")
    destination, bypass = check_destination()
    if bypass:
        print("Recommendation: disable administrator bypass in the signing environment.")
    source, target = variables(SOURCE), variables(TARGET)
    for name in NAMES:
        if name not in source:
            status = "already in environment" if name in target else "missing in both places"
        elif name not in target:
            status = "copy, verify, then remove repository copy"
        elif source[name] == target[name]:
            status = "identical, verify then remove repository copy"
        else:
            status = "CONFLICT"
        print(f"{name:28} {status}")
    require(all(name not in target or target[name] == value for name, value in source.items()),
            "Different values found. Resolve the conflict in GitHub first. Nothing changed.")
    require(all((source.get(name) or target.get(name, "")).strip() for name in NAMES),
            "A required variable is missing or empty. Fill it in first. Nothing changed.")
    if not source:
        print("All six are in the environment. Nothing to move.")
        return
    if not apply:
        print("Preview only. To move these variables, run python3 Blasto-Move-Azure.py --apply")
        return

    # POST creates a missing variable. Never update or replace an existing value.
    for name, value in source.items():
        if name not in target:
            api(TARGET, "POST", {"name": name, "value": value})
            print("Copied", name)
    expected = {**target, **source}
    require(variables(TARGET) == expected and variables(SOURCE) == source,
            "Verification failed. Kept all repository variables. Run the preview again.")
    print("Verified all six environment values. No secrets were touched.")
    if input("Type DELETE to remove only the verified repository copies: ").strip() != "DELETE":
        print("Kept the repository copies. Rerun --apply to finish later.")
        return
    require(check_destination()[0] == destination, "Environment changed. Stopped.")
    for name, value in source.items():
        require(variables(TARGET) == expected and variables(SOURCE).get(name) == value,
                "Settings changed. Stopped before deleting " + name + ". Run the preview again.")
        api(SOURCE + "/" + name, "DELETE")
        print("Removed repository copy of", name)
    require(variables(TARGET) == expected and not variables(SOURCE),
            "Final check failed. Run the preview again.")
    print("Done. All six verified in blasto-windows-signing. No repository copies remain.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="Copy and verify, then ask before deleting.")
    args = parser.parse_args()
    require(shutil.which("gh"), "Install GitHub CLI (brew install gh), then run gh auth login.")
    require(not args.apply or sys.stdin.isatty(), "Run --apply in your own interactive terminal.")
    migrate(args.apply)


if __name__ == "__main__":
    try:
        main()
    except (KeyboardInterrupt, EOFError, OSError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError):
        sys.exit("Stopped. Run the preview again to see what is still in each location.")
