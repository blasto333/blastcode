"""Session 08 spelling gate. Blasto still checks syntax, types and behavior."""

import re


# Mirror the frontend's line comments, block strings and ordinary escapes.
# An unmatched quote must fail here before it can expose a spurious "if".
TOKEN = re.compile(
    r'(?P<skip>\s+|//[^\n]*)|"""[\s\S]*?"""|"(?!"")(?:[^"\\\r\n]|\\[nrt"\\])*"'
    r'|[A-Za-z_][A-Za-z_0-9]*|[0-9]+|==|!=|>=|<=|&&|\|\||.'
)
PAIRS = {"(": ")", "[": "]", "{": "}"}
OPERATORS = {"==", "!=", "<", "<=", ">", ">=", "&&", "||", "+", "-", "*", "/", "%", "."}


def tokenize(source: str):
    """Return non-trivia matches and opening-to-closing token indices."""
    tokens, closes, stack = [], {}, []
    for token in TOKEN.finditer(source):
        if token.lastgroup == "skip":
            continue
        word = token[0]
        if word == '"':
            raise ValueError("invalid or unfinished string")
        if word in PAIRS:
            stack.append((len(tokens), PAIRS[word]))
        elif word in PAIRS.values():
            if not stack or stack[-1][1] != word:
                raise ValueError("unmatched closing delimiter")
            start, _ = stack.pop()
            closes[start] = len(tokens)
        tokens.append(token)
    if stack:
        raise ValueError("unclosed delimiter")
    return tokens, closes


def _headers(source, arm):
    if arm not in ("bare", "paren"):
        raise ValueError("unknown arm")
    tokens, closes = tokenize(source)
    for i, keyword in enumerate(tokens):
        if keyword[0] != "if":
            continue
        first = i + 1
        depth, operand = 0, True
        for j in range(first, len(tokens)):
            word = tokens[j][0]
            if word == "{" and depth == 0:
                if operand:
                    raise ValueError("incomplete condition")
                break
            if word in ("if", "let", "try", "else"):
                raise ValueError("unsupported or ambiguous condition")
            if word in ("(", "["):
                depth += 1
                operand = True
            elif word in (")", "]"):
                empty_call = word == ")" and j >= first + 2 and tokens[j - 1][0] == "(" \
                    and re.fullmatch(r"[A-Za-z_]\w*", tokens[j - 2][0])
                if depth == 0 or (operand and not empty_call):
                    raise ValueError("missing operand or unbalanced condition")
                depth -= 1
                operand = False
            elif operand and word in ("!", "-"):
                continue
            elif operand and re.match(r'[A-Za-z_0-9"]', word):
                operand = False
            elif not operand and (word in OPERATORS or (depth and word == ",")):
                operand = True
            else:
                raise ValueError("unexpected condition token")
        else:
            raise ValueError("expected a branch")
        last = j - 1
        # Calls, indexing and grouped operands can also end in ')'.
        # Match the pair spanning the whole header, never just the ends.
        wrapped = first <= last and tokens[first][0] == "(" and closes[first] == last
        if wrapped != (arm == "paren"):
            raise ValueError(f"expected {arm} condition")
        if wrapped:
            first += 1
            last -= 1
        if first > last or (tokens[first][0] == "(" and closes[first] == last):
            raise ValueError("empty or doubly wrapped condition")
        yield keyword, tokens[first], tokens[last], tokens[i + 1], tokens[j - 1]


def spans(source: str, arm: str) -> list[tuple[int, int]]:
    """Half-open character ranges of inner expressions, in source order."""
    return [(a.start(), b.end()) for _, a, b, _, _ in _headers(source, arm)]


def convert(source: str, arm: str, target: str) -> str:
    """Check every header, including when arm == target. Leave trivia in place."""
    if target not in ("bare", "paren"):
        raise ValueError("unknown target")
    parts, pos = [], 0
    for keyword, a, b, left, right in _headers(source, arm):
        if arm == target:
            continue
        parts.append(source[pos:left.start()])
        if target == "paren":
            parts.extend(("(", source[a.start():b.end()], ")"))
        else:
            # Avoid turning a compact if(ok) into an identifier.
            if keyword.end() == left.start() and left.end() == a.start() and re.match(r"\w", a[0]):
                parts.append(" ")
            parts.append(source[left.end():right.start()])
        pos = right.end()
    parts.append(source[pos:])
    return "".join(parts)
