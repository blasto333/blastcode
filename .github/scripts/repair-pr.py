"""Open a draft from the offline verifier's output. Never execute the candidate."""
import base64
import json
import os
from pathlib import Path
import re
import runpy
import subprocess

repair = runpy.run_path(str(Path(__file__).with_name("repair-example.py")))
require, summary = repair["require"], repair["summary"]
REPO = "blasto333/blasto"
URL = f"https://github.com/{REPO}"
LIMIT = 16 * 1024


def change(key, encoded):
    require(key in ("tickets", "shop", "web"), "No PR for this example.")
    path, name, _ = repair["sample"](key)
    relative = path.relative_to(repair["ROOT"]).as_posix()
    require(len(encoded) <= 4 * ((LIMIT + 2) // 3), "Suggestion too large.")
    try:
        source = base64.b64decode(encoded, validate=True)
        require(len(source) <= LIMIT, "Suggestion too large.")
        updated = source.decode("utf-8")
    except ValueError:
        raise SystemExit("Invalid source encoding.") from None

    # The read-only job already ran the compiler. Independently bound the diff
    # to the one-line calculation of the expected helper in these examples.
    original = subprocess.check_output(["git", "cat-file", "blob", "HEAD:" + relative],
                                       cwd=repair["ROOT"])
    before = original.decode("utf-8").split("\n")
    after = updated.split("\n")
    require(len(before) == len(after), "Line count changed.")
    changed = [i for i, line in enumerate(before) if line != after[i]]
    require(len(changed) == 1, "Expected one changed line.")
    i = changed[0]
    header = rf"function {name}\([a-zA-Z0-9_ ,:]+\): [iu](8|16|32|64) \{{"
    require(0 < i < len(before) - 1 and re.fullmatch(header, before[i - 1])
            and before[i + 1] == "}", "Unexpected helper or edit location.")
    for line in (before[i], after[i]):
        require(re.fullmatch(r"    return [a-zA-Z0-9_ (),+*/%-]+;", line) and line[11:-1].strip()
                and all(mark not in line for mark in ("//", "/*", "*/")), "Expected a simple calculation.")
    return relative, name, updated


def api(endpoint, data=None):
    command = ["gh", "api", "--hostname", "github.com", f"repos/{REPO}/{endpoint}"]
    if data is not None:
        command += ["--method", "POST", "--input", "-"]
    result = subprocess.run(command, input=json.dumps(data) if data is not None else "",
                            capture_output=True, text=True, timeout=30)
    require(result.returncode == 0, f"GitHub request failed for {endpoint}.")
    return json.loads(result.stdout)


def main():
    env = os.environ
    require(env["GITHUB_REPOSITORY"] == REPO and env["GITHUB_REF"] == "refs/heads/main"
            and env["GITHUB_ACTOR"] == env["GITHUB_TRIGGERING_ACTOR"] == "blasto333"
            and env["GITHUB_EVENT_NAME"] == "workflow_dispatch" and env.get("GH_TOKEN"),
            "Expected the owner's manual workflow on main.")
    base, run, attempt = env["GITHUB_SHA"], env["GITHUB_RUN_ID"], env["GITHUB_RUN_ATTEMPT"]
    require(re.fullmatch("[0-9a-f]{40}", base) and re.fullmatch("[0-9]+", run)
            and re.fullmatch("[0-9]+", attempt), "Invalid run metadata.")
    relative, name, source = change(env["EXAMPLE"], env["VERIFIED_SOURCE"])
    branch = f"blasto-repair/{run}-{attempt}"
    title = f"Repair {name} in {relative}"
    body = (f"[Blasto run]({URL}/actions/runs/{run}/attempts/{attempt}) checked this "
            f"one-line suggestion against {base} on native and WASI, including one extra case. "
            "The original failure remains visible.\n\n"
            "**Human review required.** Check for sensitive changes including payments, authentication "
            "and permissions. Never deploy a sensitive change without a human approval.\n\n"
            "Inspect the change and mark it ready for review. Confirm Codex reviewed the latest "
            "commit, resolve every conversation and wait for all required checks before merging.")

    def current_main():
        require(api("git/ref/heads/main")["object"]["sha"] == base,
                "main changed. Check the latest commit and start a new run.")

    # Read the base tree from the fresh checkout. No patch paths, Git commands
    # or branch names come from the proposal. Never update an existing ref.
    head, tree = subprocess.check_output(["git", "rev-parse", "HEAD", "HEAD^{tree}"],
                                         cwd=repair["ROOT"], text=True).split()
    require(head == base, "The checkout does not match this run.")
    current_main()
    entry = {"path": relative, "mode": "100644", "type": "blob", "content": source}
    proposed = api("git/trees", {"base_tree": tree, "tree": [entry]})["sha"]
    commit = api("git/commits", {"message": title, "tree": proposed, "parents": [base]})["sha"]
    current_main()
    api("git/refs", {"ref": "refs/heads/" + branch, "sha": commit})
    current_main()
    require(api("git/ref/heads/" + branch)["object"]["sha"] == commit,
            "The review branch changed. Inspect the branch before continuing.")
    try:
        pr = api("pulls", {"title": title, "body": body, "base": "main",
                           "head": branch, "draft": True})
    except (SystemExit, subprocess.TimeoutExpired):
        summary(f"Check for an existing PR or [open a draft manually]({URL}/compare/main...{branch}?expand=1) "
                f"after confirming the head is {commit}.")
        raise
    summary(f"[Draft PR #{pr['number']}]({URL}/pull/{pr['number']}) awaits review. "
            "Check the diff and approve pending CI runs if prompted. Nothing was merged.")


if __name__ == "__main__":
    main()
