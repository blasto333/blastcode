"""Exercise setup without a real key, network, or GitHub writes."""
from contextlib import redirect_stdout
import importlib.util
from io import StringIO
import json
from pathlib import Path
import subprocess
from types import SimpleNamespace
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("settings", Path(__file__).with_name("Blasto-Models.py"))
settings = importlib.util.module_from_spec(spec)
spec.loader.exec_module(settings)

repo = settings.BASE
env = settings.PATH
secret = "private-fixture-value"
variables = set()
secrets = set()
review = dict(type="required_reviewers", prevent_self_review=False,
              reviewers=[{"type": "User", "reviewer": {"id": settings.OWNER}}])
state = {"name": settings.ENV, "protection_rules": [review], "can_admins_bypass": False,
         "deployment_branch_policy": dict(protected_branches=False, custom_branch_policies=True)}
created = []
rules = []


def mock_gh(args, **options):
    assert secret not in str(args)
    assert options["env"]["GH_HOST"] == "github.com"
    assert "GH_DEBUG" not in options["env"]
    assert args[0] == "gh"
    data = options["input"]
    if args[1] != "api":
        kind, operation, name = args[1:4]
        assert operation == "set" and kind in ("secret", "variable")
        assert args[4:] == ["--repo", settings.REPO, "--env", settings.ENV]
        if kind == "secret":
            assert data == secret and name.endswith("_API_KEY") and name not in secrets
            secrets.add(name)
        else:
            expected = {"OPENAI_MODEL": "gpt-6-luna", "ANTHROPIC_MODEL": "claude-haiku-5-5",
                        "GEMINI_MODEL": "gemini-3.5-flash-lite"}
            assert data == expected[name] and name not in variables
            variables.add(name)
        return SimpleNamespace(stdout="", returncode=0)
    assert not data or secret not in data
    if "--paginate" in args:
        field = args[args.index("--paginate") + 1]
        assert field in [env + "/secrets", env + "/variables"]
        return SimpleNamespace(stdout="\n".join(secrets if field.endswith("secrets") else variables), returncode=0)
    method = args[args.index("--method") + 1]
    path = args[args.index("--method") + 2]
    if method == "GET":
        result = {"user": {"id": settings.OWNER}, repo: {"owner": {"id": settings.REPO_OWNER},
            "id": 1502668050, "permissions": {"admin": True}, "default_branch": "main",
            "full_name": settings.REPO},
            repo + "/environments?per_page=100": {"environments": created, "total_count": len(created)},
            env: state, env + "/deployment-branch-policies?per_page=100": {
                "branch_policies": rules, "total_count": len(rules)}}[path]
    elif method == "PUT" and path == env:
        assert not created
        payload = json.loads(data)
        assert payload["reviewers"] == [{"type": "User", "id": settings.OWNER}]
        assert payload["deployment_branch_policy"] == state["deployment_branch_policy"]
        created.append(state)
        result = state
    elif method == "POST" and path == env + "/deployment-branch-policies":
        rules.append(json.loads(data))
        result = rules[0]
    else:
        raise AssertionError("unexpected GitHub operation")
    return SimpleNamespace(stdout=json.dumps(result), returncode=0)


def exercise(answers, check=False):
    output = StringIO()
    argv = ["Blasto-Models.py"] + (["--check"] if check else [])
    with redirect_stdout(output), patch("sys.stdin.isatty", return_value=True), \
            patch("sys.stderr.isatty", return_value=True), patch("sys.argv", argv), \
            patch("builtins.input", side_effect=answers), patch("getpass.getpass", return_value=secret), \
            patch("shutil.which", return_value="/usr/bin/gh"), patch.object(subprocess, "run", mock_gh):
        settings.main()
    assert secret not in output.getvalue()
    return output.getvalue()


assert "No blasto-models" in exercise([], check=True)
exercise(["yes", "yes", "", "yes", "", "yes", ""])
assert len(secrets) == 3 and len(variables) == 3
exercise(["yes", "no", "no"] * 3)
assert "missing" not in exercise([], check=True)
rules.append({"name": "*", "type": "tag"})
try:
    exercise([])
except SystemExit as error:
    assert "No keys were sent" in str(error)
else:
    raise AssertionError("accepted a tag wildcard")
for value in ["sk-synthetic", "AIza-fake", "ghp_fixture", "github_pat_fixture", "test\nnext"]:
    assert not settings.valid_model(value)
print("Mock setup checks passed, including owner review, main branch, three keys, existing settings and unsafe rules.")
