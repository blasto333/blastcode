"""Experimental syntax gate for exercises with one checked list read.

Only delimiters in the guard change. The snapshot compiler still checks the
lowered program for index types and branch scope. Check behavior separately.
"""
import re


# Keep source offsets. A string is one token, even if it contains code or //.
_TOKEN = re.compile(
    r'//[^\n]*|\s+|""".*?"""|"(?!""|$)(?:[^"\\\r\n]|\\[nrt"\\])*"'
    r'|[a-zA-Z_][a-zA-Z_0-9]*|[0-9]+|.', re.DOTALL
)
_NAME = re.compile(r'[a-zA-Z_][a-zA-Z_0-9]*')


def _block_end(words, start):
    if words[start:start + 1] != ["{"]:
        raise ValueError("expected block")
    depth = 1
    for i in range(start + 1, len(words)):
        depth += (words[i] == "{") - (words[i] == "}")
        if depth == 0:
            if i == start + 1:
                raise ValueError("empty guard branch")
            return i
    raise ValueError("unterminated block")


def _translate(source, arm, *, render_get=False, checked=False, index=None):
    if arm not in ("bracket", "get"):
        raise ValueError("unknown spelling")
    tokens = [m for m in _TOKEN.finditer(source)
              if not m[0].isspace() and not m[0].startswith("//")]
    words = [m[0] for m in tokens]
    if '"' in words:
        raise ValueError("invalid string")
    guards = [i for i, w in enumerate(words) if w == "if" and words[i + 1:i + 2] == ["let"]]
    if len(guards) != 1:
        raise ValueError("expected exactly one if let")
    start = guards[0]
    opening = start + 5
    subscript = opening + (1 if arm == "bracket" else 3)
    close = subscript + 1
    if (close >= len(words) or not _NAME.fullmatch(words[start + 2])
            or words[start + 3] != "=" or not _NAME.fullmatch(words[start + 4])):
        raise ValueError("expected if let name = list ...")
    method = [i for i, w in enumerate(words) if w == "." and words[i + 1:i + 2] == ["get"]]
    if (method != ([opening] if arm == "get" else [])
            or words[opening:subscript] != ([".", "get", "("] if arm == "get" else ["["])
            or words[close] != (")" if arm == "get" else "]")):
        raise ValueError("wrong or ambiguous checked access")
    arg = words[subscript]
    if not _NAME.fullmatch(arg) and not re.fullmatch(r"[0-9]+", arg):
        raise ValueError("expected one index name or decimal literal")
    end = _block_end(words, close + 1)
    if words[end + 1:end + 2] != ["else"]:
        raise ValueError("missing fallback")
    _block_end(words, end + 2)

    if checked:
        if index is not None and index != arg:
            raise ValueError("wrong index")
        for i, word in enumerate(words):
            if word == "fail" and words[i + 1:i + 2] == ["("]:
                raise ValueError("explicit failure")
            # Apart from the guard, allow only list literals and type annotations.
            if word == "[" and i != opening and (not i or words[i - 1] not in ("=", ":")):
                raise ValueError("possible unchecked access")

    if arm == "get":
        edits = {opening: "", opening + 1: "", opening + 2: "[", close: "]"}
    elif render_get:
        edits = {opening: ".get(", close: ")"}
    else:
        return source
    # Replace only punctuation and the method name, preserving comments and spacing.
    for i in sorted(edits, reverse=True):
        source = source[:tokens[i].start()] + edits[i] + source[tokens[i].end():]
    return source


def lower(source, arm):
    """Validate the assigned spelling and return snapshot syntax."""
    return _translate(source, arm)


def render(source, arm):
    """Render a trusted snapshot program in the assigned spelling."""
    if arm not in ("bracket", "get"):
        raise ValueError("unknown spelling")
    return _translate(source, "bracket", render_get=arm == "get")


def checked_only(source, arm, index=None):
    """Lower with the extra scoring restrictions for these exercises."""
    return _translate(source, arm, checked=True, index=index)
