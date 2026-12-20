"""Extra evaluation inputs and independent expected outputs for the build tasks."""

import random


def _weather(town, wind, rain):
    if wind >= 40:
        notice = "Stay inside"
    elif rain >= 60:
        notice = "Pack a coat"
    else:
        notice = "Go walking"
    return f"{town}\n{notice}"


def _placement(name, reading, writing, speaking, attended):
    scores = (reading, writing, speaking)
    mean = sum(scores) // len(scores)
    lowest = min(scores)
    if attended < 6:
        group = "Makeup"
    elif lowest < 40:
        group = "Review"
    elif mean >= 80:
        group = "Advanced"
    else:
        group = "Standard"
    return f"{name}\nMean {mean}\nLowest {lowest}\nGroup {group}"


def _receipt(cards, mugs, bags, member):
    lines = []
    costs = {}
    filled = 0
    for product, requested, stock, price in (
        ("Cards", cards, 8, 3),
        ("Mugs", mugs, 5, 6),
        ("Bags", bags, 4, 9),
    ):
        count = min(requested, stock)
        filled += count
        costs[product] = count * price
        lines.append(f"{product} {count} {requested - count} {costs[product]}")

    subtotal = sum(costs.values())
    discount = subtotal // 10 if member and subtotal >= 30 else 0
    # max keeps the first product in receipt order when costs tie.
    top = max(costs, key=costs.get) if filled else "None"
    lines.extend([
        f"Items {filled}",
        f"Missing {cards + mugs + bags - filled}",
        f"Discount {discount}",
        f"Due {subtotal - discount}",
        f"Top {top}",
    ])
    return "\n".join(lines)


def build(size):
    """Return eight fresh [command-line arguments, expected stdout] pairs."""
    if size == "small":
        expected = _weather
        inputs = (
            ("São José", 0, 60),
            ("North  Bend", 39, 0),
            ("Stone", 40, 59),
            ("Harbor", 41, 100),
            ("Harbor", 39, 100),
            ("St. Ives", 40, 61),
            ("Pine", 1, 59),
            ("Pine", 15, 61),
        )
    elif size == "medium":
        expected = _placement
        inputs = (
            ("Ana María", 99, 39, 100, 5),
            ("Ana María", 99, 39, 100, 6),
            ("Bo", 40, 40, 40, 8),
            ("Jae", 100, 100, 40, 7),
            ("Jae", 100, 100, 39, 7),
            ("Kim", 80, 79, 80, 6),
            ("Kim", 80, 80, 80, 6),
            ("Lee", 100, 100, 100, 0),
        )
    elif size == "large":
        expected = _receipt
        inputs = (
            (0, 0, 0, False),
            (7, 1, 0, True),
            (8, 1, 0, True),
            (8, 1, 0, False),
            (4, 2, 1, True),
            (6, 0, 2, True),
            (9, 7, 0, True),
            (0, 1, 100, True),
        )
    else:
        raise ValueError(f"Unknown build size {size!r}")

    return _cases(inputs, expected)


def _cases(inputs, expected):
    cases = []
    for values in inputs:
        args = [str(v).lower() if isinstance(v, bool) else str(v) for v in values]
        cases.append([args, expected(*values)])
    return cases


def sample(size, seed):
    """Generate eight reproducible cases separate from both fixed sets."""
    if type(seed) is not int or not 1 <= seed <= 999999:
        raise ValueError("Seed must be an integer from 1 to 999999")
    rng = random.Random(seed)
    pick = rng.randint
    inputs = []
    if size == "small":
        towns = rng.sample((
            "Red Rock", "Fairmont", "Lake Hazel", "Maple Falls", "Newford", "Fox Mill",
            "Westland", "Oak Hill", "Eastport", "Sunnyside", "Woodland", "Bayview",
        ), 8)
        # Include both rain bands on either side of the wind cutoff.
        for wind in ((0, 39), (40, 100)):
            for rain in ((0, 59), (60, 100)):
                for _ in range(2):
                    inputs.append((towns.pop(), pick(*wind), pick(*rain)))
        return _cases(inputs, _weather)

    if size == "medium":
        names = rng.sample((
            "Ada", "Ben", "Cora May", "Drew", "Eli", "Farah", "Gus", "Hui",
            "Ines", "Jin Ho", "Ken", "Luz",
        ), 8)
        for _ in range(2):
            # Cover each group twice. Vary which subject needs review.
            scores = [pick(0, 100) for _ in range(3)]
            inputs.append((names.pop(), *scores, pick(0, 5)))
            scores = [pick(0, 39), pick(40, 100), pick(40, 100)]
            rng.shuffle(scores)
            inputs.append((names.pop(), *scores, pick(6, 8)))
            for low, high in ((40, 79), (80, 100)):
                scores = [pick(low, high) for _ in range(3)]
                inputs.append((names.pop(), *scores, pick(6, 8)))
        return _cases(inputs, _placement)

    if size == "large":
        # These disjoint ranges avoid the fixed orders. Try a small purchase
        # and one shortage per product with and without a membership.
        for member in (False, True):
            inputs.append((pick(2, 3), pick(0, 1), pick(0, 1), member))
            inputs.append((pick(12, 99), pick(0, 3), pick(0, 2), member))
            inputs.append((pick(0, 8), pick(6, 100), 3, member))
            inputs.append((pick(0, 8), pick(0, 5), pick(5, 99), member))
        return _cases(inputs, _receipt)

    raise ValueError(f"Unknown build size {size!r}")
