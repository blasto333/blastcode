"""Exercise the published commands without a model or a network connection."""
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from repair_cases import BUGS, cases


def run(*args, status=0):
    runner = Path(__file__).with_name("repairs.py")
    result = subprocess.run([sys.executable, runner, "--quick", *args],
                            stdout=subprocess.PIPE, timeout=180)
    assert result.returncode == status, result.returncode
    return json.loads(result.stdout)


def main():
    controls = run()
    assert controls["outcomes"] == {"verified": 5, "hidden_regression": 5}
    assert {r["category"] for r in controls["results"]} == set(BUGS)

    fixtures = {case["id"]: case for case in cases()}
    with TemporaryDirectory() as tmp:
        public = Path(tmp) / "public"
        replies = Path(tmp) / "saved"
        replies.mkdir()
        export = run("--export", public)
        assert export["suite_sha256"] == controls["suite_sha256"]
        assert len(list(public.iterdir())) == 5
        for index, row in enumerate(export["results"]):
            name = row["case"]
            folder = public / name
            assert "category" not in row
            assert {p.name for p in folder.iterdir()} == {"program.blasto", "request.json"}
            request = json.loads((folder / "request.json").read_bytes())
            case = fixtures[name]
            assert (folder / "program.blasto").read_bytes() == case["source"].encode()
            assert request["rev"][:16] == name
            for test in case["hidden"].splitlines():
                call = test.removeprefix("test(").split(" === ")[0]
                assert call not in case["source"] and call not in json.dumps(request)

            path = replies / (name + ".json")
            reply = {"id": request["id"], "rev": request["rev"], "replace": case["correct"]}
            if index == 1:
                continue
            if index == 2:
                path.write_text("invalid JSON")
                continue
            if index == 3:
                reply["rev"] = "0" * 64
            if index == 4:
                reply["replace"] = case["overfit"]
            path.write_text(json.dumps(reply))

        saved = run("--replies", replies, status=1)
        assert saved["suite_sha256"] == controls["suite_sha256"]
        assert saved["outcomes"] == {"verified": 1, "missing": 1, "reply": 1,
                                     "stale": 1, "hidden_regression": 1}
    print("Five repair checks, public requests and saved reply outcomes passed.")


if __name__ == "__main__":
    main()
