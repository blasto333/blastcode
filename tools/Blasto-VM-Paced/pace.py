"""Forecast included Codex capacity. No I/O or access to credit balances."""
from hashlib import sha256
from math import ceil

WEEK = 7 * 24 * 60
SETTLE = 600

def check(ok, message="Unknown or incomplete Codex limits. No work started."):
    if not ok:
        raise ValueError(message)

def integer(x, low, high):
    return type(x) is int and low <= x <= high

def windows(response, now):
    """Use the generic Codex bucket only. No rate-limit reset or credit use."""
    check(isinstance(response, dict))
    check(response.get("ordinaryUsageAllowed") is True,
          "Ordinary included usage is not confirmed. Check the account before resuming.")
    account = response.get("accountId")
    check(isinstance(account, str) and 0 < len(account.strip()) < 512)
    default = response.get("rateLimits")
    check(isinstance(default, dict) and default.get("limitId") in (None, "codex"))
    buckets = response.get("rateLimitsByLimitId")
    snapshots = [default]
    if buckets is not None:
        check(isinstance(buckets, dict) and isinstance(buckets.get("codex"), dict))
        snapshots.append(buckets["codex"])
    confirmed = False
    normalized = None
    for snapshot in snapshots:
        check(snapshot.get("limitId") in (None, "codex"))
        check(snapshot.get("rateLimitReachedType") is None and
              (snapshot.get("spendControlReached") is None or snapshot["spendControlReached"] is False),
              "The account reports a limit. Wait for an updated allowance.")
        check(snapshot.get("individualLimit") is None, "A separate spend limit requires owner review.")
        credit = snapshot.get("credits")
        if credit is not None:
            confirmed = True
            check(isinstance(credit, dict) and type(credit.get("hasCredits")) is bool
                  and credit.get("unlimited") is False,
                  "Credit capacity or billing status is ambiguous. Check included-only access.")
        plan = snapshot.get("planType")
        check(plan in ("free", "go", "plus", "pro", "prolite", "promax"),
              "This manager needs a supported personal plan with included usage.")
        rows = {}
        for label in ("primary", "secondary"):
            w = snapshot.get(label)
            if w is None:
                continue
            check(isinstance(w, dict))
            duration, used, end = (w.get(k) for k in ("windowDurationMins", "usedPercent", "resetsAt"))
            check(integer(duration, 1, WEEK) and integer(used, 0, 100) and
                  integer(end, now + 1, now + duration * 60 + 60) and str(duration) not in rows)
            rows[str(duration)] = (used, end)
        check(str(WEEK) in rows, "No verified weekly window. Check Codex usage before running.")
        check(normalized is None or normalized == (plan, rows), "Conflicting Codex usage readings.")
        normalized = (plan, rows)
    check(confirmed, "No verified credit status. Check the account settings.")
    return sha256((plan + "\0" + account).encode()).hexdigest(), rows

