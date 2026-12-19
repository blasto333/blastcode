"""Prepare paired one-line repairs from the existing focus writing references."""

from collections import Counter
from dataclasses import dataclass
import json
import re

from adapter import translate


REPAIR_DATA = "focus-writing.json"
REPAIR_GROUPS = ("labels", "lines", "decisions", "helpers")
PRINT_LINE = re.compile(r"^ +(?P<callee>print)\(", re.MULTILINE)
TYPO = "pirnt"


@dataclass(frozen=True)
class RepairCase:
    id: str
    family: str
    original: str
    broken: str
    line: int
    cases: tuple[tuple[tuple[str, ...], str], ...]

    @property
    def prompt(self):
        return (
            f"Repair this Blasto program. The diagnostic points to line {self.line}: "
            f"unknown function {TYPO}. Edit only that line. Preserve all other code "
            f"and return only the complete program.\n\n{self.broken}"
        )

    def protected_code_matches(self, candidate):
        """Require identical text on every line except the one with the typo."""
        original_lines = self.broken.removesuffix("\n").split("\n")
        candidate_lines = candidate.removesuffix("\n").split("\n")
        offset = self.line - 1
        return (
            len(candidate_lines) == len(original_lines)
            and candidate_lines[:offset] == original_lines[:offset]
            and candidate_lines[offset + 1:] == original_lines[offset + 1:]
        )

    def exact_restoration(self, candidate):
        """Compare the complete original text, allowing either final-LF convention."""
        return candidate.removesuffix("\n") == self.original.removesuffix("\n")


def load_repair_rows(open_model):
    """Select all 32 references from one dedicated suite, in file order."""
    rows = json.loads((open_model / REPAIR_DATA).read_text(encoding="utf-8"))
    if Counter(row["group"] for row in rows) != dict.fromkeys(REPAIR_GROUPS, 8):
        raise ValueError(f"{REPAIR_DATA}: expected eight rows per group")
    if len({row["id"] for row in rows}) != len(rows):
        raise ValueError(f"{REPAIR_DATA}: repeated ID")
    for row in rows:
        cases = row["cases"]
        if len(cases) != 5 or len({tuple(args) for args, _ in cases}) != 5:
            raise ValueError(f"{row['id']}: expected five distinct saved inputs")
        if not row["source"].endswith("\n") or "\r" in row["source"]:
            raise ValueError(f"{row['id']}: expected LF source with a final LF")
        if any(line.lstrip().startswith("test ") for line in row["source"].splitlines()):
            raise ValueError(f"{row['id']}: integrated tests would enter the prompt")
    return rows


def repair_case(row, keyword):
    """Change only the callee spelling on the first indented print line."""
    original = translate(row["source"], from_keyword="fn", to_keyword=keyword)
    match = PRINT_LINE.search(original)
    if match is None or re.search(rf"\b{TYPO}\b", original):
        raise ValueError(f"{row['id']}: expected an unambiguous print typo")
    start, end = match.span("callee")
    broken = original[:start] + TYPO + original[end:]
    return RepairCase(
        id=row["id"],
        family=row["group"],
        original=original,
        broken=broken,
        line=original.count("\n", 0, start) + 1,
        cases=tuple((tuple(args), expected) for args, expected in row["cases"]),
    )
