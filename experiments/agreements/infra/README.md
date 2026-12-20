# Tell Blasto what the app must keep doing

**“Take 20% off a $5 order.”** You decide that the answer must be $4. Blasto saves that example and checks it against two ways to run the same program. If a rewrite returns $5, the build stops.

This source experiment starts with a working [Blasto program](../../../examples/web.blasto) with GET routes. It prepares local Cloudflare and AWS previews. It creates no cloud accounts, resources or charges.

## Try the saved example

From the repository root, use Linux, Node 24 and the [source compiler](../README.md#build-from-source) with the WASI target. Use a fresh private directory for each run.

```sh
lab=experiments/agreements/infra
app=examples/web.blasto
work=$(mktemp -d)
node "$lab/setup.mjs" check "$app" "$lab/example.json"
```

Look for `examples-match`. The [saved promises](example.json) cover the welcome message and the discounted price. Each promise gives a route, inputs and the exact answer you expect. Both host adapters must return that answer locally.

## Turn a conversation into a test

Start with your goal. Try the [saved suggestion](reply.json) so you can see how review works without contacting a model.

```sh
node "$lab/setup.mjs" start shop-preview 'Greet a visitor and calculate a discounted price in whole cents. At 20 percent off 500 cents, show 400 cents.' "$work/start.json"
node "$lab/setup.mjs" suggest "$app" "$work/start.json" "$work/ideas" --reply "$lab/reply.json"
node "$lab/setup.mjs" interview "$app" "$work/ideas/candidate.json" "$work/reviewed.json"
```

Answer the prompts as the shop owner.

- **Should an empty order also show a discount?** Record your decision. For this shop, an empty order always costs zero.
- **Is the suggested $4 answer correct?** Type `accept` after checking the math. Use `reject` for an incorrect suggestion or `defer` to leave it for another reviewer. Pending examples stay outside the approved promises.
- **What should GET / return?** Enter `Welcome the visitor.` and then `Hello, Blasto!`.
- **What else should GET /price check?** Enter `An empty order costs zero.` Then enter `0` cents, `20` percent and `0` as the expected answer.

A written decision explains why. An example enforces the exact result. Review both in `reviewed.json`. For a human-only interview, supply `"$work/start.json"` directly and enter all examples yourself.

## Protect the original promises

Keep the last approved file in version control. Use it as an independent baseline for every change.

```sh
node "$lab/setup.mjs" check "$app" "$work/reviewed.json" --against "$lab/example.json"
node "$lab/setup.mjs" build "$app" "$work/reviewed.json" "$work/preview" --against "$lab/example.json"
```

The guard flags altered or missing examples and decisions, dropped questions and changes to the goal, name, service needs, schedule or secret names. Saved GET signatures must also match the compiled routes. Without `--against`, the tool only checks the current file. Keep the baseline outside the proposed edit.

Open questions or missing examples stop the build with exit 3. A wrong result exits 4. Invalid inputs or a failed compilation exit 1. A match only covers the supplied cases.

## Choose where to run

`preview/report.json` lists the proposed services and review notes. Both directories contain the same compiled WebAssembly. The checks run the adapters under Node with simulated requests.

| Plan | What you can inspect |
| --- | --- |
| `cloudflare/wrangler.jsonc` | A local Worker. Optional D1, R2, Queues and a UTC cron trigger. |
| `aws/template.json` | An AWS SAM template for API Gateway with IAM and Lambda. Optional DynamoDB, S3, SQS and a disabled schedule. |

The HTTP calculation runs. To plan more services, edit the draft’s `needs` list before approval. Keep `http` and add any of `database`, `objects`, `queue` or `schedule`. A schedule needs a daily UTC `cron` string like `0 12 * * *`. The optional `secrets` array takes names only.

Storage access, queue consumers and scheduled jobs still need implementation. SQL data needs its own migration plan for DynamoDB. Review permissions, billing, backups and rollback before considering deployment.

## How does it know what exists?

- **Your code.** Run `node "$lab/setup.mjs" scan examples` to find local hints in source files, Wrangler configuration and SAM JSON. The scanner skips generated folders and never runs the app. Check the warnings for gaps.
- **Your accounts.** Add `--cloudflare DIRECTORY` or `--aws DIRECTORY` to the scan with [private JSON exports](INVENTORY.md). Missing information stays unknown. Verify ownership and access before reusing any resource.
- **Available services.** The [catalog](knowledge.mjs) links to official documentation. Optionally run `node "$lab/setup.mjs" refresh "$work/pages.json"` to fetch those public pages. Later, add `--previous "$work/pages.json"` with a fresh output path. A changed page asks for human review. It cannot edit the catalog or approve anything.

## Optional local AI

Try one route at a time. Add `--route /price` to `prompt`, `schema` and `suggest` to limit the routes the model can see and use. The final check still requires examples for every route. Review free text even when an answer fits the schema. In [one small trial](../../../REVIEW.md#experiment--compare-promises-and-migrate-a-small-app) a model filled in a plausible but wrong greeting.

Inspect `node "$lab/setup.mjs" prompt "$app" "$work/start.json"` before sharing it. The prompt includes your goal, declared needs, route signatures and service summaries. Adding `--scan PROJECT` includes possible service categories. Keep private data out of your goal.

If you already run Ollama on loopback with cloud forwarding disabled, replace `--reply "$lab/reply.json"` in the suggestion command with `--ollama MODEL` and choose an installed local model and a new output directory. The model can propose services, questions and cases. You review its answers. It cannot grant access or deploy the app.
