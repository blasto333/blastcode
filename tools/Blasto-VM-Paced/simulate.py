"""One week of synthetic work under a weekly and a five-hour limit. No account I/O."""
from pathlib import Path
from types import ModuleType

src = Path(__file__).resolve().with_name("pace.py")
pace = ModuleType("pace")
exec(compile(src.read_bytes(), str(src), "exec"), pace.__dict__)


def week(job_cost, short_cost, initial=0):
    # For reproducibility all inputs use hundredths of one percentage point.
    end, interval = 604800, 18000
    now, short_end = 1, interval
    weekly, short, jobs, state = initial, 0, 0, None
    while now < end and jobs < 100:
        if now >= short_end:
            short_end = (now // interval + 1) * interval
            short = 0
        data = dict(accountId="fictional", ordinaryUsageAllowed=True, rateLimits=dict(
            credits=dict(hasCredits=False, unlimited=False), planType="plus",
            primary=dict(usedPercent=short//100, windowDurationMins=300, resetsAt=short_end),
            secondary=dict(usedPercent=weekly//100, windowDurationMins=10080, resetsAt=end)))
        state, rows = pace.evaluate(data, state, now)
        take = min(6, 100-jobs, *(row["slots"] for row in rows))
        if not take:
            now += max(30, max(row["wait"] for row in rows))
            continue
        pace.book(state, rows, take)
        weekly += job_cost * take
        short += short_cost * take
        jobs += take
        assert max(weekly, short) <= 10000
        now += 600
        pace.finish(state, rows, take, now)
    return jobs, weekly / 100


if __name__ == "__main__":
    print("Simulated meters, maximum 100 tasks, 10 minutes per batch, 2 points reserved")
    for cost, short in [(50, 200), (100, 400), (150, 500), (200, 600), (300, 800), (400, 1000)]:
        for already in [0,6000]:
            jobs, used = week(cost, short, already)
            print(f"Start {already/100:g}% | weekly points/job {cost/100:g} | jobs {jobs} | end {used:g}%")
