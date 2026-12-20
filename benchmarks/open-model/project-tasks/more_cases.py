"""Extra evaluation inputs and independent expected outputs for the build tasks."""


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

    cases = []
    for values in inputs:
        args = [str(v).lower() if isinstance(v, bool) else str(v) for v in values]
        cases.append([args, expected(*values)])
    return cases
