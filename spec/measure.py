"""Run local Python examples on a plan from check.mjs, without the answers."""

import json
import re
import sys
from contextlib import closing


def remaining(guests):
    return 5 - guests


def tour_seats(guests, assigned, riding):
    if riding > assigned:
        raise ValueError("More guides are riding than assigned.")
    return guests + riding


def price(cents, pct):
    return cents * (100 - pct) // 100


def total(price, quantity):
    return price * quantity


def lookup(item):
    catalog = {1: 500, 2: 0}
    return catalog.get(item, {"missing": True})


def attendance(action, guests):
    return {"guests": {"check-in": guests + 1, "undo": guests - 1, "reset": 0}[action]}


def change_quantity(action, price, quantity, count=0):
    items = {"add": quantity + count, "remove": quantity - count, "clear": 0}[action]
    return {"price": price, "quantity": items}


def latest_price(db, item):
    row = db.execute(
        "SELECT cents FROM prices WHERE item = ? ORDER BY change_id DESC LIMIT 1",
        (item,),
    ).fetchone()
    if row is None:
        return {"missing": True}
    value = row[0]
    if type(value) is not int or not cents["min"] <= value <= cents["max"]:
        raise ValueError("Invalid price in SQLite.")
    return value


def measure_sqlite(plan):
    try:
        import sqlite3
    except ImportError as error:
        raise ValueError("This Python build lacks SQLite support.") from error

    try:
        with closing(sqlite3.connect(":memory:")) as db:
            # The glaze used to cost two dollars. Only its latest price applies.
            db.execute("CREATE TABLE prices (change_id INTEGER PRIMARY KEY, item INTEGER, cents INTEGER)")
            db.executemany("INSERT INTO prices VALUES (?, ?, ?)", [(1, 2, 200), (2, 2, 0), (3, 1, 500)])
            db.commit()
            db.execute("PRAGMA query_only = ON")
            return measure(plan, db)
    except sqlite3.Error as error:
        raise ValueError("SQLite lookup failed.") from error


# The Python programs declare their own limits. A plan cannot change them.
seats = {"min": 0, "max": 5}
cents = {"min": 0, "max": 4294967295}
cart = {
    "price": {"min": 0, "max": 65535, "unit": "cents"},
    "quantity": {"min": 0, "max": 65535, "unit": "items"},
}
guides = {"min": 0, "max": 2, "unit": "guides"}
operations = {
    "room.seats.v1": (2, remaining, {"guests": seats}, seats),
    "tour.riders.seats.v1": (
        2, tour_seats,
        {"guests": {"min": 0, "max": 4, "unit": "guests"}, "assigned": guides, "riding": guides},
        {"min": 0, "max": 6, "unit": "seats"},
    ),
    "shop.price.v1": (2, price, {"cents": cents, "pct": {"min": 0, "max": 100}}, cents),
    "cart.total.v1": (2, total, cart, {**cents, "unit": "cents"}),
    "catalog.price.v1": (
        3, lookup,
        {"item": {"min": 1, "max": 3, "unit": "item-id"}},
        {**cents, "unit": "cents", "allowMissing": True},
    ),
}
count = {"count": {"min": 1, "max": 10, "unit": "items"}}
workflows = {
    "room.check-in.v1": (
        {"guests": {**seats, "unit": "guests"}},
        {"check-in": {}, "undo": {}, "reset": {}},
        {**seats, "unit": "seats"}, attendance, remaining,
    ),
    "cart.line.v1": (
        {"price": {"min": 0, "max": 1000, "unit": "cents"},
         "quantity": {"min": 0, "max": 10, "unit": "items"}},
        {"add": count, "remove": count, "clear": {}},
        {"min": 0, "max": 10000, "unit": "cents"}, change_quantity, total,
    ),
}


def fields(data, names):
    if not isinstance(data, dict) or data.keys() != set(names):
        raise ValueError("Unexpected fields in the plan.")


def check_id(name, seen):
    if not isinstance(name, str) or not re.fullmatch("[a-z][a-z0-9_-]{0,47}", name) or name in seen:
        raise ValueError("Check case IDs.")
    seen.add(name)


def check_values(values, ranges):
    fields(values, ranges)
    for key, bounds in ranges.items():
        if type(values[key]) is not int or not bounds["min"] <= values[key] <= bounds["max"]:
            raise ValueError("Check the case inputs or state.")


