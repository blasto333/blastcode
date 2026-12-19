"""Session 06 spelling gate. Always check the result with the pinned compiler."""
import re

NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
TOKEN = re.compile(
    r'//[^\n]*|"""|"(?:[^"\\\r\n]|\\[nrt"\\])*"|[A-Za-z_][A-Za-z_0-9]*|[0-9]+'
    r'|\.\.=|[+\-*/%!=<>]=|[ \t\r\n]+|.'
)


def _tokens(source):
    for match in TOKEN.finditer(source):
        word = match[0]
        if word.startswith("//") or word[0] in " \t\r\n":
            continue
        if word in ('"', '"""'):
            raise ValueError("invalid or block string outside the exercise subset")
        if word in ("*=", "-=", "/=", "%="):
            raise ValueError("only addition is under study")
        yield match


def _updates(source, arm):
    """Yield name, operand and operator span. No evaluation or type inference."""
    if arm not in ("current", "plus"):
        raise ValueError("unknown spelling")
    tokens = list(_tokens(source))
    words = [m[0] for m in tokens]
    # Conservatively exclude targets also used as loop items, parameters or
    # guarded bindings. Their visibility can depend on expression boundaries.
    reserved = set()
    for i, word in enumerate(words):
        if word == "for" and words[i + 2:i + 3] == ["in"]:
            reserved.add(words[i + 1])
        if word == "let" and i and words[i - 1] == "if":
            reserved.update(words[i + 1:i + 3])
        if word == ":" and i >= 2 and words[i - 2] in ("(", ","):
            reserved.add(words[i - 1])

    scopes = []
    start = 0
    for i, word in enumerate(words):
        if word == "{":
            scopes.append({})
            start = i + 1
        elif word == "}":
            if not scopes:
                raise ValueError("unmatched closing brace")
            scopes.pop()
            start = i + 1
        elif word == ";":
            start = i + 1
        elif word == "let" and i == start and scopes and i + 1 < len(words):
            mutable = (words[i + 1] == "mut" and i + 2 < len(words)
                       and NAME.fullmatch(words[i + 2]) is not None)
            name = words[i + 2 if mutable else i + 1]
            shadow = any(name in scope for scope in scopes)
            scopes[-1][name] = mutable and not shadow
        elif word in ("=", "+="):
            if word == "=" and "let" in words[start:i]:
                continue
            if i != start + 1 or not NAME.fullmatch(words[start]):
                raise ValueError("expected a plain local assignment")
            name = words[start]
            try:
                end = words.index(";", i + 1)
            except ValueError:
                raise ValueError("assignment needs a semicolon") from None
            rhs = words[i + 1:end]
            if word == "=":
                if name not in rhs or "+" not in rhs:
                    continue  # Overwrites and unrelated operations stay intact.
                if arm != "current" or rhs[:2] != [name, "+"]:
                    raise ValueError("wrong spelling or ambiguous self-addition")
                rhs = rhs[2:]
            elif arm != "plus":
                raise ValueError("expected full assignment")
            bound = next((s[name] for s in reversed(scopes) if name in s), False)
            if name in reserved or not bound:
                raise ValueError("expected an unshadowed let mut local")
            if len(rhs) != 1 or not (NAME.fullmatch(rhs[0]) or re.fullmatch(r"[0-9]+", rhs[0])
                                     or rhs[0].startswith('"')):
                raise ValueError("expected a single name or literal")
            left = tokens[i].start()
            right = tokens[end - 2].end()
            if "//" in source[left:right]:
                raise ValueError("cannot replace a commented operator")
            yield name, rhs[0], left, right
    if scopes:
        raise ValueError("unclosed block")


def updates(source, arm):
    """Syntactically exact updates, including ones the type checker may reject."""
    return [(name, rhs) for name, rhs, _, _ in _updates(source, arm)]


def _rewrite(source, arm, target):
    parts = []
    pos = 0
    for name, _, left, right in _updates(source, arm):
        parts.append(source[pos:left])
        if arm == target:
            parts.append(source[left:right])
        else:
            parts.append("+=" if target == "plus" else f"= {name} +")
        pos = right
    parts.append(source[pos:])
    return "".join(parts)


def lower(source, arm):
    return _rewrite(source, arm, "current")


def variant(source):
    return _rewrite(source, "current", "plus")
