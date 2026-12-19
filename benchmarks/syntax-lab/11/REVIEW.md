# Does the list connector change how a model follows the loop?

The first reading pass got 7 of 25 outputs right with `in` and 8 with `of`. Only
`fruitcups` changed from a miss to a hit. Both replies to `steps` matched the
zero-based index calculation. Each arm had 17 programs where this comparison
was possible. Both `typeface` answers reached the token limit and counted as misses.

This is a partial result from the [frozen plan](protocol.json). The [first replies](records.jsonl)
are untrusted data. Writing and safe repair still need independent checks.
