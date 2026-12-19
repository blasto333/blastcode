"""Session 07 only. Check line boundaries, then change only the delimiter.

Stock Blasto still checks names, types, calls, loop bounds and behavior. This
recognizer deliberately accepts less syntax. It never splits or reflows lines.
"""

import re
from dataclasses import dataclass

# The final alternative keeps unknown characters visible to the parser.
TOKEN = re.compile(
    r'[ \t]+|//.*|"""|"(?:[^"\\\r\n]|\\[nrt"\\])*"|[A-Za-z_][A-Za-z_0-9]*|[0-9]+'
    r'|\.\.=?|->|==|!=|<=|>=|&&|\|\||.'
)
NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
OPERATORS = {"+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=", ">=", "&&", "||"}
STATEMENTS = {"let", "assign", "print", "break", "continue"}
RESERVED = {"fn", "main", "if", "else", "for", "while", "let", "print", "break",
            "continue", "test", "return", "fail"}


class Line:
    """Consume complete single-line forms. Do not evaluate or regroup expressions."""

    def __init__(self, text):
        self.tokens = []
        for match in TOKEN.finditer(text):
            token = match[0]
            if token.startswith("//"):
                break
            if token in {'"', '"""'}:
                raise ValueError("unsupported or unfinished string")
            if token[0] not in " \t":
                self.tokens.append(match)
        self.i = 0

    def peek(self, offset=0):
        index = self.i + offset
        return self.tokens[index][0] if index < len(self.tokens) else ""

    def take(self, token):
        if self.peek() != token:
            return False
        self.i += 1
        return True

    def need(self, token):
        if not self.take(token):
            raise ValueError(f"expected {token!r}")

    def name(self):
        if not NAME.fullmatch(self.peek()) or self.peek() in RESERVED:
            raise ValueError("expected a plain name")
        self.i += 1

    def typed_name(self):
        self.name()
        self.need(":")
        self.type_name()

    def type_name(self):
        bracket = self.take("[")
        self.name()
        if bracket:
            self.need("]")

    def sequence(self, close, item):
        item()
        while self.take(","):
            item()
        self.need(close)

    def condition(self):
        if self.take("let"):
            self.name()
            self.need("=")
        self.expr()

    def expr(self):
        self.atom()
        while self.peek() in OPERATORS:
            self.i += 1
            self.atom()

    def atom(self):
        if self.i >= 512:
            raise ValueError("overlong expression")
        if self.take("-") or self.take("!"):
            self.atom()
        elif self.take("if"):
            self.condition()
            self.need("{")
            self.expr()
            self.need("}")
            self.need("else")
            self.need("{")
            self.expr()
            self.need("}")
        elif self.take("("):
            self.expr()
            self.need(")")
        elif self.take("["):
            self.sequence("]", self.expr)
        elif (self.peek().isascii() and self.peek().isdigit()) or self.peek().startswith('"'):
            self.i += 1
        else:
            self.name()
            if self.take("."):
                self.name()
            if self.take("(") and not self.take(")"):
                self.sequence(")", self.expr)
        if self.take("["):
            self.expr()
            self.need("]")

    def form(self):
        if self.take("fn"):
            main = self.take("main")
            if not main:
                self.name()
            self.need("(")
            if not self.take(")"):
                self.sequence(")", self.typed_name)
            if not main:
                self.need("->")
                self.type_name()
                if self.take("!"):
                    self.need("pure")
            self.need("{")
            return "main" if main else "helper"
        if self.take("}"):
            if not self.take("else"):
                return "close"
            if self.take("if"):
                self.condition()
                self.need("{")
                return "else if"
            self.need("{")
            return "else"
        if self.take("for"):
            self.name()
            self.need("in")
            self.expr()
            if self.take("..") or self.take("..="):
                self.expr()
            self.need("{")
            return "for"
        if self.take("while"):
            self.expr()
            self.need("{")
            return "while"
        if self.take("if"):
            # A complete inline choice can be the final value of a helper.
            # A header followed by more code is visible to diagnostics only.
            saved = self.i
            if self.tokens[-1][0] != "{":
                try:
                    self.i -= 1
                    self.expr()
                    return "result"
                except ValueError:
                    self.i = saved
            self.condition()
            self.need("{")
            return "if"
        if self.take("let"):
            self.take("mut")
            self.name()
            if self.take(":"):
                self.type_name()
            self.need("=")
            self.expr()
            return "let"
        if self.take("print"):
            self.need("(")
            self.sequence(")", self.expr)
            return "print"
        if self.peek() in {"continue", "break"}:
            self.i += 1
            return self.tokens[self.i - 1][0]
        if self.peek(1) == "=":
            self.name()
            self.need("=")
            self.expr()
            return "assign"
        self.expr()
        return "result"


@dataclass(frozen=True)
class Form:
    line: int
    kind: str
    first: str
    end: int
    semi: bool


