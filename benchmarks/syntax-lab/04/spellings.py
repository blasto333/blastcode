"""Strict type-spelling filter for the lab. Blasto still parses and checks the program."""

import re


TYPES = {"short": ("str", "bool"), "long": ("string", "boolean")}
WORDS = TYPES["short"] + TYPES["long"]

# Match entire literals before looking for words. An unfinished block string
# cannot fall back to two ordinary quotes and expose some of its contents.
TOKEN = re.compile(
    r'(?P<skip>//[^\n]*|\s+)|""".*?"""|"(?!"")(?:[^"\\\r\n]|\\["\\nrt])*"'
    r'|(?P<bad>".*|/\*.*)|[a-zA-Z_][a-zA-Z_0-9]*|->|.',
    re.DOTALL,
)


def _sites(source, strict):
    """Yield only type tokens. Retain a countable prefix of unfinished replies."""
    # Five tokens cover the longest prefix here, e.g. "let mut names : [".
    tail = [None] * 5
    declaration = result = False
    for match in TOKEN.finditer(source):
        if match.lastgroup == "skip":
            continue
        if match.lastgroup == "bad":
            if strict:
                raise ValueError("unsupported comment or invalid string")
            break
        token = match.group()
        if token == "(":
            # A record constructor also uses colons, but introduces values.
            declaration = tail[-2] == "fn" or (tail[-4] == "fn" and tail[-2] == ".")
        elif token == "{":
            declaration = tail[-2] == "record"
        elif token in (")", "}"):
            result = declaration and token == ")"
            declaration = False
        elif token in WORDS:
            before = tail[:-1] if tail[-1] == "[" else tail
            local = before[-3] == "let" or before[-4:-2] == ["let", "mut"]
            if (before[-1] == ":" and (declaration or local)) or (
                tail[-2:] == [")", "->"] and result
            ):
                yield match
            elif strict:
                raise ValueError(f"ambiguous use of {token} outside a type")
        tail = tail[-4:] + [token]


def census(source):
    """Count mixed arms within a single program, even across different types."""
    counts = dict.fromkeys(WORDS, 0)
    for site in _sites(source, strict=False):
        counts[site.group()] += 1
    counts["mixed"] = all(any(counts[w] for w in pair) for pair in TYPES.values())
    return counts


def translate(source, origin="short", target="long"):
    if origin not in TYPES or target not in TYPES:
        raise ValueError("expected short or long")
    names = dict(zip(TYPES[origin], TYPES[target]))
    parts = []
    start = 0
    for site in _sites(source, strict=True):
        word = site.group()
        if word not in names:
            raise ValueError(f"unexpected {word} in {origin} syntax")
        parts.extend((source[start:site.start()], names[word]))
        start = site.end()
    return "".join(parts) + source[start:]


def lower(source, arm):
    return translate(source, arm, "short")
