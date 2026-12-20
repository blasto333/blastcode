"""Blasto statements that prepare the result for a training adjustment."""

ACTIVITY_CODE = {
    "act_weekdays": """let open_days = 0;
for (let day = 0; day < days; day++) {
    if (day % 7 < 5) {
        open_days = open_days + 1;
    }
}
const result = open_days;""",

    "act_stamps": """let stamps = 0;
for (let day = 1; day <= days; day++) {
    const earned = day < cap ? day : cap;
    stamps = stamps + earned;
}
const result = stamps;""",

    "act_socks": """const result = red % 2 + blue % 2;""",

    "act_ribbon": """let ribbon_left = inches;
let strip_count = 0;
for (let strip_size = 1; strip_size <= inches; strip_size++) {
    if (ribbon_left >= strip_size) {
        ribbon_left = ribbon_left - strip_size;
        strip_count = strip_count + 1;
    }
}
const result = strip_count;""",

    "act_quilt": """let red_count = 0;
for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
        if ((row + column) % 2 === 0) {
            red_count = red_count + 1;
        }
    }
}
const result = red_count;""",

    "act_pool": """const departure = arrival + duration;
let party_hours = 0;
for (let hour = arrival; hour < departure; hour++) {
    if (hour >= 9 && hour < 17) {
        party_hours = party_hours + 1;
    }
}
const result = party_hours;""",

    "act_fruit": """const plum_sets = plums / 2;
const bags = plum_sets < pears ? plum_sets : pears;
const result = plums + pears - 3 * bags;""",

    "act_fine": """let fine = 0;
for (let day = 3; day <= days; day++) {
    if (day <= 7) {
        fine = fine + 1;
    } else {
        fine = fine + 3;
    }
}
const result = fine;""",
}
