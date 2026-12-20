"""Extra scoring cases derived from the written policies, independent of the Blasto programs."""
import random


def _playbill(title, minutes):
    note = "With a break" if minutes >= 90 else "No break"
    return [[title, str(minutes)], f"{title.strip()} ({minutes} min)\n{note}"]


def _episode(parts, seconds, pause):
    silence = max(0, parts - 1) * pause
    total = parts * seconds + silence
    return [[str(parts), str(seconds), str(pause)], f"Silence {silence} s\nEpisode {total} s"]


def _transfer(arrival, departure, wait, suitcase):
    args = [str(arrival), str(departure), str(wait), str(suitcase).lower()]
    if not (1 <= arrival <= 12 and 1 <= departure <= 12):
        return [args, "Check the platform"]

    needed = 3 if suitcase else 1
    direction = "Stay here"
    if departure != arrival:
        needed += 3 + 2 * abs(departure - arrival)
        direction = "Higher numbers" if departure > arrival else "Lower numbers"

    margin = wait - needed
    timing = "Just enough time"
    if margin:
        label = "Spare" if margin > 0 else "Short"
        timing = f"{label} {abs(margin)} min"
    return [args, f"Platform {arrival} to {departure}\n{direction}\nAllow {needed} min\n{timing}"]


def repair(size):
    """Return fresh [arguments, expected output] pairs for the requested project."""
    if size == "small":
        return [_playbill(title, minutes) for title, minutes in (
            ("Preview", 0), ("Solo", 1), ("Two  Roads", 88), ("  Fog", 89),
            ("Café Noir ", 90), ("Seaside", 91), ("Act II", 105), ("The Crossing", 180),
        )]
    if size == "medium":
        return [_episode(*args) for args in (
            (0, 10, 4), (1, 1, 9), (2, 0, 4), (2, 5, 0),
            (3, 1, 6), (5, 12, 3), (8, 15, 2), (12, 60, 5),
        )]
    if size == "large":
        return [_transfer(*args) for args in (
            (12, 12, 0, True), (1, 1, 4, False), (12, 7, 16, True), (2, 4, 7, False),
            (6, 2, 15, True), (3, 9, 16, False), (13, 2, 20, False), (12, 0, 30, True),
        )]
    raise ValueError("Unknown project size")


def sample(size, seed):
    """Generate eight repeatable cases outside the two fixed sets."""
    if type(seed) is not int or not 1 <= seed <= 999999:
        raise ValueError("Expected an integer seed from 1 to 999999")
    rng = random.Random(seed)
    if size == "small":
        # All titles are new. Always check the rule on both sides of 90.
        titles = rng.sample(("Apple Tree", "Broken Clock", "Mist", "New Shoes", "Market Day",
                             "Harbor", "The Gift", "Cats", "Paper Boat", "Noon"), 8)
        minutes = [89, 90, 91, *rng.sample(range(89), 2), *rng.sample(range(92, 181), 3)]
        return [_playbill(title, length) for title, length in zip(titles, minutes, strict=True)]
    if size == "medium":
        # Longer segments separate this set from all fixed cases (up to 60 seconds).
        seconds = rng.sample(range(61, 121), 8)
        parts = [0, 1, *rng.sample(range(2, 17), 6)]
        pauses = [rng.randint(1, 12) for _ in range(7)] + [0]
        return [_episode(*args) for args in zip(parts, seconds, pauses, strict=True)]
    if size == "large":
        # The fixed cases have no trips across 7, 9 or 10 gaps. Test each
        # in both directions, with a minute to spare, just enough, or short.
        cases = []
        margins = [-1, 0, 1] * 2
        rng.shuffle(margins)
        for gap in (7, 9, 10):
            low = rng.randint(1, 12 - gap)
            high = low + gap
            for start, end in ((low, high), (high, low)):
                bag = rng.choice((True, False))
                wait = 2 * gap + 3 + (3 if bag else 1) + margins.pop()
                cases.append(_transfer(start, end, wait, bag))
        # Existing same-platform waits are at most four minutes.
        for station in rng.sample(range(1, 13), 2):
            cases.append(_transfer(station, station, rng.randint(5, 15), rng.choice((True, False))))
        return cases
    raise ValueError("Unknown project size")
