"""Check the Azure variable migration against a fake GitHub API only."""
from contextlib import redirect_stdout
import importlib.util
from io import StringIO
import json
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("move", Path(__file__).with_name("Blasto-Move-Azure.py"))
move = importlib.util.module_from_spec(spec)
spec.loader.exec_module(move)
values = {name: "private-fixture-" + str(i) for i, name in enumerate(move.NAMES)}
unrelated = {"OPENAI_MODEL": "untouched", "AZURE_OTHER": "untouched"}
repo = {**values, **unrelated}
target = {}
changes = []
policy = [{"name": "main", "type": "branch"}]
metadata = {
    "user": {"id": move.OWNER},
    move.BASE: {"id": 1502668050, "owner": {"id": move.REPO_OWNER}, "full_name": move.REPO,
                "permissions": {"admin": True}},
    move.DEST: {"id": 10, "name": move.ENV, "can_admins_bypass": True,
                "protection_rules": [{"type": "required_reviewers", "reviewers": [
                    {"type": "User", "reviewer": {"id": move.OWNER}}]}],
                "deployment_branch_policy": {"custom_branch_policies": True, "protected_branches": False}},
    move.DEST + "/deployment-branch-policies": {"total_count": 1, "branch_policies": policy},
}


def fake(args, **kwargs):
    assert args[:5] == ["gh", "api", "--hostname", "github.com", "--method"]
    method, path = args[5:7]
    assert "private-fixture" not in str(args) and "GH_DEBUG" not in kwargs["env"]
    assert "secrets" not in path
    response = {}
    if method == "GET":
        key = path.partition("?")[0]
        if key in (move.SOURCE, move.TARGET):
            settings = repo if key == move.SOURCE else target
            response = {"total_count": len(settings), "variables": [
                {"name": k, "value": v} for k, v in settings.items()]}
        else:
            response = metadata[key]
    elif method == "POST":
        body = json.loads(kwargs["input"])
        name = body["name"]
        assert path == move.TARGET and name in values and name not in target
        target[name] = body["value"]
        changes.append(method)
    else:
        name = path.split("/")[-1]
        assert method == "DELETE" and path == move.SOURCE + "/" + name
        assert name in values and repo[name] == target[name] and target == values
        del repo[name]
        changes.append(method)
    return SimpleNamespace(returncode=0, stdout=json.dumps(response) if response else "")


def exercise(apply=True, prompt=lambda _: "DELETE", error=None):
    output = StringIO()
    with redirect_stdout(output), patch.object(move.subprocess, "run", fake), \
            patch("builtins.input", side_effect=prompt):
        try:
            move.migrate(apply)
        except SystemExit as exc:
            assert error and error in str(exc), exc
        else:
            assert not error, error
    assert "private-fixture" not in output.getvalue()


exercise(False)
saved_rules = metadata[move.DEST]["protection_rules"]
metadata[move.DEST]["protection_rules"] = []
exercise(False)
metadata[move.DEST]["protection_rules"] = [{"type": "required_reviewers", "reviewers": [
    {"type": "User", "reviewer": {"id": 1}}]}]
exercise(error="required reviewers")
metadata[move.DEST]["protection_rules"] = saved_rules
policy[0]["name"] = "*"
exercise(error="deployment restrictions")
policy[0]["name"] = "main"
conflict = move.NAMES[1]
target[conflict] = "different"
exercise(error="Different values")
target.clear()
assert not changes
exercise(prompt=lambda _: "")
assert changes == ["POST"] * 6 and repo == {**values, **unrelated}


def change_settings(_):
    target[conflict] = "changed"
    return "DELETE"


exercise(prompt=change_settings, error="Settings changed")
assert repo == {**values, **unrelated}
target.update(values)
exercise()
exercise()
assert changes == ["POST"] * 6 + ["DELETE"] * 6
assert repo == unrelated and target == values
print("Verified preview, protections, conflicts, interrupted copy, concurrent change, removal and reruns.")
