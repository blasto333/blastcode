"""Session 12 adapter for plain Blasto programs. The snapshot compiler checks semantics."""
from dataclasses import dataclass
import re


# Preserve character offsets. In particular a string cannot act as whitespace
# between two words of a declaration. Blasto ends a // comment only at LF.
_DATA = re.compile(r'//[^\n]*|""".*?"""|"(?!"")(?:\\[nrt"\\]|[^"\\\r\n])*"|"', re.S)


def mask(source: str) -> str:
    def hide(match):
        text = match[0]
        if text == '"':
            raise ValueError("unsupported escape or unterminated string")
        if text.startswith("//"):
            return " " * len(text)
        return re.sub("[^\n]", "#", text)

    return _DATA.sub(hide, source)


_NAME = r"[a-zA-Z_][a-zA-Z_0-9]*"
_PARAM = rf"(?:@stdin\s+)?{_NAME}\s*:\s*(?:{_NAME}|\[\s*{_NAME}\s*\])"
_HEADER = re.compile(
    rf"(?P<prefix>pure\s+)?fn\s+(?P<name>{_NAME}(?:\.{_NAME})?)"
    rf"\s*\(\s*(?:{_PARAM}(?:\s*,\s*{_PARAM})*)?\s*\)"
    rf"(?:\s*->\s*(?P<result>{_NAME}))?(?:\s*(?P<suffix>!\s*pure))?\s*{{"
)
_RECORD = re.compile(rf"record\s+{_NAME}\s*\{{\s*{_PARAM}(?:\s*,\s*{_PARAM})*\s*\}}")
_BOUNDARY = re.compile(r"[{}]|\bfn\b")
_SPACE = re.compile(r"\s*")


@dataclass(frozen=True)
class Declaration:
    name: str
    mark: str
    start: int
    result_end: int
    body_start: int
    end: int
    suffix_start: int
    suffix_end: int


def _body_end(code, opening):
    depth = 1
    for token in _BOUNDARY.finditer(code, opening + 1):
        if token[0] == "fn":
            raise ValueError("nested declaration")
        depth += 1 if token[0] == "{" else -1
        if depth == 0:
            return token.end()
    raise ValueError("unterminated body")


def declarations(source: str) -> list[Declaration]:
    """Inspect markings without accepting either spelling for execution."""
    code = mask(source)
    pos = 0
    found = []
    names = set()
    while True:
        pos = _SPACE.match(code, pos).end()
        if pos == len(code):
            break
        record = _RECORD.match(code, pos)
        if record:
            pos = record.end()
            continue
        header = _HEADER.match(code, pos)
        if not header:
            raise ValueError(f"unsupported declaration at character {pos}")
        # Removing a leading token must never activate a documentation test.
        if header["prefix"] and "///" in source[pos:header.end("prefix")]:
            raise ValueError("documentation inside a marker")
        name = header["name"]
        if name in names:
            raise ValueError(f"duplicate function {name}")
        names.add(name)
        mark = "prefix" if header["prefix"] else "missing"
        if header["suffix"]:
            mark = "mixed" if header["prefix"] else "suffix"
        if name == "main":
            if header["result"] or mark != "missing":
                raise ValueError("main cannot have a result or purity marker")
        elif not header["result"]:
            raise ValueError("missing result type")
        opening = header.end() - 1
        end = _body_end(code, opening)
        found.append(Declaration(name, mark, pos, header.end("result"), opening, end,
                                 *header.span("suffix")))
        pos = end
    if not found:
        raise ValueError("no functions")
    return found


def _insert_suffix(source, decl):
    return source[:decl.result_end] + " !pure" + source[decl.result_end:]


def mark_references(source: str) -> str:
    """Prepare the common reading stimulus. Never apply this to model replies."""
    for decl in reversed(declarations(source)):
        if decl.mark not in ("missing", "suffix"):
            raise ValueError("expected snapshot source")
        if decl.name != "main" and decl.mark == "missing":
            source = _insert_suffix(source, decl)
    return source


def translate(source: str, arm: str, target="suffix") -> str:
    """Check the input arm and move only its marker. Leave omissions intact."""
    if arm not in ("suffix", "prefix") or target not in ("suffix", "prefix"):
        raise ValueError("unknown spelling")
    for decl in reversed(declarations(source)):
        if decl.mark == "missing":
            continue
        if decl.mark != arm:
            raise ValueError(f"unexpected {decl.mark} marking on {decl.name}")
        if arm == target:
            continue
        if arm == "prefix":
            source = _insert_suffix(source, decl)
            stop = decl.start + len("pure")
            source = source[:decl.start] + source[stop + int(source[stop] == " "):]
        else:
            # Preserve comments even if they separate ! and pure.
            bang, stop = decl.suffix_start, decl.suffix_end
            start = bang - int(source[bang - 1] == " ")
            source = (source[:decl.start] + "pure " + source[decl.start:start]
                      + source[bang + 1:stop - len("pure")] + source[stop:])
    return source
