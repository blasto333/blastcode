"""One integer helper and a fixed driver, inside execute.py's disposable namespace."""
import ast
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def python_ok(source):
    # Exactly one def. Only local integer calculations and narrow numeric calls.
    tree = ast.parse(source)
    if len(tree.body) != 1 or not isinstance(tree.body[0], ast.FunctionDef):
        return False
    fn = tree.body[0]
    if fn.decorator_list or fn.args.defaults:
        return False
    nodes = (ast.arguments, ast.arg, ast.Return, ast.If, ast.IfExp, ast.Assign, ast.AnnAssign,
             ast.AugAssign, ast.For, ast.While, ast.Break, ast.Continue, ast.Pass,
             ast.Compare, ast.BoolOp, ast.BinOp, ast.UnaryOp, ast.Name, ast.Constant,
             ast.Load, ast.Store, ast.Add, ast.Sub, ast.Mult, ast.FloorDiv, ast.Div,
             ast.Mod, ast.Pow, ast.UAdd, ast.USub, ast.And, ast.Or, ast.Not,
             ast.Eq, ast.NotEq, ast.Lt, ast.LtE, ast.Gt, ast.GtE, ast.Call)
    allowed = {"int", "range", "max", "min", "abs", "sum"}
    names = allowed | {p.arg for p in fn.args.args}
    names.update(n.id for n in ast.walk(fn) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store))
    for n in ast.walk(fn):
        if n is fn:
            continue
        if not isinstance(n, nodes):
            return False
        if isinstance(n, ast.Name) and (n.id not in names or n.id.startswith("__")):
            return False
        if isinstance(n, ast.Constant) and type(n.value) not in (int, bool):
            return False
        if isinstance(n, ast.Call) and (not isinstance(n.func, ast.Name) or n.func.id not in allowed):
            return False
    return True


def braced_ok(body):
    # Numeric helpers only. No strings, attributes, macros, imports or added items.
    body = re.sub(r"//[^\r\n]*", "", body).rstrip()
    if ("/*" in body or not re.fullmatch(r"[A-Za-z0-9_ \t\r\n.,():;{}+*/%<>=!&|\-]+", body)
            or re.search(r"\b\w+\s*!(?!=)", body)):
        return False
    forbidden = {"unsafe", "fn", "main", "use", "extern", "crate", "mod", "impl", "trait",
                 "struct", "enum", "union", "static", "const", "type", "asm", "macro_rules",
                 "test", "print", "fail", "stdin", "include", "import", "pub", "async", "await"}
    calls = {"if", "while", "in", "return", "min", "max", "clamp", "abs", "abs_diff", "pow",
             "saturating_sub", "saturating_add", "saturating_mul", "u32", "checked_u32"}
    simple = re.sub(r"\b(?:std::cmp|u32)::(min|max)\b", r"\1", body)
    if ("::" in simple or forbidden.intersection(re.findall(r"\b\w+\b", simple))
            or set(re.findall(r"(\w+)\s*\(", simple)) - calls):
        return False
    depth = 1
    for i, ch in enumerate(body):
        depth += (ch == "{") - (ch == "}")
        if depth == 0:
            return i == len(body) - 1
    return False


def program(profile, header, source, inputs):
    if source.partition("\n")[0] != header or len(source.encode()) > 8192:
        raise ValueError("wrong header or excess source")
    name = re.match(r"(?:def|fn) ([a-z][a-z0-9_]*)\(", header)[1]
    if len(inputs) != 5 or any(type(n) is not int or not 0 <= n < 2**32 for args in inputs for n in args):
        raise ValueError("invalid driver inputs")
    calls = [name + "(" + ", ".join(map(str, args)) + ")" for args in inputs]
    if profile == "python":
        return source + "\n\n" + "".join(f"print({call})\n" for call in calls)
    lines = [f"print({call});" if profile == "blasto" else f'println!("{{}}", {call});'
             for call in calls]
    return source + "\n\nfn main() {\n" + "\n".join(lines) + "\n}\n"


def call(command, build=False):
    seconds = 20 if build else 3
    limits = ["prlimit", f"--as={(4096 if build else 1536) << 20}", f"--cpu={seconds}",
              f"--fsize={33554432 if build else 65536}", "--"]
    with tempfile.TemporaryFile() as out:
        try:
            proc = subprocess.run(limits + command, stdin=subprocess.DEVNULL, stdout=out,
                                  stderr=subprocess.DEVNULL, timeout=seconds + 1)
        except subprocess.TimeoutExpired:
            return 124, ""
        out.seek(0)
        raw = out.read(4097)
        if len(raw) > 4096:
            return 125, ""
        return proc.returncode, raw.decode(errors="replace")


def run(profile, header, source, inputs):
    if profile not in ("python", "blasto", "rust"):
        raise ValueError("unknown profile")
    try:
        ok = python_ok(source) if profile == "python" else braced_ok(source[len(header):])
    except (SyntaxError, ValueError, RecursionError):
        return {"reason": "syntax", "targets": {}}
    if not ok:
        return {"reason": "outside_subset", "targets": {}}
    text = program(profile, header, source, inputs)
    path = {"python": "sample.py", "rust": "sample.rs", "blasto": "sample.blasto"}[profile]
    Path(path).write_text(text, encoding="utf-8")
    py = ["python3", "-IBS"]
    if profile == "python":
        jobs = {"native": (py + ["-m", "py_compile", path], py + [path])}
    elif profile == "rust":
        jobs = {"native": (["rustc", "--edition=2021", "-C", "overflow-checks=yes", path,
                            "-o", "native"], ["./native"])}
    else:
        build = ["blasto", "build", path]
        jobs = {"native": (build + ["-o", "native"], ["./native"]),
                "wasi": (build + ["--target", "wasm32-wasip1", "-o", "program.wasm"],
                         ["node", "--no-warnings", "--disable-wasm-trap-handler",
                          "--max-old-space-size=128", "/wasi.mjs", "program.wasm"])}
    targets = {}
    for target, (build, execute) in jobs.items():
        built, _ = call(build, build=True)
        status, out = (None, "") if built else call(execute)
        targets[target] = dict(build_status=built, status=status, stdout=out)
    return {"reason": None, "targets": targets}


if __name__ == "__main__":
    if Path(__file__) != Path("/worker.py") or os.getcwd() != "/tmp" or "CI" in os.environ:
        raise SystemExit("use execute.py in an offline sandbox")
    print(json.dumps(run(**json.load(sys.stdin))))
