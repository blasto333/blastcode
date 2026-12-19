# Helper audit review

The [writing scorer](../score.py) checks for a declaration. This separate
check uses the compiler's `blasto.affected.v1` report so it can follow calls
through other functions without parsing source or running a submitted answer.
Only the compiler's unknown-function diagnostic counts as a missing helper.

With the source build from `fb1ef98`, the [example](test-only.blasto) and
its direct-call counterpart each passed all five tiles cases on Linux and
WASI. The audit reported `test-only` and `reachable` respectively. The
example's inline test passed on both targets. The offline cards and labels
tests passed, as did the cards reference checks on both targets.

Keep manual source review for whether the helper does the requested work.
No scores, training data, website or packages changed.
