"""Blasto statements for the first calculation in each amount lesson."""

AMOUNT_CODE = {
    "amt_parking": (
        "let result = if hours <= 2 { hours * 3 } else { 6 + (hours - 2) };"
    ),
    "amt_lift": (
        "let floors = if end >= start { end - start } else { start - end };\n"
        "let result = floors * 3;"
    ),
    "amt_ribbon": (
        "let result = if strips > 0 && length > 0 { strips * length - (strips - 1) } else { 0 };"
    ),
    "amt_coins": (
        "let result = if players == 0 { coins } else { coins % players };"
    ),
    "amt_cards": (
        "let points = red + blue;\n"
        "let result = if red == blue { points * 2 } else { points };"
    ),
    "amt_practice": (
        "let mut minutes: u32 = 0;\n"
        "for day in 1..=days {\n"
        "    let daily = if day < 5 { day } else { 5 };\n"
        "    minutes = minutes + daily;\n"
        "}\n"
        "let result = minutes;"
    ),
    "amt_crop": (
        "let side = if width < height { width } else { height };\n"
        "let result = width * height - side * side;"
    ),
    "amt_cooler": (
        "let cooling = if reading > 8 { reading - 8 } else { 0 };\n"
        "let result = if reading < 4 { 4 - reading } else { cooling };"
    ),
    "amt_beads": (
        "let result = if beads > 0 && beads % 2 == 0 { beads - 1 } else { beads };"
    ),
    "amt_receipt": (
        "let tens = (cents + 5) / 10;\n"
        "let result = tens * 10;"
    ),
    "amt_hike": (
        "let walking = flat * 2 + steep * 3;\n"
        "let result = if flat > 0 && steep > 0 { walking + 5 } else { walking };"
    ),
    "amt_meal": (
        "let ready = rice + 3;\n"
        "let result = if soup > ready { soup } else { ready };"
    ),
}
