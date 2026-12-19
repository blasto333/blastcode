"""Strict loop headers for session 10. Blasto checks the rest of the program."""

import re


# Keep string tokens opaque. The bare quote alternatives catch unterminated strings.
_TOKEN = re.compile(
    r'//[^\n]*|"""[\s\S]*?"""|"""|"(?:[^"\\\r\n]|\\[nrt"\\])*"|'
    r'[A-Za-z_][A-Za-z_0-9]*|[0-9]+|\.\.=?|\S'
)
_NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
_NUMBER = re.compile(r"[0-9]+")
_RESERVED = re.compile(r"fn|let|print|main|str|bool|true|false|if|else|(?:checked_)?[iu](?:8|16|32|64)")


def _tokens(source):
    for token in _TOKEN.finditer(source):
        if token[0] in ('"', '"""'):
            raise ValueError("invalid string")
        if not token[0].startswith("//"):
            yield token


class _Headers:
    def __init__(self, source):
        self.tokens = list(_tokens(source))
        self.pos = 0

    def peek(self, offset=0):
        index = self.pos + offset
        return self.tokens[index][0] if 0 <= index < len(self.tokens) else ""

    def pop(self, expected=None):
        if not self.peek() or (expected is not None and self.peek() != expected):
            raise ValueError(f"expected {expected or 'token'} in loop header")
        self.pos += 1
        return self.tokens[self.pos - 1]

    def name(self):
        word = self.pop()[0]
        if not _NAME.fullmatch(word) or _RESERVED.fullmatch(word):
            raise ValueError("expected a name")

    def expression(self, depth=0):
        # Validate structure only, leaving order, precedence and types to Blasto.
        if depth > 64:
            raise ValueError("bound nesting limit")
        while True:
            while self.peek() == "-":
                self.pop()
            if self.peek() == "(":
                self.pop()
                self.expression(depth + 1)
                self.pop(")")
            elif _NUMBER.fullmatch(self.peek()):
                self.pop()
            else:
                word = self.peek()
                self.name()
                if word == "len" and self.peek() == "(":
                    self.pop()
                    self.name()
                    self.pop(")")
            if self.peek() not in ("+", "-", "*", "/", "%"):
                return
            self.pop()

    def bound(self):
        start = self.pos
        self.expression()
        return self.tokens[start].start(), self.tokens[self.pos - 1].end()

    def list_literal(self):
        self.pop("[")
        while True:
            if self.peek().startswith('"') or self.peek() in ("true", "false"):
                self.pop()
            else:
                self.expression()
            if self.peek() != ",":
                break
            self.pop()
        self.pop("]")

    def loops(self, dialect):
        while self.peek():
            word = self.pop()[0]
            if word in ("..", "..=") or (word == "range" and self.peek() == "("):
                raise ValueError("range outside a loop or ambiguous helper")
            if word != "for":
                continue
            # Test ranges have a separate grammar. Never translate them.
            test = self.peek(-2) == "test"
            self.name()
            self.pop("in")
            if test:
                if not (_NUMBER.fullmatch(self.pop()[0]) and self.pop()[0] in ("..", "..=")
                        and _NUMBER.fullmatch(self.pop()[0])):
                    raise ValueError("unsupported test range")
                self.pop("{")
                continue
            if self.peek() == "[":
                self.list_literal()
                self.pop("{")
                continue
            if self.peek() == "range" and self.peek(1) == "(":
                if dialect != "range":
                    raise ValueError("expected dots")
                keyword = self.pop()
                opening = self.pop("(")
                start = self.bound()
                separator = self.pop(",")
                stop = self.bound()
                closing = self.pop(")")
                wrappers = (keyword, opening, closing)
            else:
                first = self.pos
                start = self.bound()
                if (self.peek() == "{" and self.pos == first + 1
                        and _NAME.fullmatch(self.tokens[first][0])):
                    self.pop("{")  # named list
                    continue
                if dialect != "dots":
                    raise ValueError("expected range(start, stop)")
                separator = self.pop("..")
                stop = self.bound()
                wrappers = ()
            self.pop("{")
            yield (*start, *stop), separator, wrappers


def _loops(source, dialect):
    if dialect not in ("range", "dots"):
        raise ValueError("unknown dialect")
    return list(_Headers(source).loops(dialect))


def bounds(source: str, dialect: str) -> list[tuple[int, int, int, int]]:
    """Half-open character offsets of both expressions in each exclusive loop."""
    return [spans for spans, _, _ in _loops(source, dialect)]


def convert(source: str, src: str, dst: str) -> str:
    """Validate the source dialect. Edit only the range punctuation and keyword."""
    loops = _loops(source, src)
    if src == dst:
        return source
    if dst not in ("range", "dots"):
        raise ValueError("unknown dialect")
    edits = []
    for (lo, _, _, hi), sep, wrappers in loops:
        if src == "dots":
            # An opening parenthesis or minus can directly follow the word "in".
            prefix = "range(" if source[lo - 1].isspace() else " range("
            edits.extend([(lo, lo, prefix), (*sep.span(), ", "), (hi, hi, ")")])
        else:
            edits.extend((*token.span(), "") for token in wrappers)
            end = sep.end() + int(source.startswith(" ", sep.end()))
            edits.append((sep.start(), end, ".."))
    for start, end, replacement in sorted(edits, reverse=True):
        source = source[:start] + replacement + source[end:]
    return source
