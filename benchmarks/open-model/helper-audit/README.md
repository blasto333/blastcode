# Does main call the required helper?

The archived [tiles task](../cards-writing.json) asks `main` to call `area`. With 3 rows and
5 columns, [this TypeScript-style Blasto answer](test-only.blasto) prints `15` and passes its test. It
also passes all five output cases. But `main` multiplies the numbers itself.
Only the test calls `area`, so the audit flags it as **test-only**.

## Try it

Use Python 3.12 with Rust 1.88 or newer. This example needs the
[development compiler](../../../README.md#install-from-source) after 0.4.0 and
its [`--affected` option](../../../docs/language/documentation.md#see-what-a-change-could-affect). From the repository root, build once with
`cargo build --release --locked`. Once built, the audit works offline.

Run this example first. Exit code **1** is expected.

```sh
b=benchmarks/open-model/helper-audit
python3 -I "$b/audit.py" --blasto target/release/blasto --helper area "$b/test-only.blasto"
```

```json
{"helper": "area", "status": "test-only", "callers": [], "tests": [1]}
```

Now check the [cart](../../../examples/migration/cart.blasto). Here `main`
calls `checkout`, which calls `total`. That counts as reachable.

```sh
python3 -I "$b/audit.py" --blasto target/release/blasto --helper total examples/migration/cart.blasto
```

```json
{"helper": "total", "status": "reachable", "callers": ["checkout", "main"], "tests": [1, 2]}
```

## Use it in a review

Give the tool one reviewed Blasto file and the task's exact `helper` name,
including any namespace (for example, `cart.total`). It prints one JSON object.
Caller names and inline test numbers appear in file order. Test numbers start at 1.

| Status | Meaning | Exit |
| --- | --- | --- |
| `reachable` | A call from `main` can reach the helper, even if tests also call it. | 0 |
| `test-only` | An inline test can reach it and `main` cannot. | 1 |
| `unused` | Neither `main` nor an inline test can reach it. | 1 |
| `missing` | The file checks but has no function with that name. Only `helper` and `status` are returned. | 1 |

Exit **2** means the audit could not finish. Check stderr for bad arguments,
invalid source, a timeout or an incompatible compiler.

The tool asks `blasto doc FILE --affected NAME --json` for all direct and
indirect callers and related tests. A call from an unused function or a web
route alone cannot satisfy a task about `main`. Comments, including `/// test`
examples, and strings do not count. The audit runs no program or tests,
contacts no model and leaves [scores](../score.py) unchanged.

**Reachable means possible.** A call inside a skipped branch still counts.
Review the signature, arguments and use of the result separately. Check
actual output and inline tests as usual.

## Run the tests

```sh
python3 -B benchmarks/open-model/helper-audit/test_audit.py
```

The regression test builds and runs only the local tiles example and a copy
that calls `area` from `main`. Both must give the same five expected answers.
See the [verification notes](REVIEW.md).
