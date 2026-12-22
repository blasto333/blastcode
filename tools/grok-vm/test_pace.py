"""Deterministic virtual clocks and synthetic weekly and rolling allowances."""
import copy
from pathlib import Path
import unittest
from types import ModuleType
import json
import random

f = Path(__file__).resolve().with_name("pace.py")
p = ModuleType("pace")
exec(compile(f.read_bytes(), str(f), "exec"), p.__dict__)
T = 1800000000


def sample(short=20, weekly=25, a=900, b=3600):
    return dict(ordinaryUsageAllowed=True, accountId="synthetic-private",
                rateLimits=dict(planType="plus", limitId="codex",
                                credits=dict(hasCredits=False, unlimited=False),
                                primary=dict(windowDurationMins=300, usedPercent=short, resetsAt=T+a),
                                secondary=dict(windowDurationMins=10080, usedPercent=weekly, resetsAt=T+b)))


def plan(response, history=None, at=T, reserve=2):
    return p.evaluate(response, history, at, reserve)


def allowed(rows):
    return min(6, *(r["slots"] for r in rows))


class Cases(unittest.TestCase):
    def test_behind_ahead_and_start(self):
        self.assertEqual(allowed(plan(sample())[1]), 6)
        self.assertEqual(allowed(plan(sample(a=16900,b=603000))[1]), 1)
        self.assertEqual(allowed(plan(sample(0,0,18000,604800))[1]), 1)
        # The suggested delay actually unlocks the bottleneck at this pace.
        response=sample(30,30,17000,604700)
        h,rows=plan(response)
        p.book(h,rows,1)
        p.finish(h,rows,1,T+10)
        h,rows=plan(sample(32,32,17000,604700),h,T+15)
        self.assertEqual(allowed(rows),0)
        wait=max(r["wait"] for r in rows)
        self.assertGreater(wait, 0)
        w=response["rateLimits"]["secondary"]
        r=sample(0,32,35000,w["resetsAt"]-T)
        self.assertEqual(allowed(plan(r,h,T+15+wait)[1]),1)

    def test_both_limits_bind(self):
        for a,b,c in [(93,20,1),(20,96,1),(94,20,0),(20,97,0),(100,0,0),(0,100,0)]:
            self.assertEqual(allowed(plan(sample(a,b))[1]),c)
        self.assertEqual(allowed(plan(sample(94,97),reserve=1)[1]),1)
        self.assertEqual(allowed(plan(sample(94,97),reserve=2)[1]),0)
        self.assertRaises(ValueError, plan, sample(),None,T,0)
        self.assertRaises(ValueError, plan, sample(),None,T,26)

    def test_discover_by_duration(self):
        r=sample()
        s=r["rateLimits"]
        s["primary"],s["secondary"]=s["secondary"],s["primary"]
        self.assertEqual(plan(r),plan(sample()))
        s["secondary"]=None
        self.assertEqual([x["minutes"] for x in plan(r)[1]],[10080])
        self.assertRaises(ValueError,plan,r,plan(sample())[0])

    def test_incomplete_unsupported_or_chargeable(self):
        for field,value in [("planType","business"),("rateLimitReachedType","rate_limit_reached"),
                            ("spendControlReached",True),("individualLimit",{}),("limitId","unrelated"),
                            ("credits",None),("credits",dict(hasCredits=True,unlimited=False)),
                            ("credits",dict(hasCredits=False,unlimited=True)),("secondary",None)]:
            x=sample()
            x["rateLimits"][field]=value
            self.assertRaises(ValueError,plan,x)
        for field,value in [("accountId",""),("ordinaryUsageAllowed",None),("ordinaryUsageAllowed",1)]:
            x=sample()
            x[field]=value
            self.assertRaises(ValueError,plan,x)
        for field,value in [("usedPercent",True),("usedPercent",1.1),("usedPercent",-1),("usedPercent",101),
                            ("resetsAt", T), ("resetsAt",T+650000), ("windowDurationMins",60)]:
            x=sample()
            x["rateLimits"]["secondary"][field]=value
            self.assertRaises(ValueError,plan,x)

    def test_conflicting_buckets(self):
        r=sample()
        r["rateLimitsByLimitId"]={"codex":copy.deepcopy(r["rateLimits"])}
        self.assertEqual(plan(r),plan(sample()))
        r["rateLimits"]["secondary"]["usedPercent"]+=1
        self.assertRaises(ValueError,plan,r)

    def test_no_reuse_on_partial_update(self):
        h,rows=plan(sample())
        p.book(h,rows,6)
        self.assertNotIn("synthetic-private",json.dumps(h))
        h,rows=plan(sample(21,26),h,T+5)
        self.assertEqual([x["debt"] for x in rows],[29,11])
        h,rows=plan(sample(21,26),h,T+650)
        self.assertEqual([x["debt"] for x in rows],[29,11]) # crashed before exit
        h,rows=plan(sample(50,37),h,T+700)
        self.assertEqual([x["debt"] for x in rows],[0,0])

    def test_clean_finish_and_learning(self):
        h,rows=plan(sample())
        p.book(h,rows,6)
        p.finish(h,rows,2,T+10)
        h,rows=plan(sample(22,25),h,T+15)
        self.assertEqual([x["debt"] for x in rows],[8,4])
        h,rows=plan(sample(22,25),h,T+620)
        self.assertEqual([x["debt"] for x in rows],[0,4])
        self.assertEqual(rows[0]["cost"],2)
        h,rows=plan(sample(22,35),h,T+690)
        self.assertEqual(rows[1]["cost"],6)

    def test_job_crossing_reset(self):
        h,rows=plan(sample())
        p.book(h,rows,2)
        p.finish(h,rows,2,T+905)
        h,rows=plan(sample(1,26,18900),h,T+910)
        self.assertEqual([x["debt"] for x in rows],[9,3])
        self.assertEqual(allowed(rows),0)

    def test_reset_expires_old_forecasts(self):
        h,rows=plan(sample())
        p.book(h,rows,1)
        p.finish(h,rows,1,T+5)
        h,rows=plan(sample(0,0,21600,608400),h,T+3601)
        self.assertEqual([x["debt"] for x in rows],[0,0])
        self.assertEqual(allowed(rows),1)

    def test_backwards_clock_usage_or_changed_account(self):
        h,_=plan(sample())
        for r in [sample(19),sample(20,24),sample(a=910),dict(sample(),accountId="different")]:
            self.assertRaises(ValueError,plan,r,h)
        self.assertRaises(ValueError,plan,sample(),h,T-1)

    def test_flat_rounded_meter_and_late_movement(self):
        h,rows=plan(sample(a=5000,b=50000))
        for step in [0,100,200]:
            p.book(h,rows,1)
            p.finish(h,rows,1,T+step+1)
            h,rows=plan(sample(a=5000,b=50000),h,T+step+2)
        h,rows=plan(sample(a=5000,b=50000),h,T+1000)
        self.assertEqual(rows[1]["debt"],6)
        h,rows=plan(sample(20,26,5000,50000),h,T+1001)
        self.assertEqual(rows[1]["debt"],0)
        self.assertEqual(rows[0]["debt"],15)

    def test_near_reset_and_no_oversized_wave(self):
        for x in [sample(a=15),sample(b=59)]:
            h,rows=plan(x)
            self.assertEqual(allowed(rows),0)
            self.assertRaises(ValueError,p.book,h,rows,1)
        h,rows=plan(sample(93))
        self.assertRaises(ValueError,p.book,h,rows,2)

    def test_10000_random_forecasts(self):
        rng=random.Random(131)
        for _ in range(10000):
            margin=rng.randint(1,25)
            x=sample(rng.randint(0,100),rng.randint(0,100),rng.randint(100,18000),rng.randint(100,604800))
            h,rows=plan(x,reserve=margin)
            n=allowed(rows)
            if n:
                p.book(h,rows,n)
                h,after=plan(x,h,T+10,margin)
                for row in after:
                    self.assertLessEqual(row["used"]+row["debt"],100-margin)
            else:
                self.assertGreater(max(r["wait"] for r in rows),0)


if __name__=="__main__":
    unittest.main()
