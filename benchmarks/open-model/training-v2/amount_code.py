"""Blasto statements for the first calculation in each amount lesson."""

AMOUNT_CODE = {
    "amt_parking": (
        "const result = hours <= 2 ? hours * 3 : 6 + (hours - 2);"
    ),
    "amt_lift": (
        "const floors = end >= start ? end - start : start - end;\n"
        "const result = floors * 3;"
    ),
    "amt_ribbon": (
        "const result = strips > 0 && length > 0 ? strips * length - (strips - 1) : 0;"
    ),
    "amt_coins": (
        "const result = players === 0 ? coins : coins % players;"
    ),
    "amt_cards": (
        "const points = red + blue;\n"
        "const result = red === blue ? points * 2 : points;"
    ),
    "amt_practice": (
        "let minutes: u32 = 0;\n"
        "for (let day = 1; day <= days; day++) {\n"
        "    const daily = day < 5 ? day : 5;\n"
        "    minutes = minutes + daily;\n"
        "}\n"
        "const result = minutes;"
    ),
    "amt_crop": (
        "const side = width < height ? width : height;\n"
        "const result = width * height - side * side;"
    ),
    "amt_cooler": (
        "const cooling = reading > 8 ? reading - 8 : 0;\n"
        "const result = reading < 4 ? 4 - reading : cooling;"
    ),
    "amt_beads": (
        "const result = beads > 0 && beads % 2 === 0 ? beads - 1 : beads;"
    ),
    "amt_receipt": (
        "const tens = (cents + 5) / 10;\n"
        "const result = tens * 10;"
    ),
    "amt_hike": (
        "const walking = flat * 2 + steep * 3;\n"
        "const result = flat > 0 && steep > 0 ? walking + 5 : walking;"
    ),
    "amt_meal": (
        "const ready = rice + 3;\n"
        "const result = soup > ready ? soup : ready;"
    ),
}
