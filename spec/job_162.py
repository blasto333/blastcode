"""Run the synthetic Luhn examples with python3 -I spec/job_162.py."""

import re


def check_luhn(value):
    """Expect at least one ASCII digit followed by an ASCII check digit."""
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]{2,}", value):
        return "malformed"

    total = 0
    # The rightmost digit is the check digit. Start doubling one place to its left.
    for offset, char in enumerate(reversed(value)):
        digit = int(char)
        if offset % 2:
            digit *= 2
            if digit > 9:
                digit -= 9
        total += digit
    return "valid" if total % 10 == 0 else "invalid-checksum"


if __name__ == "__main__":
    examples = (
        ("79927398713", "valid"),
        ("79927398714", "invalid-checksum"),
        ("0018", "valid"),
        ("0019", "invalid-checksum"),
        ("", "malformed"),
        ("0", "malformed"),
        ("00x8", "malformed"),
        ("00-18", "malformed"),
        ("00 18", "malformed"),
        ("0018\n", "malformed"),
        ("００１８", "malformed"),
        (18, "malformed"),
    )
    for value, expected in examples:
        result = check_luhn(value)
        if result != expected:
            raise SystemExit(f"{value!r} expected {expected}, got {result}")
        print(f"{value!r} -> {result}")
