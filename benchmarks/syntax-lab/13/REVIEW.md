# Session 13 · First paired measurements

Reading scored **15/32 for arrow and 14/32 for colon**. Both got 14 right
and missed 17. The only change was cards/race. Arrow predicted `3 seconds`
and colon dropped the unit. Neither reached 26/32. The one discordant
pair gives a two-sided exact sign test of p = 1. Writing, repair and final
review are still in progress.

[The first results](results.json) use the [frozen protocol](protocol.json)
from [8d130fe](https://github.com/blasto333/blasto/commit/8d130fec42f3ac3a9a2981a8b375ff346f8caec3).
Recompute them without running model code from this directory with
`python3 -I report.py --reading-only`. All 64 pairs of original programs
passed their saved inputs on native Linux and WASI. Both parsers
rejected the opposite spelling and the damaged copies. The [reference
checks](references.json) cover 768 runs.
