"""Change declaration keywords in the ordinary CLI program subset for session 03."""

import re


KEYWORDS = {"fn", "function"}
CLOSING = {"(": ")", "[": "]", "{": "}"}
TOKEN = re.compile(
    # Whitespace, comments, and strings follow the pinned Rust frontend.
    r"(?P<skip>[\u0009-\u000d\u0020\u0085\u00a0\u1680\u2000-\u200a"
    r"\u2028\u2029\u202f\u205f\u3000]+|//[^\n]*)"
    r'|(?P<block>""".*?""")'
    r'|"(?:[^"\\\r\n]|\\[nrt"\\])*"'
    r"|(?P<name>[A-Za-z_][A-Za-z_0-9]*)|->|.",
    re.DOTALL,
)


def _tokens(source):
    for token in TOKEN.finditer(source):
        if token.lastgroup == "skip":
            continue
        if token[0] == '"' or (
            source.startswith('"""', token.start()) and token.lastgroup != "block"
        ):
            raise ValueError(f"invalid string at offset {token.start()}")
        if token[0] in {"'", "`"}:
            raise ValueError(f"unsupported quote at offset {token.start()}")
        if source.startswith("/*", token.start()):
            raise ValueError(f"unsupported block comment at offset {token.start()}")
        yield token


class _Declarations:
    def __init__(self, source):
        self.tokens = iter(_tokens(source))
        self.current = next(self.tokens, None)

    def advance(self):
        token = self.current
        self.current = next(self.tokens, None)
        return token

    def take(self, value):
        if self.current is not None and self.current[0] == value:
            return self.advance()
        return None

    def expect(self, value):
        if self.take(value) is None:
            raise ValueError(f"expected {value!r} in declaration")

    def name(self):
        if self.current is None or self.current.lastgroup != "name":
            raise ValueError("expected an identifier in declaration")
        return self.advance()[0]

    def delimited(self, opening):
        self.expect(opening)
        expected = [CLOSING[opening]]
        while expected:
            if self.current is None:
                raise ValueError(f"expected closing delimiter {expected[-1]!r}")
            token = self.advance()[0]
            if token in CLOSING:
                expected.append(CLOSING[token])
            elif token == expected[-1]:
                expected.pop()
            elif token in CLOSING.values():
                raise ValueError(f"unexpected closing delimiter {token!r}")


def declaration_spans(source, keyword):
    """Return offsets of declaration tokens, rejecting ambiguous boundaries.

    Session 03 uses ordinary function and optional record declarations. Top-level
    test and route declarations are outside this subset. The pinned compiler
    still checks parameters, expressions, types, and behavior after translation.
    """
    if keyword not in KEYWORDS:
        raise ValueError(f"unknown condition {keyword!r}")
    declarations = _Declarations(source)
    spans = []
    while declarations.current is not None:
        if declarations.take("record") is not None:
            declarations.name()
            declarations.delimited("{")
            continue
        token = declarations.take(keyword)
        if token is None:
            found = declarations.current[0]
            raise ValueError(f"expected declaration keyword {keyword!r}, found {found!r}")
        spans.append(token.span())
        name = declarations.name()
        if name != "main" and declarations.take(".") is not None:
            declarations.name()
        declarations.delimited("(")
        if name != "main":
            declarations.expect("->")
            declarations.name()
            if declarations.take("!") is not None:
                declarations.expect("pure")
        declarations.delimited("{")
    if not spans:
        raise ValueError("expected at least one function declaration")
    return spans


def translate(source, *, from_keyword, to_keyword):
    """Validate the source condition and replace only its declaration tokens."""
    if to_keyword not in KEYWORDS:
        raise ValueError(f"unknown condition {to_keyword!r}")
    output = []
    previous = 0
    for start, end in declaration_spans(source, from_keyword):
        output.extend((source[previous:start], to_keyword))
        previous = end
    output.append(source[previous:])
    return "".join(output)
