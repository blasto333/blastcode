"""Offline REST contract checks. Run directly or from this directory with unittest."""
import importlib.util
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch


spec = importlib.util.spec_from_file_location("vcs", Path(__file__).with_name("vcs_provider.py"))
vcs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(vcs)


class ProviderTest(unittest.TestCase):
    def setUp(self):
        env = patch.dict(os.environ, ORIGIN_API_URL="https://origin.example/v1/origin")
        env.start()
        self.addCleanup(env.stop)
        http = patch.object(vcs, "HTTPSConnection", autospec=True)
        self.host = http.start()
        self.addCleanup(http.stop)
        self.conn = self.host.return_value
        self.response = self.conn.getresponse.return_value
        self.response.status = 200
        self.response.getheader.return_value = ""
        self.response.read.return_value = b"{}"
        self.github = vcs.VCSProvider(token="fixture")
        self.bb = vcs.VCSProvider("git@bitbucket.org:blastoinc/blasto.git")
        self.origin = vcs.VCSProvider("https://origin.example/blastoinc/blasto")

    def sent(self, method, path, data=None):
        verb, url, body, headers = self.conn.request.call_args.args
        self.assertEqual((verb, url, json.loads(body) if body else None), (method, path, data))
        return headers

    def test_detection(self):
        for repo in vcs.REPOS.values():
            self.assertEqual(vcs.detect_provider(repo), "github")
            self.assertEqual(vcs.detect_provider("ssh://git@origin.cursor.com/" + repo), "origin")
            self.assertEqual(vcs.detect_provider("https://github.com/" + repo, "bitbucket"),
                             "bitbucket")
        for repo in ("https://github.com.example/a/b", "a/..", "a/b/c"):
            with self.assertRaises(ValueError):
                vcs.VCSProvider(repo)
        with patch.dict(os.environ, ORIGIN_API_URL="http://example.org"):
            with self.assertRaises(ValueError):
                vcs.VCSProvider(provider="origin")
        self.host.assert_not_called()

    def test_create_pr(self):
        data = dict(title="Example", head="feature", base="main", body="Notes")
        for client, host, path in [
            (self.github, "api.github.com", "/repos/blastoinc/blasto/pulls"),
            (self.origin, "origin.example", "/v1/origin/repos/blastoinc/blasto/pulls"),
        ]:
            client.create_pr(**data)
            self.host.assert_called_with(host, timeout=30)
            headers = self.sent("POST", path, data)
            if client is self.github:
                self.assertEqual(headers["Authorization"], "Bearer fixture")
                self.assertEqual(headers["X-GitHub-Api-Version"], client.api_version)
            else:
                self.assertNotIn("Authorization", headers)
        self.bb.create_pr(**data)
        self.host.assert_called_with("api.bitbucket.org", timeout=30)
        self.sent("POST", "/2.0/repositories/blastoinc/blasto/pullrequests", {
            "title": "Example", "description": "Notes", "source": {"branch": {"name": "feature"}},
            "destination": {"branch": {"name": "main"}},
        })

    def test_pagination(self):
        self.response.getheader.side_effect = ['<https://api.github.com/repositories/1/pulls?page=2>; rel="next"', ""]
        self.response.read.side_effect = [b'[1]', b'[2]']
        self.assertEqual(self.github.list_prs(), [1, 2])
        self.sent("GET", "/repos/blastoinc/blasto/pulls?page=2")
        self.response.getheader.side_effect = None
        self.response.read.side_effect = [b'{"values":[1],"next":"https://other.example/?page=2"}',
                                          b'{"values":[2]}']
        self.assertEqual(self.bb.list_prs(), [1, 2])
        self.host.assert_called_with("api.bitbucket.org", timeout=30)
        self.response.read.side_effect = [b'{"pullRequests":[1],"nextPageToken":"a+b"}',
                                          b'{"pullRequests":[2]}']
        self.assertEqual(self.origin.list_prs(), [1, 2])
        self.sent("GET", "/v1/origin/repos/blastoinc/blasto/pulls?pageToken=a%2Bb")

    def test_reviews_and_comments(self):
        for client, path, decision, comment_path, comment in [
            (self.github, "/repos/blastoinc/blasto/pulls/7", {"event": "APPROVE"},
             "/repos/blastoinc/blasto/issues/7/comments", {"body": "ok"}),
            (self.bb, "/2.0/repositories/blastoinc/blasto/pullrequests/7", None,
             "/2.0/repositories/blastoinc/blasto/pullrequests/7/comments", {"content": {"raw": "ok"}}),
            (self.origin, "/v1/origin/repos/blastoinc/blasto/pulls/7", {"verdict": "approve"},
             "/v1/origin/repos/blastoinc/blasto/pulls/7/comments", {"body": "ok"}),
        ]:
            client.create_review(7, "approve")
            self.sent("POST", path + ("/approve" if client is self.bb else "/reviews"), decision)
            client.create_comment(7, "ok")
            self.sent("POST", comment_path, comment)
            self.response.read.return_value = {
                self.bb: b'{"values":[{"approval":{}},{"comment":{}}]}',
                self.github: b'[{"approval":{}}]',
                self.origin: b'{"reviews":[{"approval":{}}],"comments":[1]}',
            }[client]
            self.assertEqual(client.list_reviews(7), [{"approval": {}}])
            self.assertTrue(client.list_comments(7))
            self.sent("GET", comment_path)
        self.bb.create_review(7, "request_changes")
        self.sent("POST", "/2.0/repositories/blastoinc/blasto/pullrequests/7/request-changes")

    def test_runs(self):
        sha = "a" * 40
        self.response.read.side_effect = [b'{"workflow_runs":[1]}', b'{"values":[2]}',
                                          b'{"checkRuns":[3]}']
        self.assertEqual(self.github.list_runs(), [1])
        self.assertEqual(self.bb.list_runs(), [2])
        self.assertEqual(self.origin.list_runs(sha), [3])
        self.sent("GET", f"/v1/origin/repos/blastoinc/blasto/commits/{sha}/check-runs")
        self.response.read.side_effect = None
        self.response.read.return_value = b""
        self.assertIsNone(self.github.trigger_run("build.yml"))
        self.sent("POST", "/repos/blastoinc/blasto/actions/workflows/build.yml/dispatches", {"ref": "main"})
        self.github.cancel_run(3)
        self.sent("POST", "/repos/blastoinc/blasto/actions/runs/3/cancel")
        self.bb.trigger_run("build")
        self.sent("POST", "/2.0/repositories/blastoinc/blasto/pipelines", {
            "target": {"type": "pipeline_ref_target", "ref_name": "main", "ref_type": "branch",
                       "selector": {"type": "custom", "pattern": "build"}}})
        self.bb.cancel_run("{abc}")
        self.sent("POST", "/2.0/repositories/blastoinc/blasto/pipelines/%7Babc%7D/stopPipeline")
        self.origin.trigger_run("check1")
        self.sent("POST", "/v1/origin/repos/blastoinc/blasto/check-runs/check1/rerequest")

    def test_inspection_only_reads(self):
        self.response.read.side_effect = [b'{"mergeable":null}', b'{"state":"OPEN"}',
                                          b'{"verdict":"blocked"}']
        self.assertIsNone(self.github.mergeability(1)["mergeable"])
        self.assertIsNone(self.bb.mergeability(1)["mergeable"])
        self.assertEqual(self.origin.mergeability(1)["verdict"], "blocked")
        self.sent("GET", "/v1/origin/repos/blastoinc/blasto/pulls/1/mergeability")
        self.assertEqual([c.args[0] for c in self.conn.request.call_args_list], ["GET"] * 3)

    def test_explicit_merge(self):
        self.github.merge(7, "merge")
        self.sent("PUT", "/repos/blastoinc/blasto/pulls/7/merge", {"merge_method": "merge"})
        self.bb.merge(7, "rebase")
        self.sent("POST", "/2.0/repositories/blastoinc/blasto/pullrequests/7/merge",
                  {"merge_strategy": "rebase_fast_forward"})
        self.origin.merge(7, "squash")
        self.sent("POST", "/v1/origin/repos/blastoinc/blasto/pulls/7/merge", {"mergeMethod": "squash"})

    def test_unsupported_operations_never_write(self):
        with self.assertRaises(ValueError):
            self.origin.merge(1, "rebase")
        with self.assertRaises(NotImplementedError):
            self.origin.cancel_run(1)
        with self.assertRaises(ValueError):
            self.github.merge(1, "auto")
        self.host.assert_not_called()

    def test_http_error(self):
        self.response.status = 403
        with self.assertRaisesRegex(RuntimeError, "HTTP 403"):
            self.github.get_pr(1)
        self.conn.close.assert_called_once()


if __name__ == "__main__":
    unittest.main()
