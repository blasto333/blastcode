"""Everyday training activities with integer inputs from 0 through 20."""


def weekdays(days):
    return sum(day % 7 < 5 for day in range(days))


def stamps(days, cap):
    return sum(min(day, cap) for day in range(1, days + 1))


def socks(red, blue):
    return red % 2 + blue % 2


def ribbon(inches):
    strips = 0
    while inches >= strips + 1:
        strips += 1
        inches -= strips
    return strips


def quilt(rows, columns):
    return sum((row + column) % 2 == 0
               for row in range(rows) for column in range(columns))


def pool(arrival, duration):
    return sum(9 <= hour < 17 for hour in range(arrival, arrival + duration))


def fruit(plums, pears):
    bags = min(plums // 2, pears)
    return plums + pears - 3 * bags


def fine(days):
    return sum(1 if day <= 7 else 3 for day in range(3, days + 1))


ACTIVITIES = (
    (
        "act_weekdays", ("days",),
        "A cafe opens Monday through Friday. Starting on a Monday, return how "
        "many of the given days the cafe opens.",
        weekdays,
    ),
    (
        "act_stamps", ("days", "cap"),
        "Earn one stamp on day one, two on day two and so on. Apply the daily "
        "cap even on day one. Return the total stamps earned over all days.",
        stamps,
    ),
    (
        "act_socks", ("red", "blue"),
        "Pair red socks with red socks and blue socks with blue socks. "
        "Return how many socks remain after making as many pairs as possible.",
        socks,
    ),
    (
        "act_ribbon", ("inches",),
        "Cut a ribbon into strips of 1 inch, then 2 inches, then 3 and so on. "
        "Return how many whole strips fit in the given length in inches.",
        ribbon,
    ),
    (
        "act_quilt", ("rows", "columns"),
        "A quilt starts with a red patch at the top left. Red and blue alternate "
        "across rows and down columns. Return the number of red patches.",
        quilt,
    ),
    (
        "act_pool", ("arrival", "duration"),
        "A pool party runs from hour 9 to hour 17. Given the arrival hour and "
        "visit duration in hours, return the hours spent at the party.",
        pool,
    ),
    (
        "act_fruit", ("plums", "pears"),
        "Each snack bag takes two plums and one pear. Return the total pieces "
        "of fruit left after filling as many bags as possible.",
        fruit,
    ),
    (
        "act_fine", ("days",),
        "The first two late days are free. Each of the next five days costs "
        "1 coin. Each later day costs 3 coins. Return the total fine in coins.",
        fine,
    ),
)
