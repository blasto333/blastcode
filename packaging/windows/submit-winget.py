"""Check a public MSI release and submit one tested manifest set from the WinGet fork."""

import json
import os
from pathlib import Path
import re
import sys
import tomllib
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

UPSTREAM = "/repos/microsoft/winget-pkgs"
FORK = "/repos/blasto333/winget-pkgs"
PACKAGE = "Blasto333.Blasto"
PREFIX = "manifests/b/Blasto333/Blasto"


def api(path, body=None, *, optional=False):
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "blasto-winget-release"}
    token = os.environ.get("WINGET_TOKEN")
    read_token = os.environ.get("WINGET_READ_TOKEN") if body is None else None
    if auth := read_token or token:
        headers["Authorization"] = "Bearer " + auth
    data = None
    if body is not None:
        if not token:
            raise SystemExit("Set WINGET_TOKEN before submitting.")
        headers["Content-Type"] = "application/json"
        data = json.dumps(body).encode()
    request = Request("https://api.github.com" + path, data=data, headers=headers)
    try:
        with urlopen(request, timeout=30) as response:
            return json.load(response)
    except HTTPError as exc:
        if optional and exc.code == 404:
            return None
        raise SystemExit(f"GitHub returned HTTP {exc.code} for {path}. Check the fork and token permissions.") from None


def report(message):
    print(message)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as summary:
        print(message, file=summary)


def existing(version):
    if api(f"{UPSTREAM}/contents/{PREFIX}/{version}", optional=True):
        report(f"WinGet already contains {PACKAGE} {version}. Skipped.")
        return True
    query = urlencode({"q": f'repo:microsoft/winget-pkgs is:pr is:open "{PACKAGE}"', "per_page": 100})
    result = api("/search/issues?" + query)
    if result["incomplete_results"] or result["total_count"] > len(result["items"]):
        raise SystemExit("Incomplete WinGet duplicate check. Review pending pull requests.")
    pending = None
    for item in result["items"]:
        number = int(item["number"])
        files = api(f"{UPSTREAM}/pulls/{number}/files?per_page=100")
        if len(files) == 100:
            raise SystemExit("Review the large pending WinGet change before submitting.")
        url = f"https://github.com/microsoft/winget-pkgs/pull/{number}"
        if any(f["filename"].startswith(f"{PREFIX}/{version}/") for f in files):
            report(f"WinGet submission already open at {url}")
            return True
        if any(f["filename"].startswith(f"{PREFIX}/") for f in files):
            pending = url
    # Until Microsoft accepts the first version, every version is a new package.
    if pending and not api(f"{UPSTREAM}/contents/{PREFIX}", optional=True):
        message = (f"WinGet {PACKAGE} {version} deferred. The initial submission is still open at {pending}. "
                   f"After Microsoft resolves that PR, rerun only the winget channel for {version}.")
        report(message)
        print(f"::warning::{message}")
        return True
    return False


def check(version):
    release = api(f"/repos/blastoinc/blasto/releases/tags/v{version}", optional=True)
    expected = {"SHA256SUMS", f"Blasto-{version}-x64.msi"}
    if not release or release["draft"] or not expected <= {a["name"] for a in release["assets"]}:
        report(f"WinGet is waiting for the public v{version} MSI and SHA256SUMS.")
        if os.environ.get("PUBLISH") == "true":
            raise SystemExit("Publish the signed Windows release first.")
        return
    if not existing(version):
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            print("ready=true", file=output)


def submit(version):
    if not os.environ.get("WINGET_TOKEN"):
        report("WinGet submission needs the WINGET_TOKEN Actions secret.")
        raise SystemExit(1)
    if api("/user")["login"] != "blasto333" or api(FORK).get("parent", {}).get("full_name") != "microsoft/winget-pkgs":
        raise SystemExit("Expected the blasto333 account and its fork of microsoft/winget-pkgs.")
    if existing(version):
        return
    branch = f"blasto-{version}"
    if api(f"{FORK}/git/ref/heads/{branch}", optional=True):
        raise SystemExit("Review the existing submission branch. It will not be overwritten.")
    directory = Path("verified-manifests")
    files = sorted(directory.iterdir())
    names = {PACKAGE + suffix for suffix in [".yaml", ".installer.yaml", ".locale.en-US.yaml"]}
    if {p.name for p in files} != names or any(p.is_symlink() or not p.is_file() for p in files):
        raise SystemExit("Expected exactly three manifest files.")
    tree = []
    for file in files:
        content = file.read_text(encoding="utf-8")
        if not {f"PackageIdentifier: {PACKAGE}", f"PackageVersion: {version}"} <= set(content.splitlines()):
            raise SystemExit("Manifest package or version mismatch.")
        tree.append({"path": f"{PREFIX}/{version}/{file.name}", "mode": "100644", "type": "blob", "content": content})
    base = api(UPSTREAM)["default_branch"]
    parent = api(f"{UPSTREAM}/git/ref/heads/{base}")["object"]["sha"]
    base_tree = api(f"{UPSTREAM}/git/commits/{parent}")["tree"]["sha"]
    update = api(f"{UPSTREAM}/contents/{PREFIX}", optional=True)
    title = f"Update: {PACKAGE} to {version}" if update else f"New package: {PACKAGE} version {version}"
    tree_id = api(FORK + "/git/trees", {"base_tree": base_tree, "tree": tree})["sha"]
    author = {"name": "Blasto release automation", "email": "noreply@users.noreply.github.com"}
    commit = api(FORK + "/git/commits", {
        "message": title, "tree": tree_id, "parents": [parent], "author": author, "committer": author,
    })["sha"]
    api(FORK + "/git/refs", {"ref": "refs/heads/" + branch, "sha": commit})
    body = (f"Submit {PACKAGE} {version} for Windows x64.\n\n"
            f"Release: https://github.com/blastoinc/blasto/releases/tag/v{version}\n\n"
            "The Windows runner validated the manifests and installed the signed MSI with WinGet.")
    pr = api(UPSTREAM + "/pulls", {"title": title, "head": "blasto333:" + branch, "base": base, "body": body})
    report(f"Submitted for WinGet review at https://github.com/microsoft/winget-pkgs/pull/{int(pr['number'])}")


if __name__ == "__main__":
    requested = os.environ["VERSION_INPUT"]
    current = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", requested) or requested != current:
        raise SystemExit("Version must match Cargo.toml.")
    {"check": check, "submit": submit}[sys.argv[1]](requested)
