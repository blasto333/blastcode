"""Small REST client for Blasto tooling. Lists return all pages of native records.

Use VCSProvider(repo_url, provider=None, token=None). Tokens are bearer tokens.
ORIGIN_API_URL overrides the complete Origin API base, including /v1/origin.
No operation schedules a merge. Only merge() writes to a merge endpoint.
"""
from http.client import HTTPSConnection
import json
import os
import re
from urllib.parse import quote, urlencode, urlsplit


REPOS = {name: f"blastoinc/{name}" for name in ("core", "vibe", "bots", "blasto")}
BASES = {
    "github": "https://api.github.com",
    "bitbucket": "https://api.bitbucket.org/2.0",
    "origin": "https://api.cursor.com/v1/origin",
}
VERSIONS = {"github": "2022-11-28", "bitbucket": "2.0", "origin": "v1"}
STRATEGIES = {"merge": "merge_commit", "squash": "squash", "rebase": "rebase_fast_forward"}


def _origin_url():
    return os.getenv("ORIGIN_API_URL") or BASES["origin"]


def _parse(repo):
    # Accept owner/name, HTTPS, ssh:// and scp-style Git remotes.
    repo = re.sub(r"^git@([^:]+):", r"ssh://git@\1/", repo)
    url = urlsplit(repo)
    slug = url.path.strip("/").removesuffix(".git")
    if not re.fullmatch(r"[\w-][\w.-]*/[\w-][\w.-]*", slug, re.ASCII):
        raise ValueError("Expected owner/repository")
    return url.hostname, slug


def detect_provider(repo, provider=None):
    return _provider(_parse(repo)[0], provider)


def _provider(host, provider):
    if provider is None:
        hosts = {"github.com": "github", "bitbucket.org": "bitbucket",
                 "origin.cursor.com": "origin", "origin.grok.com": "origin"}
        if host is None:
            return "github"
        provider = hosts.get(host)
        if not provider and host == urlsplit(_origin_url()).hostname:
            provider = "origin"
    if provider not in BASES:
        raise ValueError("Expected github, bitbucket or origin")
    return provider


def _segment(value):
    if not value or str(value) in (".", ".."):
        raise ValueError("Missing or invalid identifier")
    return quote(str(value), safe="")


