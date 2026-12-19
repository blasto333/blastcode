# Mutable locals · Session 05

The [frozen plan](protocol.json) compares `let mut` and `var` on the same compiler snapshot. Only a disposable copy accepts the alternative. No change to Blasto is proposed here.

The 34 scalar programs include 32 with one mutable local and two with two. Seven more exercise list updates. The 19 writing requests have 93 saved inputs. Repairs remove one permission from each scalar program and permit only that declaration to change.

## First measurements

We froze all 188 requests at `fd7f39e` before starting local Qwen. The [first 82 answers](records.jsonl) cover all 41 reading pairs. Each source produced its saved output on both native Linux and WASI in its assigned spelling. The opposite parser rejected it.

| Correct predictions | Current | Alternative | Gained | Lost |
| --- | ---: | ---: | ---: | ---: |
| One mutable scalar | 12/32 | 11/32 | 0 | 1 |
| All scalar programs, including those 32 | 12/34 | 11/34 | 0 | 1 |
| List updates | 1/7 | 1/7 | 0 | 0 |

In `cards-reading.json` the correct output for `kites` is `2 match`. The model gave that answer with `let mut` and predicted `1 match` with `var`. Both spellings missed the 26/32 target. Writing, repair and the independent audit are pending.
