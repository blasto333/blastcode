# Keep the cancellation promise on the ticket

**Every ticket in the 0.1 wallet came with two hours of notice, including tickets bought by non-members.** The import test keeps that promise. A non-member who gives 119 minutes of notice gets nothing. At 120 minutes they get the full $40.

The 24-hour and 48-hour rules are separate, hypothetical examples. Imagine a new studio offering members a two-hour cutoff and everyone else a 48-hour cutoff. Jo buys a standard ticket and joins the studio the next day. Lee buys as a member and later leaves. Both cancel three hours before class. Jo gets no credit. Lee gets the full $40. Each person keeps the terms they bought.

This experiment builds [one Blasto file](tickets.blasto) for a computer and a Cloudflare Worker. It uses sample tickets, no AI calls and no payment service.

## Try it

From this branch's repository root, build the compiler and run the checks with Rust, the WASI target and Node.js 22.19 or later. Node supplies SQLite for the local test.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node experiments/agreements/studio/test.mjs target/release/blasto
```

The [test](test.mjs) makes a temporary copy that checks membership **today**. Both versions compile. The copy gives Jo $40 and Lee nothing. The original tests catch both errors on native and WASI builds. The test also checks the compiled Worker's WebAssembly entry point and a local SQLite database.

## See a decision

For Lee, give exactly 120 minutes of notice. The next inputs are the promised notice in minutes, price in cents, whether the seat is open, whether it already has a credit and whether the studio cancelled.

```sh
target/release/blasto run experiments/agreements/studio/tickets.blasto -- 120 120 4000 true false false
```

```json
{"close":true,"creditCents":4000}
```

Change just the first number to 119. The result is `{"close":false,"creditCents":0}`. Neither command changes a balance.

To try the read-only Worker, choose a new output directory. Wrangler may download tools on first use.

```sh
target/release/blasto build experiments/agreements/studio/tickets.blasto --emit=worker --release -o target/studio-worker
npx --yes wrangler@4.176.0 dev --local --config target/studio-worker/wrangler.jsonc
```

Open [the two-hour example](http://127.0.0.1:8844/studio?minutes=120) to see `{"credit_cents":4000}`. Only the notice time comes from the request. The sample ticket is fixed. Stop Wrangler with Ctrl+C.

## Who decides what

- **On import**, give every sample 0.1 seat 120 minutes. The fixture uses two simulated seats with no membership field. It does not modify an existing wallet file.
- **For new sales in the imagined studio**, save the result of `noticeAtSale` on each seat. Standard tickets require 48 hours and members get two hours. A separate test preserves a hypothetical 24-hour ticket.
- **At cancellation**, `cancel` uses the stored minutes and the fee for that seat. The cutoff counts. When the studio cancels, even a free seat closes. A closed or already credited seat receives nothing.
- **In the local test**, SQLite stores two seats on one order. The host locks the database for writing, reads one seat and its credit history, asks the native Blasto program for a plan and applies the plan in one transaction. A simulated ledger failure rolls back the closure. Two concurrent requests for the same seat produce one credit. The other seat stays open until separately cancelled.
- **In the saved history**, `cancelled_by` records who cancelled each seat. A student cancels seat A and the studio cancels seat B. Both reimbursements use `route = 'studio'`, which means shop credit. The route never gives a student the authority to cancel on behalf of the studio.
- **In a real service**, the host must authenticate the caller, verify ticket ownership, record the original terms, calculate the notice from trusted times and verify a studio cancellation. The sample database starts with saved terms. It does not implement sales, cash approval or a Cloudflare database.

Compared with the Python wallet prototype, the decision to close and the amount now live together in Blasto. Storage, locking and the unique credit key still belong to the host. You can change the page or database adapter while keeping these rules and independent examples. The checks cover specific histories. Any change to who receives credit still needs human review.

In the original, review three places together. The credit agreement checks eligibility and amount, the options file repeats the $40 amount and Python applies the named credit. In the new cancellation path, one Blasto function chooses the amount from the ticket. Review that function and the host transaction together. The host still checks whether it may apply the plan and the database still enforces one credit per seat. Neither repeats the cutoff calculation. The simplified wallet omits the original cash proposal path. The separate credit policy test still checks that cash needs approval.