def evaluate(response, history, now, reserve=2):
    """Plan the next wave against both actual usage and outstanding forecasts."""
    check(integer(reserve, 1, 25))
    key, rows = windows(response, now)
    if history is None:
        history = {"account": key, "at": now, "windows": {}}
    check(isinstance(history, dict) and history.get("account") == key,
          "The Codex account or plan changed. Review the existing queue.")
    check(integer(history.get("at"), 0, now) and isinstance(history.get("windows"), dict))
    old = history["windows"]
    check(not old or rows.keys() == old.keys(), "Usage windows changed. Review before resuming.")
    saved = {"account": key, "at": now, "windows": {}}
    decisions = []
    for name in sorted(rows, key=int):
        duration = int(name)
        used, end = rows[name]
        prev = old.get(name)
        costs, waves = [], []
        # On first use, spread the remaining balance over the remaining
        # time. Preserve catch-up capacity if the account is behind pace.
        anchor, initial = now, used
        if name in old:
            check(isinstance(prev, dict) and integer(prev.get("end"), 1, 10**11)
                  and integer(prev.get("used"), 0, 100)
                  and isinstance(prev.get("waves"), list) and len(prev["waves"]) <= 100
                  and isinstance(prev.get("costs"), list) and len(prev["costs"]) <= 8
                  and all(integer(v, 1, 100) for v in prev["costs"]))
            reset = prev["end"] != end
            if reset:
                check(prev["end"] <= now < end, "Unexpected reset timestamp. Verify the usage window.")
            else:
                anchor, initial = prev.get("anchor"), prev.get("initial")
                check(integer(anchor, 0, history["at"]) and integer(initial, 0, prev["used"]))
                costs = prev["costs"][:]
                check(used >= prev["used"], "Usage went backwards. Wait for a consistent reading.")
            # Attribute new usage to outstanding waves without releasing a full
            # reservation on the first partial update. Preserve unfinished
            # reservations if a reset occurs while workers are still running.
            delta = used if reset else used - prev["used"]
            # One rounded point can cover multiple small completed jobs.
            # Settle them together only after the delay AND a positive movement
            # since those waves were booked. Never age away a flat meter.
            advanced = delta > 0 and not reset
            count = 0
            for wave in prev["waves"]:
                check(isinstance(wave, list) and len(wave) == 4)
                points, jobs, finished, seen = wave
                check(integer(points, 1, 100) and integer(jobs, 1, 6) and
                      integer(finished, 0, now) and integer(seen, 0, points-1))
                if reset and finished and finished + SETTLE <= prev["end"]:
                    continue
                count += jobs
                if reset:
                    seen = 0
                amount = min(delta, points - seen)
                seen += amount
                delta -= amount
                if seen == points or (finished and now >= finished + SETTLE and (seen or advanced)):
                    if seen:
                        costs.append(ceil(seen / jobs))
                else:
                    waves.append([points, jobs, finished, seen])
            if delta and count:
                # Extra usage may come from another session. Do not assume it
                # will disappear. Charge the full increase to this estimate.
                costs.append(ceil((used if reset else used - prev["used"]) / count))
            costs = costs[-8:]
        debt = sum(points - seen for points, _, _, seen in waves)
        check(debt <= 100)
        base = 2 if duration == WEEK else 5
        cost = max(costs, default=base)
        if costs:
            cost = min(100, cost + 1)
        left = max(0, 100 - reserve - used - debt)
        seconds = end - now
        cap = 100 - reserve
        span = duration * 60
        elapsed = max(0, span - seconds)
        # For the shorter window, avoid postponing work beyond the weekly
        # reset if the short window happens to run later.
        goal = min(end, rows[str(WEEK)][1])
        check(goal > anchor)
        budget = max(0, cap - initial)
        target = max(cap * elapsed // span,
                     initial + budget * (now - anchor) // (goal - anchor))
        due = max(0, target + cost - used - debt) // cost
        capacity = left // cost  # owner-approved: allow the usable balance within ~1 day
        if seconds <= 60:
            capacity = 0
        wait = 0
        if seconds <= 60:
            wait = seconds + 1
        elif not capacity:
            wait = seconds + 1
            if left >= cost:
                # The first of the two pacing lines to reach the latest debit
                # makes another estimated job due.
                wait = max(1, min(ceil((used + debt) * span / cap) - elapsed,
                                  anchor + ceil((used + debt - initial) * (goal - anchor) / budget) - now))
            if waves:
                wait = min(wait, SETTLE)
        saved["windows"][name] = dict(used=used, end=end, costs=costs, waves=waves, anchor=anchor, initial=initial)
        decisions.append(dict(minutes=duration, used=used, end=end, debt=debt,
                              cost=cost, slots=capacity, wait=wait))
    return saved, decisions


def book(saved, decisions, count):
    """Persist this reservation before invoking even one worker."""
    check(integer(count, 1, 6) and all(r["slots"] >= count for r in decisions))
    for row in decisions:
        record = saved["windows"][str(row["minutes"])]
        record["waves"].append([count * row["cost"], count, 0, 0])


def finish(saved, decisions, started, now):
    """Only reconcile a clean exit with a known number of new job folders."""
    check(integer(now, saved["at"], 10**11))
    for row in decisions:
        waves = saved["windows"][str(row["minutes"])]["waves"]
        check(integer(started, 0, waves[-1][1]))
        waves.pop()
        if started:
            waves.append([started * row["cost"], started, now, 0])
    saved["at"] = now
