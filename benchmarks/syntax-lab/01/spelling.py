"""Gate the two spellings and lower the experimental one to pinned Blasto."""

import re
from dataclasses import dataclass


class SpellingError(ValueError):
    """The source uses a different or ambiguous spelling for the feature."""


_NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")
_WORD = re.compile(r"[A-Za-z_0-9]+")
_PLACEHOLDER = re.compile(r"([^{}]+)\{([A-Za-z_][A-Za-z_0-9]*)\}")
_RESERVED = {"fn", "let", "print", "main", "str", "bool", "true", "false", "if", "else"}
_INTEGER = {"i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64"}
# Match Rust's Unicode whitespace set used by the pinned parser's trim_start.
_WHITESPACE = (
    "\t\n\v\f\r \u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004"
    "\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000"
)


@dataclass(frozen=True)
class _Token:
    text: str
    start: int
    ordinary_string: bool = False

    @property
    def end(self):
        return self.start + len(self.text)


@dataclass(frozen=True)
class _Feature:
    condition: str
    start: int
    end: int
    first: _Token
    last: _Token
    prefix: str
    name: str


def _string_end(source, start):
    cursor = start + 1
    while cursor < len(source):
        char = source[cursor]
        if char == '"':
            return cursor + 1
        if char in "\r\n":
            break
        if char == "\\":
            escaped = source[cursor + 1:cursor + 2]
            if escaped not in {"n", "r", "t", '"', "\\"}:
                raise SpellingError(f"unsupported string escape at character {cursor}")
            cursor += 1
        cursor += 1
    raise SpellingError(f"unterminated string at character {start}")


def _tokens(source):
    cursor = 0
    while cursor < len(source):
        char = source[cursor]
        if char in _WHITESPACE:
            cursor += 1
            continue
        if source.startswith("//", cursor):
            newline = source.find("\n", cursor)
            cursor = len(source) if newline == -1 else newline + 1
            continue
        if source.startswith('"""', cursor):
            close = source.find('"""', cursor + 3)
            if close == -1:
                raise SpellingError(f"unterminated block string at character {cursor}")
            end = close + 3
            yield _Token(source[cursor:end], cursor)
        elif char == '"':
            end = _string_end(source, cursor)
            yield _Token(source[cursor:end], cursor, ordinary_string=True)
        else:
            word = _WORD.match(source, cursor)
            end = word.end() if word else cursor + 1
            yield _Token(source[cursor:end], cursor)
        cursor = end


def _simple_name(text):
    return (
        _NAME.fullmatch(text) is not None
        and text not in _RESERVED
        and text.removeprefix("checked_") not in _INTEGER
    )


def _features(source):
    tokens = list(_tokens(source))
    for index, call in enumerate(tokens):
        if call.text != "print" or (index and tokens[index - 1].text == "."):
            continue
        tail = tokens[index + 1:index + 6]
        if len(tail) < 3 or tail[0].text != "(" or not tail[1].ordinary_string:
            continue
        literal = tail[1]
        raw = literal.text[1:-1]
        has_brace = "{" in raw or "}" in raw
        if tail[2].text == "," and has_brace:
            raise SpellingError(f"ambiguous print braces at character {literal.start}")
        if tail[2].text == ")" and has_brace:
            placeholder = _PLACEHOLDER.fullmatch(raw)
            if placeholder is None or not _simple_name(placeholder[2]):
                raise SpellingError(f"ambiguous print braces at character {literal.start}")
            yield _Feature(
                "alternative", call.start, tail[2].end, literal, literal,
                placeholder[1], placeholder[2],
            )
        if len(tail) == 5 and tail[2].text == "," and tail[4].text == ")":
            name = tail[3]
            if raw and _simple_name(name.text):
                yield _Feature(
                    "baseline", call.start, tail[4].end, literal, name, raw, name.text,
                )


def _select(source, condition, require_feature):
    if condition not in {"baseline", "alternative"}:
        raise ValueError(f"unknown condition {condition!r}")
    features = list(_features(source))
    for feature in features:
        if feature.condition != condition:
            raise SpellingError(f"{feature.condition} print at character {feature.start}")
    if require_feature and not features:
        raise SpellingError(f"no {condition} print with a literal prefix and simple name")
    return features


def _rewrite(source, edits):
    parts = []
    cursor = 0
    for start, end, replacement in edits:
        parts.extend((source[cursor:start], replacement))
        cursor = end
    parts.append(source[cursor:])
    return "".join(parts)


def translate(source: str, condition: str, *, require_feature: bool = True) -> str:
    """Check the condition and return text for the unmodified pinned compiler."""
    features = _select(source, condition, require_feature)
    if condition == "baseline":
        return source
    return _rewrite(source, (
        (site.first.start, site.last.end, f'"{site.prefix}", {site.name}')
        for site in features
    ))


def feature_spans(source: str, condition: str) -> tuple[tuple[int, int], ...]:
    """Return character spans through each measured print's closing parenthesis."""
    return tuple((site.start, site.end) for site in _select(source, condition, False))


def to_alternative(source: str) -> str:
    """Pair trusted baseline source without discarding comments or line breaks."""
    features = _select(source, "baseline", True)
    edits = []
    for site in features:
        gap = source[site.first.end:site.last.start]
        if "//" in gap or "\n" in gap or "\r" in gap:
            raise SpellingError(f"cannot pair print trivia at character {site.first.end}")
        edits.append((site.first.start, site.last.end, f'"{site.prefix}{{{site.name}}}"'))
    return _rewrite(source, edits)
