"""Translate the Syntax 02 text-call surface before using the pinned compiler.

This experiment recognizes fixed text calls and balanced tokens. The compiler
still validates the resulting program, including types and contextual split.
"""

from dataclasses import dataclass
import re


# Total canonical arguments, including the argument used as the receiver.
TEXT_ARITIES = {
    "bytes": 1,
    "chars": 1,
    "contains": 2,
    "ends_with": 2,
    "join": 1,
    "lower": 1,
    "repeat": 2,
    "replace": 3,
    "slice": 3,
    "split": 2,
    "starts_with": 2,
    "strip_prefix": 2,
    "strip_suffix": 2,
    "trim": 1,
    "upper": 1,
}

_NAMESPACES = {"html", "json", "math", "text"}
_EXPRESSION_BOUNDARIES = {
    "else", "fail", "fn", "for", "if", "in", "let", "print", "return",
    "test", "try", "while",
}
_TOKEN = re.compile(
    r'(?P<space>\s+)|(?P<comment>//[^\n]*)|(?P<block>"""[\s\S]*?""")|'
    r'(?P<string>"(?:[^"\\\r\n]|\\[^\r\n])*")|'
    r'(?P<name>[A-Za-z_][A-Za-z_0-9]*)|(?P<number>[0-9]+)|'
    r'(?P<punct>\.\.=|\.\.|[^"])'
)
_CLOSE = {")": "(", "]": "[", "}": "{"}


class DialectError(ValueError):
    """A spelling is from the other condition or cannot be lowered safely."""


@dataclass(frozen=True)
class _Token:
    kind: str
    text: str
    start: int
    end: int


@dataclass(frozen=True)
class _Call:
    method: str
    receiver_start: int
    dot: int
    opening: int
    closing: int
    canonical: bool