def _forms(lines, strict):
    forms = []
    for n, text in enumerate(lines):
        try:
            if "\r" in text.removesuffix("\r") or (n == len(lines) - 1 and text.endswith("\r")):
                raise ValueError("expected LF or CRLF")
            row = Line(text.removesuffix("\r"))
            while row.peek():
                first = row.peek()
                if not strict and row.take(";"):
                    forms.append(Form(n, "unknown", first, 0, True))
                    continue
                kind = row.form()
                end = row.tokens[row.i - 1].end()
                semi = row.take(";")
                if semi:
                    end = row.tokens[row.i - 1].end()
                forms.append(Form(n, kind, first, end, semi))
                if strict and row.peek():
                    raise ValueError("multiple forms or incomplete expression on line")
        except (ValueError, RecursionError) as error:
            if strict:
                raise ValueError(f"line {n + 1}: {error}") from error
            forms.append(Form(n, "unknown", "", 0, False))
    return forms


def _structure(forms):
    stack = []
    main = False
    previous = None
    for form in forms:
        kind = form.kind
        if kind in {"main", "helper"} and not stack:
            if kind == "main" and main:
                raise ValueError("duplicate main")
            main |= kind == "main"
            stack.append(kind)
        elif not stack or (previous == "result" and kind != "close"):
            raise ValueError("expected a function or end of helper")
        elif kind == "close":
            if stack.pop() == "helper" and previous != "result":
                raise ValueError("missing helper result")
        elif kind in {"else", "else if"}:
            if stack[-1] != "if":
                raise ValueError("unmatched else")
            stack[-1] = "if" if kind == "else if" else "else"
        elif kind in {"if", "for", "while"}:
            stack.append(kind)
        elif kind == "result":
            if stack != ["helper"]:
                raise ValueError("bare expression outside helper result")
            if previous in STATEMENTS and form.first in {"-", "(", "["}:
                raise ValueError("ambiguous continuation before result")
        elif kind not in STATEMENTS:
            raise ValueError("unsupported form")
        elif kind == "print" and stack[0] != "main":
            raise ValueError("print outside main")
        elif kind in {"continue", "break"} and not {"for", "while"}.intersection(stack):
            raise ValueError("loop control outside loop")
        previous = kind
    if stack or not main:
        raise ValueError("incomplete program")


def _required(form, following):
    return form.kind in STATEMENTS and not (
        form.kind == "print" and following and following.first == "}"
    )


def _convert(source, arm, target):
    if arm not in ("semicolon", "newline") or target not in ("semicolon", "newline"):
        raise ValueError("unknown arm")
    lines = source.split("\n")
    forms = _forms(lines, strict=True)
    _structure(forms)
    for form, following in zip(forms, forms[1:] + [None]):
        required = _required(form, following)
        if form.semi and (arm == "newline" or form.kind not in STATEMENTS):
            raise ValueError(f"line {form.line + 1}: unexpected semicolon")
        if required and arm == "semicolon" and not form.semi:
            raise ValueError(f"line {form.line + 1}: missing semicolon")
        want = required and target == "semicolon"
        if want != form.semi:
            text = lines[form.line]
            prefix = text[:form.end - int(form.semi)]
            lines[form.line] = prefix + (";" if want else "") + text[form.end:]
    return "\n".join(lines)


def render(source, arm):
    """Convert a stock reference. Both prompts use bare block-final prints."""
    return _convert(source, "semicolon", arm)


def lower(source, arm):
    """Validate an answer against its arm before producing canonical stock."""
    return _convert(source, arm, "semicolon")


def diagnostics(source, arm):
    """Count recognizable boundaries even if the program fails validation.

    A join is a statement followed on the same line by another statement,
    a control header or a result, with or without a semicolon. A missing
    delimiter is an absent required semicolon or, for newline, such a join.
    Ignore unrecognized fragments through end of line and resume on the next.
    """
    if arm not in ("semicolon", "newline"):
        raise ValueError("unknown arm")
    lines = source.split("\n")
    forms = _forms(lines, strict=False)
    missing = joins = unexpected = 0
    if arm == "newline":
        # A token can still be visible after a call outside the subset. Do
        # not lose the terminator just because the expression did not parse.
        for line in lines:
            try:
                unexpected += sum(token[0] == ";" for token in Line(line).tokens)
            except ValueError:
                continue  # Cannot reliably separate an unfinished string from code.
    for form, following in zip(forms, forms[1:] + [None]):
        if form.semi and arm == "semicolon" and form.kind not in STATEMENTS:
            unexpected += 1
        # Never classify an unparsed suffix (e.g. a chained call) as an
        # omitted delimiter at the end of its valid prefix.
        partial = following and following.line == form.line and following.kind == "unknown"
        if _required(form, following) and not form.semi and not partial:
            missing += 1
        if (form.kind in STATEMENTS and following and following.line == form.line
                and following.kind in STATEMENTS | {"if", "for", "while", "result"}):
            joins += 1
    return dict(missing_delimiters=missing if arm == "semicolon" else joins,
                line_joins=joins, unexpected_semicolons=unexpected)
