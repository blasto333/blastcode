"""Follow-up lessons for a result from 0 to 5000 and an extra input k from 0 to 20."""


def gifts(result, k):
    for _ in range(k):
        result -= result // 2
    return result


def postage(result, k):
    full, rest = divmod(result, k + 1)
    return full * 3 + (2 if rest else 0)


def matches(result, k):
    players = result + k
    return players * (players - 1) // 2 if players else 0


def path(result, k):
    outside = result + 2 * k
    return outside * outside - result * result


def race(result, k):
    if not result or not k:
        return 0
    return min(2 * k - 1, 2 * result)


TEACHER_STEPS = (
    ("dial", "k",
     "A dial starts at 0 and wraps from 9 to 0. Move it forward result clicks, then k more. Give the final digit.",
     lambda result, k: (result + k) % 10),
    ("sale", "k",
     "An item costs result coins. If it costs at least k coins, halve the price and round up. Give the price to pay.",
     lambda result, k: (result + 1) // 2 if result >= k else result),
    ("panels", "k",
     "Number k fence panels in order starting at result. Count the panels with even numbers.",
     lambda result, k: sum((result + i) % 2 == 0 for i in range(k))),
    ("streak", "k",
     "Start with result points. Earn one point on day 1, two on day 2 and so on for k days. Give the final total.",
     lambda result, k: result + sum(range(1, k + 1))),
    ("gifts", "k",
     "Start with result beads. On each of k days, give away half the remaining beads, rounded down. Count the beads left.",
     gifts),
    ("digits", "k",
     "Add k to the result to get a parcel number. Add its four decimal digits, using leading zeros if needed.",
     lambda result, k: sum(int(digit) for digit in str(result + k))),
    ("postage", "k",
     "Pack result cards in envelopes holding k + 1 each. Charge 3 coins per full envelope and 2 for a partial one. Give total cost.",
     postage),
    ("tickets", "k",
     "Number tickets from 1 through result. Count those whose last decimal digit matches the last digit of k.",
     lambda result, k: len(range(k % 10 or 10, result + 1, 10))),
    ("matches", "k",
     "A club has result players and k newcomers. Count matches if each pair plays once. Fewer than two players means no games.",
     matches),
    ("league", "k",
     "Our score is result and our rivals score k. Higher wins. Give us 3 points for a win, 1 for a draw or 0 for a loss.",
     lambda result, k: 3 if result > k else 1 if result == k else 0),
    ("savings", "k",
     "Save result coins on day one. Save one fewer each day until you reach zero. Give the total saved over k days.",
     lambda result, k: sum(max(result - i, 0) for i in range(k))),
    ("path", "k",
     "A square lawn has side length result. A path of width k surrounds it, making a larger square. Give the path area alone.",
     path),
    ("rows", "k",
     "Seat result guests and one host in equal rows. Count row sizes from 1 through k that leave no one out.",
     lambda result, k: sum((result + 1) % size == 0 for size in range(1, k + 1))),
    ("rewards", "k",
     "Start at result points and earn k more. Count each new multiple of 5 reached, excluding the starting score.",
     lambda result, k: (result + k) // 5 - result // 5),
    ("stickers", "k",
     "Buy result stickers at k coins each. The first sticker is free. Give the cost, including zero for no stickers.",
     lambda result, k: (result - 1) * k if result else 0),
    ("race", "k",
     "Runners A and B need k and result steps. Take turns of one step, A first. Count steps until either finishes, zero if done.",
     race),
)
