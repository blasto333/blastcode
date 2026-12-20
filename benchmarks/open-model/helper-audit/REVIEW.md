# Helper audit review

The [writing scorer](../score.py) checks for a declaration. This separate
check uses the compiler's `blasto.affected.v1` report so it can follow calls
through other functions without parsing source or running a submitted answer.
Only the compiler's unknown-function diagnostic counts as a missing helper.

With the TypeScript-style development compiler, the [example](test-only.blasto) and
its direct-call counterpart each passed all five tiles cases on Linux and
WASI. The audit reported `test-only` and `reachable` respectively. The
example's inline test passed on both targets. We kept the archived task and
expected outputs unchanged.

Keep manual source review for whether the helper does the requested work.
These checks do not affect training data or the archived score.
