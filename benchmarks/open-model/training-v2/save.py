"""Open an owner-requested draft containing only new, verified training rows."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).absolute().parent
ROOT = HERE.parents[2]
GENERATED = Path("benchmarks/open-model/training-v2/generated")
REPO = "blastoinc/blasto"
URL = f"https://github.com/{REPO}"
OWNER_ID = "2765230"
sys.path.insert(0, str(HERE))


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def sha(value):
    require(isinstance(value, str) and re.fullmatch("[0-9a-f]{40}", value), "Invalid Git SHA.")
    return value


def metadata():
    expected = {
        "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "workflow_dispatch",
        "GITHUB_REPOSITORY": REPO, "GITHUB_REPOSITORY_ID": "1502668050",
        "GITHUB_REPOSITORY_OWNER_ID": "372207722", "GITHUB_ACTOR_ID": OWNER_ID,
        "GITHUB_ACTOR": "blasto333", "GITHUB_TRIGGERING_ACTOR": "blasto333",
        "GITHUB_REF": "refs/heads/main",
        "GITHUB_WORKFLOW_REF": f"{REPO}/.github/workflows/training.yml@refs/heads/main",
    }
    env = os.environ
    require(all(env.get(k) == v for k, v in expected.items()) and env.get("GH_TOKEN"),
            "Expected the owner's manual training workflow on main.")
    run, attempt = env.get("GITHUB_RUN_ID", ""), env.get("GITHUB_RUN_ATTEMPT", "")
    require(all(re.fullmatch("[1-9][0-9]*", n) for n in (run, attempt)), "Invalid run metadata.")
    return sha(env.get("GITHUB_SHA")), run, attempt


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True, timeout=30,
                                   env={"PATH": os.environ.get("PATH", os.defpath)})


def changes(encoded):
    # Inspect the committed tree as well as the checkout. A missing working
    # file is no proof that adding its path to the base tree is safe.
    listing = git("ls-tree", "-rtz", "HEAD", "--", GENERATED.parent.as_posix())
    modes = {}
    for item in listing.split("\0"):
        if item:
            info, path = item.split("\t", 1)
            modes[path] = info.split()[0]
    parent = Path()
    for part in GENERATED.parts:
        parent /= part
        local = ROOT / parent
        mode = modes.get(parent.as_posix())
        require(not local.is_symlink() and (local.is_dir() or (parent == GENERATED and not local.exists()))
                and (mode == "040000" or (parent == GENERATED and mode is None)),
                "Expected real training directories.")
    require(not any(p.is_symlink() for p in (ROOT / GENERATED).glob("*.json")),
            "Unexpected link in the generated data.")

    from verify_teacher import LESSONS, validate_verified

    try:
        rows = validate_verified(encoded)
    except (ValueError, RecursionError):
        raise SystemExit("Invalid verified training batch.") from None
    require(isinstance(rows, list) and rows, "No verified training programs.")
    entries = []
    seen = set()
    for row in rows:
        key = row.get("id") if isinstance(row, dict) else None
        require(isinstance(key, str) and re.fullmatch("train_[a-z0-9_]+", key)
                and key in LESSONS and key not in seen, "Invalid or repeated lesson ID.")
        seen.add(key)
        path = GENERATED / (key + ".json")
        require(path.as_posix() not in modes and not os.path.lexists(ROOT / path),
                "This training file already exists.")
        entries.append(dict(path=path.as_posix(), mode="100644", type="blob",
                            content=json.dumps([row], ensure_ascii=False, indent=2) + "\n"))
    return entries


def api(endpoint, data=None):
    command = ["gh", "api", "--hostname", "github.com", f"repos/{REPO}/{endpoint}"]
    if data is not None:
        command += ["--method", "POST", "--input", "-"]
    try:
        result = subprocess.run(command, input="" if data is None else json.dumps(data),
                                capture_output=True, text=True, timeout=30, check=True)
        return json.loads(result.stdout)
    except (OSError, subprocess.SubprocessError, ValueError):
        raise SystemExit(f"GitHub request failed for {endpoint}.") from None


def main():
    base, run, attempt = metadata()
    head, tree = git("rev-parse", "HEAD", "HEAD^{tree}").split()
    require(head == base, "The checkout does not match this run.")
    tree = sha(tree)
    entries = changes(os.environ.get("VERIFIED", ""))
    branch = f"blasto-training/{run}-{attempt}"
    title = f"Add {len(entries)} verified Blasto training program{'s' if len(entries) != 1 else ''}"
    body = (f"[Training run]({URL}/actions/runs/{run}/attempts/{attempt}) checked "
            f"{len(entries)} programs against {base}. Each new file contains one writing example.\n\n"
            "Review each program, its task and expected answers before accepting it. "
            "Check for overlap with evaluation data. No model was trained or deployed.")

    def current_main():
        require(api("git/ref/heads/main")["object"]["sha"] == base,
                "main changed. Start a new run on the latest commit.")

    current_main()
    proposed = sha(api("git/trees", {"base_tree": tree, "tree": entries})["sha"])
    commit = sha(api("git/commits", {"message": title, "tree": proposed, "parents": [base]})["sha"])
    current_main()
    api("git/refs", {"ref": "refs/heads/" + branch, "sha": commit})
    current_main()
    require(api("git/ref/heads/" + branch)["object"]["sha"] == commit,
            "The review branch changed. Inspect it before continuing.")
    try:
        pr = api("pulls", {"title": title, "body": body, "base": "main",
                            "head": branch, "draft": True})
        require(isinstance(pr, dict) and pr.get("draft") is True
                and type(pr.get("number")) is int and pr["number"] > 0,
                "GitHub did not confirm the draft.")
    except SystemExit:
        print(f"Check for an existing PR or open a draft manually at {URL}/compare/main...{branch}?expand=1 "
              f"after confirming the head is {commit}.")
        raise
    print(f"Review the draft at {URL}/pull/{pr['number']}")


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    main()