class _Surface:
    def __init__(self, source):
        self.source = source
        self.tokens = []
        self.pairs = {}
        self.helpers = set()
        self.scopes = []
        self._lex()
        self._find_declarations()

    def _lex(self):
        stack = []
        offset = 0
        while offset < len(self.source):
            match = _TOKEN.match(self.source, offset)
            if match is None or (
                self.source.startswith('"""', offset) and match.lastgroup != "block"
            ):
                raise DialectError("unterminated quoted or block string")
            offset = match.end()
            if match.lastgroup in {"space", "comment"}:
                continue
            value = match.group()
            index = len(self.tokens)
            self.tokens.append(_Token(match.lastgroup, value, match.start(), offset))
            if value in _CLOSE.values():
                stack.append(index)
            elif value in _CLOSE:
                if not stack or self.text(stack[-1]) != _CLOSE[value]:
                    raise DialectError("unbalanced delimiters")
                opening = stack.pop()
                self.pairs[index] = opening
                self.pairs[opening] = index
        if stack:
            raise DialectError("unbalanced delimiters")

    def text(self, index):
        return self.tokens[index].text if 0 <= index < len(self.tokens) else ""

    def is_atom(self, index):
        return (
            0 <= index < len(self.tokens)
            and self.tokens[index].kind in {"block", "name", "number", "string"}
            and self.text(index) not in _EXPRESSION_BOUNDARIES
        )

    def _find_declarations(self):
        for index, token in enumerate(self.tokens):
            if token.text != "fn":
                continue
            root = self.text(index + 1)
            opening = index + 2
            if self.text(opening) == "." and self.text(opening + 2) == "(":
                if root in _NAMESPACES:
                    raise DialectError(f"namespace {root} is reserved")
                self.helpers.add((root, self.text(opening + 1)))
                opening += 2
            if self.text(opening) != "(":
                continue
            closing = self.pairs[opening]
            bindings = {
                self.text(position)
                for position in range(opening + 1, closing)
                if self.text(position + 1) == ":"
            }
            body = closing + 1
            while self.text(body) and self.text(body) not in {"{", "fn", "test"}:
                body += 1
            if self.text(body) != "{":
                continue
            end = self.pairs[body]
            for position in range(body + 1, end):
                if self.text(position) in {"let", "for"}:
                    name = position + 1
                    if self.text(name) == "mut":
                        name += 1
                    bindings.add(self.text(name))
            self.scopes.append((body, end, bindings))

    def _receiver_start(self, end):
        token = self.text(end)
        if token == "]":
            opening = self.pairs[end]
            if self.is_atom(opening - 1) or self.text(opening - 1) in {")", "]"}:
                return self._receiver_start(opening - 1)
            return opening
        if token == ")":
            opening = self.pairs[end]
            if self.is_atom(opening - 1) and self.tokens[opening - 1].kind == "name":
                if self.text(opening - 2) == ".":
                    root = self.text(opening - 3)
                    method = self.text(opening - 1)
                    if (root, method) in self.helpers and self.text(opening - 4) != ".":
                        return opening - 3
                    return self._receiver_start(opening - 3)
                return self._receiver_start(opening - 1)
            return opening
        if self.is_atom(end):
            if self.text(end - 1) == ".":
                if end >= 2 and self.text(end - 3) != "." and self.tokens[end - 2].kind == "name":
                    return end - 2
                raise DialectError("only named record fields can be receivers")
            return end
        raise DialectError("parenthesize this receiver expression")

    def arguments(self, opening, closing):
        spans = []
        first = index = opening + 1
        while index < closing:
            token = self.text(index)
            if token == ",":
                if first == index:
                    raise DialectError("empty argument")
                spans.append((first, index))
                first = index + 1
            elif token in _CLOSE.values():
                index = self.pairs[index]
            index += 1
        if first < closing:
            spans.append((first, closing))
        elif first > opening + 1:
            raise DialectError("trailing comma in text call")
        return spans

    def calls(self, condition=None):
        for dot, token in enumerate(self.tokens):
            method = self.text(dot + 1)
            opening = dot + 2
            if token.text != "." or method not in TEXT_ARITIES or self.text(opening) != "(":
                continue
            root = self.text(dot - 1)
            bare_name = (
                dot > 0
                and self.tokens[dot - 1].kind == "name"
                and self.text(dot - 2) != "."
            )
            canonical = bare_name and root == "text"
            closing = self.pairs[opening]
            if bare_name and (root, method) in self.helpers:
                if self.text(dot - 2) == "fn":
                    continue
                if condition == "receiver":
                    arg_count = len(self.arguments(opening, closing))
                    if arg_count == TEXT_ARITIES[method] - 1 and any(
                        begin < dot < end and root in names for begin, end, names in self.scopes
                    ):
                        raise DialectError(
                            f"ambiguous {root}.{method} call: use ({root}).{method} "
                            "for a text receiver"
                        )
                continue
            if canonical and condition == "receiver":
                raise DialectError(f"use receiver spelling for text.{method}")
            if not canonical and condition == "canonical":
                raise DialectError(f"use text.{method} with the receiver as its first argument")
            if not canonical and bare_name and root in _NAMESPACES:
                raise DialectError(f"parenthesize the receiver named {root}")
            count = len(self.arguments(opening, closing))
            wanted = TEXT_ARITIES[method] if canonical else TEXT_ARITIES[method] - 1
            if count != wanted:
                raise DialectError(f"{method} expects {wanted} arguments in this spelling")
            receiver_start = dot - 1 if canonical else self._receiver_start(dot - 1)
            yield _Call(method, receiver_start, dot, opening, closing, canonical)

    def _no_comment(self, start, end):
        if "//" in self.source[start:end]:
            raise DialectError("comment within the text call spelling being moved")

    def replace(self, call):
        start = self.tokens[call.receiver_start].start
        opening = self.tokens[call.opening]
        closing = self.tokens[call.closing]
        if call.canonical:
            first, after = self.arguments(call.opening, call.closing)[0]
            head = self.tokens[first]
            end = self.tokens[after - 1].end
            separator = self.tokens[after]
            self._no_comment(self.tokens[call.dot - 1].end, opening.start)
            self._no_comment(opening.end, head.start)
            self._no_comment(end, separator.start)
            receiver = self.source[head.start:end]
            try:
                simple = self._receiver_start(after - 1) == first
            except DialectError:
                simple = False
            if not simple or receiver in _NAMESPACES or (receiver, call.method) in self.helpers:
                receiver = f"({receiver})"
            tail = ""
            if after != call.closing:
                tail = self.source[separator.end:closing.start].lstrip()
            value = f"{receiver}.{call.method}({tail})"
        else:
            end = self.tokens[call.dot - 1].end
            self._no_comment(end, opening.start)
            receiver = self.source[start:end]
            tail = self.source[opening.end:closing.start].lstrip()
            if TEXT_ARITIES[call.method] == 1:
                self._no_comment(opening.end, closing.start)
                tail = ""
            separator = ", " if tail else ""
            value = f"text.{call.method}({receiver}{separator}{tail})"
        return self.source[:start] + value + self.source[closing.end:]


def validate_canonical(source: str) -> str:
    """Reject receiver spellings in a baseline before compiler validation."""
    for _ in _Surface(source).calls("canonical"):
        pass
    return source


def canonical_operations(source: str) -> set[str]:
    """Find fixed namespace calls outside comments, strings and helper declarations."""
    return {call.method for call in _Surface(source).calls("canonical")}


def to_receiver(source: str) -> str:
    """Render a canonical source in the receiver dialect."""
    validate_canonical(source)
    while True:
        surface = _Surface(source)
        calls = [call for call in surface.calls() if call.canonical]
        if not calls:
            for _ in surface.calls("receiver"):
                pass
            return source
        source = surface.replace(calls[-1])


def to_canonical(source: str) -> str:
    """Reject canonical calls in receiver source, then lower it for the compiler."""
    for _ in _Surface(source).calls("receiver"):
        pass
    while True:
        surface = _Surface(source)
        call = next((call for call in surface.calls() if not call.canonical), None)
        if call is None:
            return source
        source = surface.replace(call)
