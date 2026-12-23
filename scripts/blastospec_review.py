#!/usr/bin/env python3
"""Daily BlastoSpec review for a Core scheduled task.

Runs the BlastoSpec coverage check. When the specs drift from the code and
scheduled_review is not off, it opens a pull request with the drift report.
It never merges. Works on GitHub, Bitbucket and Origin through their APIs.

Usage: python3 scripts/blastospec_review.py [--root DIR] [--repo owner/name] [--provider github|bitbucket|origin] [--dry-run]

Tokens come from the environment: GITHUB_TOKEN, BITBUCKET_TOKEN or ORIGIN_TOKEN.
Without a token it prints the report and opens nothing.
"""
import argparse
import base64
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

BRANCH = "blastospec/daily-review"
REPORT = "docs/blastospec-drift.md"


def git(root, *args, check=True):
    result = subprocess.run(["git", *args], cwd=root, text=True, capture_output=True)
    if check and result.returncode:
        raise SystemExit(f"git {args[0]} failed: {result.stderr.strip()}")
    return result.stdout.strip()


def api(provider, repo, token, method, path, body=None):
    bases = {
        "github": "https://api.github.com/repos/",
        "bitbucket": "https://api.bitbucket.org/2.0/repositories/",
        "origin": os.environ.get("ORIGIN_API_URL", "https://api.cursor.com/v1/origin").rstrip("/") + "/repos/",
    }
    headers = {"Accept": "application/json", "Content-Type": "application/json"}
    if provider == "bitbucket":
        headers["Authorization"] = "Bearer " + token
    else:
        headers["Authorization"] = "Bearer " + token
    if provider == "github":
        headers["Accept"] = "application/vnd.github+json"
    request = urllib.request.Request(bases[provider] + repo + path, method=method, headers=headers,
                                     data=json.dumps(body).encode() if body is not None else None)
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            text = response.read().decode()
            return json.loads(text) if text else {}
    except urllib.error.HTTPError as error:
        raise SystemExit(f"{provider} {method} {path} failed: {error.code}")


def open_pulls(provider, repo, token):
    if provider == "bitbucket":
        data = api(provider, repo, token, "GET", "/pullrequests?state=OPEN")
        return [p for p in data.get("values", []) if p.get("source", {}).get("branch", {}).get("name") == BRANCH]
    data = api(provider, repo, token, "GET", "/pulls?state=open")
    items = data.get("pullRequests", data) if isinstance(data, dict) else data
    return [p for p in items if (p.get("head", {}) or {}).get("ref", p.get("sourceBranch", "")) == BRANCH]


def create_pull(provider, repo, token, base, body):
    title = "Update BlastoSpec drift report"
    if provider == "bitbucket":
        return api(provider, repo, token, "POST", "/pullrequests", {"title": title, "description": body,
                   "source": {"branch": {"name": BRANCH}}, "destination": {"branch": {"name": base}}})
    return api(provider, repo, token, "POST", "/pulls", {"title": title, "head": BRANCH, "base": base, "body": body})


def detect(remote):
    from urllib.parse import urlsplit
    url = remote.replace(":", "/", 1) if remote.startswith("git@") else remote
    host = (urlsplit(url if "://" in url else "ssh://" + url).hostname or "").lower()
    if host == "bitbucket.org":
        return "bitbucket"
    if host in ("origin.cursor.com", "origin.grok.com"):
        return "origin"
    return "github"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=".")
    parser.add_argument("--repo", default=os.environ.get("BLASTOSPEC_REPO", ""))
    parser.add_argument("--provider", default="")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    here = Path(__file__).resolve().parent

    settings_file = root / "blastospec.enforcement.json"
    level = "warn"
    if settings_file.exists():
        level = json.loads(settings_file.read_text()).get("scheduled_review", "warn")
    level = os.environ.get("BLASTOSPEC_SCHEDULED_REVIEW", "").strip().lower() or level
    if level == "off":
        print("scheduled_review: off")
        return 0

    report = root / REPORT
    report.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([sys.executable, str(here / "blastospec_coverage.py"), "--root", str(root), "--report", str(report)])
    text = report.read_text()
    drift = "Drift:" in text or "does not point" in text or "No BlastoSpec" in text or "pull request template" in text
    if not drift:
        print("No BlastoSpec drift found.")
        report.unlink()
        return 0
    print(text)
    if args.dry_run:
        return 0

    remote = git(root, "remote", "get-url", "origin", check=False)
    provider = args.provider or detect(remote)
    token = os.environ.get({"github": "GITHUB_TOKEN", "bitbucket": "BITBUCKET_TOKEN", "origin": "ORIGIN_TOKEN"}[provider], "")
    repo = args.repo
    if not repo:
        tail = remote.rstrip("/").removesuffix(".git").replace(":", "/").split("/")
        repo = "/".join(tail[-2:]) if len(tail) >= 2 else ""
    if not token or not repo:
        print("Drift found. No token or repository given, so no pull request was opened.")
        return 0
    if open_pulls(provider, repo, token):
        print("A BlastoSpec review pull request is already open.")
        return 0

    base = git(root, "rev-parse", "--abbrev-ref", "origin/HEAD", check=False).replace("origin/", "") or "main"
    if git(root, "status", "--porcelain", "--", REPORT) == "":
        print("The drift report is unchanged.")
        return 0
    git(root, "checkout", "-B", BRANCH, "origin/" + base)
    git(root, "add", REPORT)
    git(root, "-c", "user.name=Blasto Core", "-c", "user.email=core@blasto.dev", "commit", "-m", "Report BlastoSpec drift")
    git(root, "push", "--force-with-lease", "origin", BRANCH)
    pull = create_pull(provider, repo, token, base, "Daily BlastoSpec review found drift between the code and the specs. See docs/blastospec-drift.md. Do not merge without review.")
    print("Opened", pull.get("html_url") or pull.get("links", {}).get("html", {}).get("href") or pull.get("url") or "pull request")
    return 0


if __name__ == "__main__":
    sys.exit(main())
