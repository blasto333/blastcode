"""Ten small Blasto tasks with five arithmetic mistakes apiece.

Each row of answers lists the inputs followed by the expected result. The
first row is public. The other three stay out of the program and request.
Answers are written separately from the expressions under test.
"""

from hashlib import sha256

BUGS = ("wrong-operator", "missing-input", "repeated-input", "off-by-one", "wrong-scale")

# Function, parameters, correct formula, mistakes in BUGS order, examples.
TASKS = (
    ("cart", "price count", "price * count",
     ("price + count", "price", "price * price", "price * count + 1", "price * count * 2"),
     ((7, 3, 21), (5, 0, 0), (4, 2, 8), (9, 1, 9))),
    ("guests", "adults kids", "adults + kids",
     ("adults * kids", "adults", "adults + adults", "adults + kids + 1", "adults + 2 * kids"),
     ((6, 4, 10), (1, 0, 1), (3, 5, 8), (0, 6, 6))),
    ("seats_left", "seats taken", "seats - taken",
     ("seats + taken", "seats", "seats - seats", "seats - taken + 1", "seats - 2 * taken"),
     ((14, 5, 9), (8, 0, 8), (10, 5, 5), (12, 2, 10))),
    ("apples_each", "apples kids", "apples / kids",
     ("apples + kids", "apples", "kids / kids", "apples / kids + 1", "apples / (kids * 2)"),
     ((17, 4, 4), (0, 3, 0), (15, 5, 3), (10, 2, 5))),
    ("leftover_cookies", "cookies bags", "cookies % bags",
     ("cookies / bags", "cookies", "bags % bags", "cookies % bags + 1", "cookies % (2 * bags)"),
     ((19, 6, 1), (10, 2, 0), (5, 8, 5), (17, 5, 2))),
    ("minutes", "hours extra", "hours * 60 + extra",
     ("hours + 60 + extra", "hours * 60", "hours * 60 + hours", "hours * 60 + extra + 1",
      "hours * 100 + extra"),
     ((2, 13, 133), (0, 45, 45), (1, 0, 60), (3, 30, 210))),
    ("fence_length", "width length", "2 * (width + length)",
     ("2 * (width * length)", "2 * width", "2 * (width + width)", "2 * (width + length) + 1",
      "width + length"),
     ((8, 3, 22), (1, 1, 4), (2, 5, 14), (10, 6, 32))),
    ("score", "wins draws", "3 * wins + draws",
     ("3 + wins + draws", "3 * wins", "3 * wins + wins", "3 * wins + draws + 1", "2 * wins + draws"),
     ((4, 2, 14), (0, 3, 3), (5, 0, 15), (1, 2, 5))),
    ("delivery", "price count fee", "price * count + fee",
     ("price + count + fee", "price * count", "price * count + price",
      "price * count + fee + 1", "price * count + fee * 2"),
     ((6, 3, 4, 22), (4, 2, 0, 8), (5, 1, 2, 7), (7, 4, 3, 31))),
    ("ticket_cost", "adults kids", "10 * adults + 5 * kids",
     ("10 * adults + 5 + kids", "10 * adults", "10 * adults + 5 * adults",
      "10 * adults + 5 * kids + 1", "10 * adults + 10 * kids"),
     ((3, 2, 40), (1, 0, 10), (0, 5, 25), (2, 2, 30))),
)


def cases():
    """Yield 50 deterministic cases. All inputs and answers fit u32."""
    for name, params, correct, mistakes, answers in TASKS:
        signature = ", ".join(f"{param}: u32" for param in params.split())
        calls = [f"{name}({', '.join(map(str, row[:-1]))})" for row in answers]
        tests = [f"test({call} === {row[-1]});\n" for call, row in zip(calls, answers)]
        if len(mistakes) != len(BUGS):
            raise ValueError(f"Missing bug category for {name}")
        for category, mistake in zip(BUGS, mistakes):
            source = (
                f"function {name}({signature}): u32 {{\n    return {mistake};\n}}\n\n"
                f"{tests[0]}\nfunction main(): void {{ console.log({calls[0]}); }}\n"
            )
            yield {
                # A folder name must not tell an agent which operator is wrong.
                "id": sha256(source.encode()).hexdigest()[:16],
                "category": category,
                "function": name,
                "source": source,
                "hidden": "".join(tests[1:]),
                "correct": correct,
                "overfit": str(answers[0][-1]),
            }