def measure_flow(plan):
    fields(plan, ["version", "operation", "revision", "state", "actions", "output", "cases"])
    operation = plan["operation"]
    if not isinstance(operation, str) or operation not in workflows:
        raise ValueError("Unsupported workflow.")
    bounds, actions, output, advance, calculate = workflows[operation]
    header = {"version": 4, "operation": operation, "revision": 1,
              "state": bounds, "actions": actions, "output": output}
    if any(plan[key] != value for key, value in header.items()):
        raise ValueError("Check the workflow revision, actions, limits and units.")
    cases = plan["cases"]
    if not isinstance(cases, list) or not 1 <= len(cases) <= 16:
        raise ValueError("Provide 1 to 16 cases.")
    results = []
    seen = set()
    paths = []
    for case in cases:
        fields(case, ["id", "initial", "steps"])
        check_id(case["id"], seen)
        state = case["initial"]
        check_values(state, bounds)
        if not isinstance(case["steps"], list) or not 1 <= len(case["steps"]) <= 32:
            raise ValueError("Provide 1 to 32 steps.")
        # Dict equality ignores field order, while list equality preserves action order.
        path = (state, case["steps"])
        if path in paths:
            raise ValueError("Repeated workflow path.")
        paths.append(path)
        result = {"id": case["id"], "initial": state, "actual": calculate(**state), "steps": []}
        for step in case["steps"]:
            fields(step, ["action", "inputs"])
            action, inputs = step["action"], step["inputs"]
            if not isinstance(action, str) or action not in actions:
                raise ValueError("Unsupported action.")
            check_values(inputs, actions[action])
            # Each transition returns a new state, preserving earlier observations.
            state = advance(action, **state, **inputs)
            check_values(state, bounds)
            result["steps"].append({"action": action, "inputs": inputs,
                                    "state": state, "actual": calculate(**state)})
        results.append(result)
    return {**header, "target": "python", "results": results}


def measure(plan, db=None):
    if db is None and isinstance(plan, dict) and plan.get("version") == 4:
        return measure_flow(plan)
    fields(plan, ["version", "operation", "revision", "inputs", "output", "cases"])
    revision = plan["revision"]
    operation = plan["operation"]
    if not isinstance(operation, str) or operation not in operations:
        raise ValueError("Unsupported operation.")
    version, calculate, inputs, output = operations[operation]
    if plan["version"] != version or type(revision) is not int or not 1 <= revision <= 4294967295:
        raise ValueError("Check the plan version and revision.")
    if db is not None and (operation != "catalog.price.v1" or revision != 1):
        raise ValueError("SQLite only supports catalog.price.v1 revision 1.")
    target = "python" if db is None else "sqlite"
    if plan["inputs"] != inputs or plan["output"] != output:
        name = "Python" if db is None else "SQLite"
        raise ValueError(f"Check the {name} input and output names, limits and units.")

    cases = plan["cases"]
    if not isinstance(cases, list) or not 1 <= len(cases) <= 64:
        raise ValueError("Provide 1 to 64 cases.")
    results = []
    seen_ids = set()
    seen_inputs = set()
    for case in cases:
        fields(case, ["id", "inputs"])
        name = case["id"]
        check_id(name, seen_ids)
        values = case["inputs"]
        check_values(values, inputs)
        args = tuple(values[key] for key in inputs)
        if args in seen_inputs:
            raise ValueError("Repeated case inputs.")
        seen_inputs.add(args)
        actual = calculate(**values) if db is None else latest_price(db, **values)
        results.append({"id": name, "inputs": values, "actual": actual})
    return {
        "version": version, "operation": operation, "revision": revision, "target": target,
        "inputs": inputs, "output": output, "results": results,
    }


def read_object(pairs):
    data = dict(pairs)
    if len(data) != len(pairs):
        raise ValueError("Duplicate key in plan.")
    # Python treats True as 1 and False as 0 during range comparisons.
    for key, value in pairs:
        if (key == "allowMissing") != (type(value) is bool):
            raise ValueError("Only allowMissing takes a boolean.")
    return data


def unsigned(token):
    if not token.isdecimal():
        raise ValueError("Use unsigned integers.")
    return int(token)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--sqlite"]):
        sys.exit("Usage: python3 -I spec/measure.py [--sqlite]")
    runner = measure_sqlite if sys.argv[1:] else measure
    try:
        raw = sys.stdin.buffer.read(65537)
        if len(raw) > 65536:
            raise ValueError("Plan too large.")
        plan = json.loads(raw.decode("utf-8"), object_pairs_hook=read_object,
                          parse_int=unsigned, parse_float=unsigned, parse_constant=unsigned)
    except (ValueError, RecursionError):
        sys.exit("Use the original JSON plan from check.mjs.")
    try:
        print(json.dumps(runner(plan), separators=(",", ":")))
    except ValueError as error:
        sys.exit(str(error))
