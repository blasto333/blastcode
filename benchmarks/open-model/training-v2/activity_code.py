"""Blasto statements that prepare the result for a training adjustment."""

ACTIVITY_CODE = {
    "act_weekdays": """let mut open_days = 0;
for day in 0..days {
    if day % 7 < 5 {
        open_days = open_days + 1;
    }
}
let result = open_days;""",

    "act_stamps": """let mut stamps = 0;
for day in 1..=days {
    let earned = if day < cap { day } else { cap };
    stamps = stamps + earned;
}
let result = stamps;""",

    "act_socks": """let result = red % 2 + blue % 2;""",

    "act_ribbon": """let mut ribbon_left = inches;
let mut strip_count = 0;
for strip_size in 1..=inches {
    if ribbon_left >= strip_size {
        ribbon_left = ribbon_left - strip_size;
        strip_count = strip_count + 1;
    }
}
let result = strip_count;""",

    "act_quilt": """let mut red_count = 0;
for row in 0..rows {
    for column in 0..columns {
        if (row + column) % 2 == 0 {
            red_count = red_count + 1;
        }
    }
}
let result = red_count;""",

    "act_pool": """let departure = arrival + duration;
let mut party_hours = 0;
for hour in arrival..departure {
    if hour >= 9 && hour < 17 {
        party_hours = party_hours + 1;
    }
}
let result = party_hours;""",

    "act_fruit": """let plum_sets = plums / 2;
let bags = if plum_sets < pears { plum_sets } else { pears };
let result = plums + pears - 3 * bags;""",

    "act_fine": """let mut fine = 0;
for day in 3..=days {
    if day <= 7 {
        fine = fine + 1;
    } else {
        fine = fine + 3;
    }
}
let result = fine;""",
}
