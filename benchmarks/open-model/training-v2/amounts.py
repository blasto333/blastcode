"""Everyday quantities for training lessons. Each input ranges from 0 to 20."""

AMOUNTS = (
    (
        "amt_parking",
        ("hours",),
        "Parking costs 3 coins per hour for the first 2 hours and 1 coin per hour after that. "
        "Return the total cost for hours parked.",
        lambda hours: 3 * hours if hours <= 2 else 6 + (hours - 2),
    ),
    (
        "amt_lift",
        ("start", "end"),
        "An elevator goes from floor start to floor end. Floors are 3 meters apart. "
        "Return the distance traveled in meters.",
        lambda start, end: 3 * abs(end - start),
    ),
    (
        "amt_ribbon",
        ("strips", "length"),
        "Join strips of ribbon, each length cm long, with a 1 cm overlap at each join. "
        "Return the total length in cm, or zero if either input is zero.",
        lambda strips, length: strips * length - (strips - 1) if strips and length else 0,
    ),
    (
        "amt_coins",
        ("coins", "players"),
        "Divide coins equally among players, giving out as many whole coins as possible. "
        "Return the coins left over, or all coins if no one plays.",
        lambda coins, players: coins % players if players else coins,
    ),
    (
        "amt_cards",
        ("red", "blue"),
        "Add the values on the red and blue cards. If the values match, double the sum. "
        "Return the final score.",
        lambda red, blue: (red + blue) * (2 if red == blue else 1),
    ),
    (
        "amt_practice",
        ("days",),
        "Practice for 1 minute on day one. Add 1 minute each day until you reach 5 minutes per day, "
        "then stay at 5. Return total minutes over days.",
        lambda days: days * (days + 1) // 2 if days <= 5 else 15 + 5 * (days - 5),
    ),
    (
        "amt_crop",
        ("width", "height"),
        "Crop a photo of the given width and height in pixels to the largest square that fits. "
        "Return the number of pixels removed.",
        lambda width, height: width * height - min(width, height) ** 2,
    ),
    (
        "amt_cooler",
        ("reading",),
        "A cooler should stay between 4 and 8 degrees inclusive. Return the fewest degrees "
        "the temperature reading must change to be in range.",
        lambda reading: max(4 - reading, reading - 8, 0),
    ),
    (
        "amt_beads",
        ("beads",),
        "Make a necklace with one center bead and equal numbers on both sides. "
        "Return the most beads you can use, or zero if there are none.",
        lambda beads: beads if beads % 2 else max(0, beads - 1),
    ),
    (
        "amt_receipt",
        ("cents",),
        "Round a bill in cents to the nearest multiple of 10 cents. "
        "Round halfway amounts up. Return the rounded bill in cents.",
        lambda cents: 10 * ((cents + 5) // 10),
    ),
    (
        "amt_hike",
        ("flat", "steep"),
        "On a hike, allow 2 minutes per flat block and 3 per steep block. "
        "Add one 5-minute rest only if both kinds occur. Return total minutes.",
        lambda flat, steep: 2 * flat + 3 * steep + (5 if flat and steep else 0),
    ),
    (
        "amt_meal",
        ("soup", "rice"),
        "Start cooking soup and rice together. Inputs are cooking times in minutes. "
        "Rice then rests for 3 minutes. Return minutes until both are ready.",
        lambda soup, rice: max(soup, rice + 3),
    ),
)
