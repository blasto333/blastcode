#!/usr/bin/env python3
"""Set up hosted model access for the manual Blasto examples workflow. Python 3.9+."""
import argparse
import getpass
import json
import os
import re
import shutil
import subprocess
import sys
import warnings

REPO = "blastoinc/blasto"
OWNER = 2765230
REPO_OWNER = 372207722
ENV = "blasto-models"
BASE = "repos/" + REPO
PATH = BASE + "/environments/" + ENV
PAGE = "https://github.com/" + REPO + "/settings/environments"
ACTION = "https://github.com/" + REPO + "/actions/workflows/repair.yml"
# Small, cost-conscious options for single-expression edits. Account access varies.
DEFAULTS = {
    "ANTHROPIC": "claude-haiku-5-5",
    "OPENAI": "gpt-6-luna",
    "GEMINI": "gemini-3.5-flash-lite",
}
PROVIDERS = (
    ("Claude", "ANTHROPIC", "https://platform.claude.com/settings/keys"),
    ("OpenAI", "OPENAI", "https://platform.openai.com/api-keys"),
    ("Google Gemini", "GEMINI", "https://aistudio.google.com/apikey"),
)


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def ask(message):
    return input(message + " [y/N] ").strip().lower() in ("y", "yes")


def gh(args, data=""):
    # Never include a secret in process arguments or forward CLI diagnostics.
    env = dict(os.environ, GH_HOST="github.com", GH_PROMPT_DISABLED="1", GH_NO_UPDATE_NOTIFIER="1")
    for key in ("GH_DEBUG", "DEBUG", "GODEBUG", "GH_FORCE_TTY"):
        env.pop(key, None)
    proc = subprocess.run(["gh", *args], env=env, text=True, input=data,
                          capture_output=True, timeout=45)
    require(proc.returncode == 0, f"GitHub could not complete gh {args[0]}. "
            "Check gh auth status, repository admin access and the environment settings. "
            "Run again with --check to see what was saved.")
    return proc.stdout


def api(path, method="GET", body=None):
    args = ["api", "--hostname", "github.com", "--method", method, path]
    if body is not None:
        args.extend(["--input", "-"])
    return json.loads(gh(args, "" if body is None else json.dumps(body)) or "{}")


def environment():
    items = api(BASE + "/environments?per_page=100")
    require(items["total_count"] == len(items["environments"]), "Inspect the environments manually.")
    if any(item["name"].lower() == ENV for item in items["environments"]):
        return api(PATH)
    return None


def protections(current):
    if current is None:
        return False
    reviews = [r for r in current["protection_rules"] if r["type"] == "required_reviewers"]
    if len(reviews) != 1 or reviews[0].get("prevent_self_review", False):
        return False
    reviewers = reviews[0].get("reviewers", [])
    if len(reviewers) != 1 or reviewers[0]["type"] != "User" or reviewers[0]["reviewer"]["id"] != OWNER:
        return False
    policy = current.get("deployment_branch_policy") or {}
    if policy.get("protected_branches") or not policy.get("custom_branch_policies"):
        return False
    rules = api(PATH + "/deployment-branch-policies?per_page=100")
    return rules["total_count"] == 1 and len(rules["branch_policies"]) == 1 and (
        rules["branch_policies"][0]["name"], rules["branch_policies"][0]["type"]
    ) == ("main", "branch")


def setup(current):
    if current is None:
        print("The blasto-models environment is missing. The new environment will require "
              "blasto333 approval and restrict deployments to the main branch.")
        require(ask("Create that environment?"), "No environment created.")
        require(environment() is None, "The environment was just created elsewhere. Run --check.")
        api(PATH, "PUT", {"reviewers": [{"type": "User", "id": OWNER}],
                          "prevent_self_review": False,
                          "deployment_branch_policy": {"protected_branches": False,
                                                       "custom_branch_policies": True}})
        api(PATH + "/deployment-branch-policies", "POST", {"name": "main", "type": "branch"})
        current = environment()
    require(protections(current), "Review the existing environment at " + PAGE +
            ". Require blasto333 as sole reviewer with self-review allowed, and select only "
            "the main branch. No keys were sent.")
    if current.get("can_admins_bypass") is not False:
        print("Open the settings link and choose blasto-models. Uncheck "
              "Allow administrators to bypass configured protection rules. Save the change.")
        print(PAGE)
        require(ask("Recheck the saved settings now?"), "No keys were sent.")
        current = environment()
        require(protections(current) and current.get("can_admins_bypass") is False,
                "Approval protection is incomplete. No keys were sent.")


