# What Blasto should build next

Change a goal here once for the next scheduled run. [Edit this page](https://github.com/blasto333/blasto/edit/main/docs/handoffs/PRIORITIES.md), change the sentence below a heading and propose a pull request. Once the reviewed change reaches `main`, the next run reads it. For example, “Make it easy to total a list of orders and show which order has a missing price.” Give an outcome and a way to check it.

Replace `ACTIVE` with `PAUSED` to hold a stream or delivery step. For an immediate stop, pause the corresponding task in Codex Scheduled and check for work already in progress. A change here cannot cancel a running job, grant access or relax release limits. Keep credentials and private information out of this public file.

## BLASTO

ACTIVE

Make small, complete apps easier to build with reusable TypeScript-style Blasto functions. Start with a missing operation in a real app. Check good, missing and malformed inputs across the targets that app supports. [Language progress](BLASTO.md)

## SPEC

ACTIVE

Make `blasto spec check` useful for a whole feature as well as one rule. Start with the two website specs. The same examples should get the same results together and separately. Show which failed or were skipped. [Spec progress](SPEC.md)

## AI

ACTIVE

Help a small model spot a missing requirement or suggest a tested repair without reading the whole app. Measure useful questions, wrong suggestions and context size on fresh offline examples. Keep decisions with the owner. [AI progress](AI.md)

## COORDINATOR

ACTIVE

Keep the three projects working together. Start with failed checks, unresolved reviews and blocked handoffs. Merge eligible changes one at a time and verify the result before moving on. Surface only meaningful progress or decisions. [Open PRs](https://github.com/blasto333/blasto/pulls) · [Merged work](https://github.com/blasto333/blasto/pulls?q=is%3Apr+is%3Amerged+sort%3Aupdated-desc) · [Checks](https://github.com/blasto333/blasto/actions)

## Delivery

| Step | State | Limit |
| --- | --- | --- |
| Merges | ACTIVE | Reviewed low-risk changes only |
| Website | ACTIVE | At most one deployment every 60 minutes, only when the site changes |
| Packages | ACTIVE | At least 168 hours between new versions, only for meaningful compatible changes |

See [how the four tasks work](README.md#working-together), [website deployments](https://github.com/blasto333/blasto/actions/workflows/website.yml) and [release runs](https://github.com/blasto333/blasto/actions/workflows/release.yml). These limits guide the coordinator. GitHub workflows can also be started manually.
