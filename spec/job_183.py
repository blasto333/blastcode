"""Check synthetic dollar displays separately from Spec's unsigned cart totals.

Run the examples with python3 -I spec/job_183.py or check one saved reply with
python3 -I spec/job_183.py -105 '-$1.05'. Exit 0 means an exact match, 4 a
different display and 1 invalid input.
"""

import re
import sys


def matches(cents, display):
    if type(cents) is not int or type(display) is not str:
        raise ValueError("Supply whole cents and the original display text.")
    dollars, fraction = divmod(abs(cents), 100)
    sign = "-" if cents < 0 else ""
    return display == f"{sign}${dollars}.{fraction:02d}"


def examples():
    # Each row pairs a literal display with a near miss for the same amount.
    replies = [
        (0, "$0.00", "-$0.00"),
        (1, "$0.01", "$0.1"),
        (5, "$0.05", "$.05"),
        (9, "$0.09", "$0.9"),
        (10, "$0.10", "$0.1"),
        (105, "$1.05", "$1.5"),
        (-1, "-$0.01", "$0.01"),
        (-5, "-$0.05", "$-0.05"),
        (-9, "-$0.09", "-$0.9"),
        (-10, "-$0.10", "$0.10-"),
        (-100, "-$1.00", "-$1"),
        (-105, "-$1.05", "$-1.05"),
        (-1234, "-$12.34", " -$12.34"),
    ]
    for cents, expected, wrong in replies:
        if not matches(cents, expected) or matches(cents, wrong):
            sys.exit(f"Expected exactly {expected!r} for {cents} cents and rejection of {wrong!r}.")
    print(f"Matched {len(replies)} exact displays and rejected {len(replies)} near misses.")


def main(args):
    if not args:
        examples()
        return 0
    if len(args) != 2 or not re.fullmatch(r"0|-?[1-9][0-9]*", args[0]):
        sys.exit("Usage: python3 -I spec/job_183.py [SIGNED_CENTS DISPLAY]")
    try:
        match = matches(int(args[0]), args[1])
    except ValueError as error:
        sys.exit(str(error))
    print("Exact match." if match else "Display mismatch.")
    return 0 if match else 4


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
