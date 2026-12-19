# Mutable locals · Session 05

The [frozen plan](protocol.json) compares `let mut` and `var` on the same compiler snapshot. Only a disposable copy accepts the alternative. No change to Blasto is proposed here.

The 34 scalar programs include 32 with one mutable local and two with two. Seven more exercise list updates. The 19 writing requests have 93 saved inputs. Repairs remove one permission from each scalar program and permit only that declaration to change.

Before inference we checked the parser controls and reconstructed all 188 requests locally. No model runs in CI. Results and independent review are pending.