def names(kind):
    # Filter to names, so model values never appear in the terminal.
    field = "variables" if kind == "variable" else "secrets"
    output = gh(["api", "--hostname", "github.com", "--paginate", PATH + "/" + field,
                 "--jq", "." + field + "[].name"])
    return set(output.splitlines())


def status():
    variables, secrets = names("variable"), names("secret")
    for label, prefix, _ in PROVIDERS:
        model = "set" if prefix + "_MODEL" in variables else "missing"
        key = "set" if prefix + "_API_KEY" in secrets else "missing"
        print(f"{label:14} model {model:8} API key {key}")
    return variables, secrets


def save(kind, name, value):
    gh([kind, "set", name, "--repo", REPO, "--env", ENV], value)
    require(name in names(kind), f"GitHub did not confirm {name}. Check the environment.")
    print("Saved " + name)


def valid_model(value):
    return (len(value) <= 128 and re.fullmatch(r"[A-Za-z0-9][\w-]*(?:\.[\w-]+)*", value, re.ASCII)
            and not value.lower().startswith(("sk-", "aiza", "ghp_", "github_pat_", "ghs_")))


def configure(label, prefix, url, variables, secrets):
    if not ask(f"Set up {label}?"):
        return
    model = prefix + "_MODEL"
    key = prefix + "_API_KEY"
    if model not in variables or ask(f"Replace {model}?"):
        default = DEFAULTS[prefix]
        value = input(f"{model} (Enter for {default}, custom ID, or - to skip) ").strip() or default
        if value != "-":
            require(valid_model(value), "Invalid model ID. Never enter a key as a model ID.")
            save("variable", model, value)
    if key not in secrets or ask(f"Replace the existing {key} secret?"):
        print("Get an API key from " + url)
        # A redirected prompt must never fall back to visible keyboard input.
        with warnings.catch_warnings():
            warnings.simplefilter("error", getpass.GetPassWarning)
            value = getpass.getpass(f"{key} (hidden, Enter to skip) ")
        if value:
            require(re.fullmatch(r"[A-Za-z0-9_.-]{1,1024}", value), "Check the API key format.")
            current = environment()
            require(protections(current) and current.get("can_admins_bypass") is False,
                    "Environment protections changed. No key was sent.")
            save("secret", key, value)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Read names and protections only.")
    args = parser.parse_args()
    require(shutil.which("gh"), "Install GitHub CLI first. On macOS run brew install gh, then gh auth login.")
    require(args.check or (sys.stdin.isatty() and sys.stderr.isatty()),
            "Run in a private interactive terminal. Do not pipe credentials.")
    require(api("user")["id"] == OWNER, "Use gh auth login with the blasto333 account.")
    repo = api(BASE)
    require(repo["id"] == 1502668050 and repo["owner"]["id"] == REPO_OWNER and
            repo["full_name"] == REPO and repo["default_branch"] == "main" and
            repo["permissions"]["admin"], "Expected the original Blasto repository and its owner.")
    print("GitHub target is " + REPO + " / " + ENV)
    print("Qwen on the GitHub runner needs no configuration. No model calls or releases here.")
    current = environment()
    if args.check:
        if current is None:
            print("No blasto-models environment. Run without --check to set it up.")
            return
        print("Owner approval and main only:", protections(current))
        print("Administrator bypass disabled:", current.get("can_admins_bypass") is False)
        status()
        return
    setup(current)
    variables, secrets = status()
    for provider in PROVIDERS:
        configure(*provider, variables, secrets)
    print("\nSaved names (no credentials tested)")
    status()
    print("When ready, open " + ACTION)


if __name__ == "__main__":
    try:
        main()
    except (KeyboardInterrupt, EOFError, getpass.GetPassWarning):
        sys.exit("\nStopped. Run --check to see what was saved.")
    except (OSError, subprocess.TimeoutExpired, ValueError, KeyError):
        sys.exit("Setup interrupted. Check GitHub CLI access and run again with --check.")