class VCSProvider:
    def __init__(self, repo=REPOS["blasto"], provider=None, token=None):
        host, self.repo = _parse(repo)
        self.provider = _provider(host, provider)
        self.api_version = VERSIONS[self.provider]
        self.bb = self.provider == "bitbucket"
        self.origin = self.provider == "origin"
        base = _origin_url() if self.origin else BASES[self.provider]
        url = urlsplit(base)
        if url.scheme != "https" or not url.hostname or url.username or url.query or url.fragment:
            raise ValueError("Expected an HTTPS API base")
        self.host = url.netloc
        collection = "repositories" if self.bb else "repos"
        self.root = f"{url.path.rstrip('/')}/{collection}/{self.repo}"
        self.pulls = "/pullrequests" if self.bb else "/pulls"
        self.headers = {"Accept": "application/json", "User-Agent": "blastoinc/blasto"}
        if self.provider == "github":
            self.headers["X-GitHub-Api-Version"] = self.api_version
        if token:
            self.headers["Authorization"] = f"Bearer {token}"

    @property
    def capabilities(self):
        return dict(pull_requests=True, reviews=True, comments=True,
                    list_runs=True, trigger_run="rerequest" if self.origin else "dispatch",
                    cancel_run=not self.origin, mergeability="partial" if self.bb else "native",
                    merge_methods=("merge", "squash") if self.origin else tuple(STRATEGIES))

    def _request(self, path, method="GET", data=None):
        # Never forward credentials to redirects or pagination hosts.
        conn = HTTPSConnection(self.host, timeout=30)
        headers = self.headers.copy()
        body = None
        if data is not None:
            headers["Content-Type"] = "application/json"
            body = json.dumps(data)
        try:
            conn.request(method, self.root + path, body, headers)
            response = conn.getresponse()
            if not 200 <= response.status < 300:
                raise RuntimeError(f"{self.provider} {method} failed (HTTP {response.status})")
            raw = response.read()
            return (json.loads(raw) if raw else None), response.getheader("Link", "")
        finally:
            conn.close()

    def _write(self, path, data=None, method="POST"):
        return self._request(path, method, data)[0]

    def _list(self, path, key=None):
        items = []
        query = ""
        seen = set()
        while query not in seen:
            seen.add(query)
            page, links = self._request(path + query)
            if self.origin:
                items.extend(page.get(key, []))
                cursor = page.get("nextPageToken")
                if not cursor:
                    return items
                query = "?" + urlencode({"pageToken": cursor})
                continue
            if self.bb:
                items.extend(page["values"])
                link = page.get("next")
            else:
                items.extend(page[key] if key else page)
                match = re.search(r'<([^>]+)>;\s*rel="next"', links)
                link = match.group(1) if match else None
            if not link:
                return items
            query = "?" + urlsplit(link).query
        raise RuntimeError("Repeated pagination cursor")

    def _pr(self, number):
        return f"{self.pulls}/{_segment(number)}"

    def list_prs(self):
        return self._list(self.pulls, "pullRequests" if self.origin else None)

    def get_pr(self, number):
        return self._request(self._pr(number))[0]

    def create_pr(self, title, head, base="main", body=""):
        data = dict(title=title, head=head, base=base, body=body)
        if self.bb:
            data = dict(title=title, description=body, source={"branch": {"name": head}},
                        destination={"branch": {"name": base}})
        return self._write(self.pulls, data)

    def list_reviews(self, number):
        if self.bb:
            return [a for a in self._list(self._pr(number) + "/activity")
                    if "approval" in a or "changes_requested" in a]
        return self._list(self._pr(number) + "/reviews", "reviews" if self.origin else None)

    def create_review(self, number, event, body=""):
        event = event.lower()
        if event not in ("approve", "request_changes", "comment"):
            raise ValueError("Unknown review event")
        path = self._pr(number)
        if self.bb:
            if body or event == "comment":
                comment = self.create_comment(number, body)
                if event == "comment":
                    return comment
            return self._write(path + "/" + event.replace("_", "-"))
        data = {"verdict": event} if self.origin else {"event": event.upper()}
        if body:
            data["body"] = body
        return self._write(path + "/reviews", data)

    def _comments(self, number):
        path = f"/issues/{_segment(number)}" if self.provider == "github" else self._pr(number)
        return path + "/comments"

    def list_comments(self, number):
        return self._list(self._comments(number), "comments" if self.origin else None)

    def create_comment(self, number, body):
        data = {"content": {"raw": body}} if self.bb else {"body": body}
        return self._write(self._comments(number), data)

    def list_runs(self, sha=None):
        if self.origin:
            return self._list(f"/commits/{_segment(sha)}/check-runs", "checkRuns")
        if sha is not None:
            raise ValueError("Commit selection is only supported on Origin")
        if self.bb:
            return self._list("/pipelines")
        return self._list("/actions/runs", "workflow_runs")

    def trigger_run(self, workflow, ref=None):
        """Origin takes an existing check ID. Bitbucket takes a custom pipeline name."""
        if self.origin:
            if ref is not None:
                raise ValueError("Origin reruns the original check on its own commit")
            return self._write(f"/check-runs/{_segment(workflow)}/rerequest")
        if ref is None:
            ref = "main"
        if self.bb:
            target = dict(type="pipeline_ref_target", ref_type="branch", ref_name=ref,
                          selector=dict(type="custom", pattern=workflow))
            return self._write("/pipelines", {"target": target})
        return self._write(f"/actions/workflows/{_segment(workflow)}/dispatches", {"ref": ref})

    def cancel_run(self, run_id):
        if self.origin:
            raise NotImplementedError("Cancel a run on its Origin CI page")
        run = _segment(run_id)
        return self._write(f"/pipelines/{run}/stopPipeline" if self.bb
                           else f"/actions/runs/{run}/cancel")

    def mergeability(self, number):
        if self.origin:
            return self._request(self._pr(number) + "/mergeability")[0]
        pr = self.get_pr(number)
        if self.bb:
            # Open alone cannot establish that merge checks passed.
            blocked = pr["state"] != "OPEN" or pr.get("draft")
            return {"mergeable": False if blocked else None, "state": pr["state"]}
        return {"mergeable": pr.get("mergeable"), "state": pr.get("mergeable_state")}

    def merge(self, number, method):
        """Explicit merge only. Origin may merge the entire stack through this PR."""
        if method not in self.capabilities["merge_methods"]:
            raise ValueError(f"Unsupported {self.provider} merge method")
        path = self._pr(number) + "/merge"
        if self.bb:
            return self._write(path, {"merge_strategy": STRATEGIES[method]})
        if self.origin:
            return self._write(path, {"mergeMethod": method})
        return self._write(path, {"merge_method": method}, "PUT")
