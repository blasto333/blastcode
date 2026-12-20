# Check the delivery change with Cedar

A bike quote of **$10.01** needs approval under the [original rule](original.cedar).
The [proposed rule](proposed.cedar) lets the assistant choose it alone. The last
condition changed from the assistant's limit to the full order budget.

## Replay locally

From the repository root with Node.js and npm installed, run

```sh
npm ci --prefix experiments/agreements/cedar --ignore-scripts --no-audit --no-fund
node experiments/agreements/cedar/replay.mjs
```

Expected output

```text
Cedar 4.16.0 matched both verdicts at 1501 prices.
500 new automatic prices. First and last in cents: 1001 1500
```

The [replay](replay.mjs) uses the official [Cedar engine](https://github.com/cedar-policy/cedar)
through its WebAssembly package for Node. Each revision answers two questions.
Can this quote meet the promise? Can the assistant select it alone? A valid
quote without permission needs staff approval. A bad quote stays rejected.
Any evaluation error fails the check.

The four saved quotes expose a change for rush alone. Drop rush and no
remaining quote changes status. The replay then keeps the bike's delivery day,
insurance, emissions and order facts fixed. It tries every cent from zero to
$15 and checks both answers against the [ordinary loop](../tests/independent.mjs).
It also checks bad prices, dates, insurance and emissions.

This result covers those prices for those facts. It says nothing about other
orders or which courier ranks first. We used concrete requests. Cedar's
[symbolic compiler](https://github.com/cedar-policy/cedar/tree/main/cedar-policy-symcc)
can examine broader claims under supported assumptions and was outside this run.

## Setup and review effort

The comparison adds two 11-line policies, a 61-line replay and one pinned npm
package (about 13 MiB installed). One local run with Node 24.22.3 took 0.66
seconds for a cached offline install and 0.56 seconds for the replay. These
are individual observations. Human setup and review time were unmeasured.

Review the one-line policy difference, the mapping from two Cedar decisions
to three verdicts and the fixed case. The ordinary loop alone already finds
the same change. Cedar provides a separate implementation for a second check.
Neither Blasto nor the website needs this dependency. Replaying after install
requires no network, model, API key or shipping account.
