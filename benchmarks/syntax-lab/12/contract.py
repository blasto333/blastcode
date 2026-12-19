"""Structural checks for the 32 writing tasks. Also require both builds and all outputs."""
import re

from syntax import declarations, mask


def _headers(code, functions):
    """Compare tokens in each signature independently of marker and definition order."""
    headers = {}
    for f in functions:
        tokens = re.findall(r"\w+|\S", code[f.start:f.body_start])
        if tokens[0] == "pure":
            tokens.pop(0)
        if tokens[-2:] == ["!", "pure"]:
            del tokens[-2:]
        headers[f.name] = tokens
    return headers


def _body(code, fn):
    return code[fn.body_start + 1:fn.end - 1]


def _doc_tests(source, functions):
    # Match the contiguous /// block above a declaration as in frontend.rs.
    for fn in functions:
        lines = source[:fn.start].split("\n")
        if lines.pop().strip():
            continue
        for line in reversed(lines):
            line = line.lstrip()
            if not line.startswith("///") or line.startswith("////"):
                break
            if line.startswith("/// test "):
                return True
    return False


def _unparen(expr):
    expr = expr.strip()
    while expr.startswith("(") and expr.endswith(")"):
        depth = 0
        for index, char in enumerate(expr):
            depth += (char == "(") - (char == ")")
            if depth == 0:
                break
        if index != len(expr) - 1 or depth:
            break
        expr = expr[1:-1].strip()
    return expr


def _printed(body, name):
    """Trace only straight-line calls, simple aliases and single-result prints.

    A string denotes an input variable, a tuple a helper result with those
    argument names. Unrecognized expressions cannot stand for a helper result.
    """
    aliases = {}
    outputs = []
    helper = re.escape(name)
    n_calls = len(re.findall(rf"\b{helper}\s*\(", body))
    for statement in body.split(";"):
        statement = statement.strip()
        if not statement:
            continue
        binding = re.fullmatch(r"let\s+(?:mut\s+)?(\w+)\s*(?::\s*\w+\s*)?=\s*(.+)", statement, re.S)
        output = re.fullmatch(r"print\s*\((.*)\)", statement, re.S)
        if not binding and not output:
            return [], False
        expr = _unparen(binding[2] if binding else output[1])
        call = re.fullmatch(rf"{helper}\s*\((.*)\)", expr, re.S)
        if call:
            arguments = (_unparen(s) for s in call[1].split(","))
            value = tuple(aliases.get(a, a) for a in arguments)
        else:
            value = aliases.get(expr, expr)
        if binding:
            aliases[binding[1]] = value
        else:
            outputs.append(value)
    return outputs, n_calls == len(outputs)


def contract(row: dict, source: str, arm: str) -> dict:
    """Check one unfixed answer. Audit malformed files separately for defect counts."""
    if arm not in ("prefix", "suffix"):
        raise ValueError("unknown spelling")
    try:
        functions = declarations(source)
        code = mask(source)
    except ValueError:
        return dict(parsed=False, signatures=False, helper_missing=False, missing_mark=False,
                    wrong_mark=False, unused=False, side_effect=False, calls=False, ok=False)

    name = row["helper"]
    by_name = {f.name: f for f in functions}
    helper = by_name.get(name)
    reference = mask(row["source"])
    expected = declarations(row["source"])
    signatures = _headers(code, functions) == _headers(reference, expected)
    main = next(f for f in expected if f.name == "main")
    wanted, _ = _printed(_body(reference, main), name)
    body = _body(code, by_name["main"]) if "main" in by_name else ""
    outputs, count_ok = _printed(body, name)
    calls = helper is not None and count_ok and outputs == wanted
    unused = helper is not None and not any(isinstance(o, tuple) for o in outputs)
    side_effect = any(
        re.search(r"@stdin\b|\b(?:print|fail|main)\s*\(", code[f.start:f.end])
        for f in functions if f.name != "main"
    )
    doc_tests = _doc_tests(source, functions)
    return dict(
        doc_tests=doc_tests, parsed=True, signatures=signatures, helper_missing=helper is None,
        missing_mark=helper is not None and helper.mark == "missing",
        wrong_mark=helper is not None and helper.mark not in ("missing", arm),
        unused=unused, side_effect=side_effect, calls=calls,
        ok=signatures and calls and helper.mark == arm and not side_effect and not doc_tests,
    )
