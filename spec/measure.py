"""Run local Python examples on a plan from check.mjs, without the answers."""

import json
import re
import sys


def remaining(guests):
    return 5 - guests


def price(cents, pct):
    return cents * (100 - pct) // 100


def total(price, quantity):
    return price * quantity


def lookup(item):
    catalog = {1: 500, 2: 0}
    return catalog.get(item, {"missing": True})


# The Python programs declare their own limits. A plan cannot change them.
seats = {"min": 0, "max": 5}
cents = {"min": 0, "max": 4294967295}
cart = {
    "price": {"min": 0, "max": 65535, "unit": "cents"},
    "quantity": {"min": 0, "max": 65535, "unit": "items"},
}
operations = {
    "room.seats.v1": (2, remaining, {"guests": seats}, seats),
    "shop.price.v1": (2, price, {"cents": cents, "pct": {"min": 0, "max": 100}}, cents),
    "cart.total.v1": (2, total, cart, {**cents, "unit": "cents"}),
    "catalog.price.v1": (
        3, lookup,
        {"item": {"min": 1, "max": 3, "unit": "item-id"}},
        {**cents, "unit": "cents", "allowMissing": True},
    ),
}


def fields(data, names):
    if not isinstance(data, dict) or data.keys() != set(names):
        raise ValueError("Unexpected fields in the plan.")


def measure(plan):
    fields(plan, ["version", "operation", "revision", "inputs", "output", "cases"])
    revision = plan["revision"]
    operation = plan["operation"]
    if not isinstance(operation, str) or operation not in operations:
        raise ValueError("Unsupported operation.")
    version, calculate, inputs, output = operations[operation]
    if plan["version"] != version or type(revision) is not int or not 1 <= revision <= 4294967295:
        raise ValueError("Check the plan version and revision.")
    if plan["inputs"] != inputs or plan["output"] != output:
        raise ValueError("Check the Python input and output names, limits and units.")

    cases = plan["cases"]
    if not isinstance(cases, list) or not 1 <= len(cases) <= 64:
        raise ValueError("Provide 1 to 64 cases.")
    results = []
    seen_ids = set()
    seen_inputs = set()
    for case in cases:
        fields(case, ["id", "inputs"])
        name = case["id"]
        if not isinstance(name, str) or not re.fullmatch("[a-z][a-z0-9_-]{0,47}", name) or name in seen_ids:
            raise ValueError("Check case IDs.")
        seen_ids.add(name)
        values = case["inputs"]
        fields(values, inputs)
        for key, bounds in inputs.items():
            if type(values[key]) is not int or not bounds["min"] <= values[key] <= bounds["max"]:
                raise ValueError("Check the case inputs.")
        args = tuple(values[key] for key in inputs)
        if args in seen_inputs:
            raise ValueError("Repeated case inputs.")
        seen_inputs.add(args)
        actual = calculate(**values)
        results.append({"id": name, "inputs": values, "actual": actual})
    return {
        "version": version, "operation": operation, "revision": revision, "target": "python",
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
    try:
        raw = sys.stdin.buffer.read(65537)
        if len(raw) > 65536:
            raise ValueError("Plan too large.")
        plan = json.loads(raw.decode("utf-8"), object_pairs_hook=read_object,
                          parse_int=unsigned, parse_float=unsigned, parse_constant=unsigned)
    except (ValueError, RecursionError):
        sys.exit("Use the original JSON plan from check.mjs.")
    try:
        print(json.dumps(measure(plan), separators=(",", ":")))
    except ValueError as error:
        sys.exit(str(error))
