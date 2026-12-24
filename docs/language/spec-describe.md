# Describe an app with `blasto spec describe`

**Source preview.** Run `target/release/blasto spec describe` from your project after building from source. It reads the local `spec` folder and prints a short overview offline. It needs no AI setup, key or network. Older releases can send files to an AI by default. Check the command help before sharing private specs.

## How `blasto spec describe` works

The same files give the same four sections. For example, try `target/release/blasto spec describe spec/class-flow.blastospec`. The first section tells you the teacher tracks seats as guests arrive. The next lists actions such as check-in and undo. The last two cover sign-in, safety and runtime, then missing or undecided details. A section says when it finds nothing to show. Long excerpts and lists are shortened. For one question, use [`blasto spec ask`](spec-ask.md).

Name a folder or list individual files. Blasto reads direct `.blastospec` and `.json` files in a folder, skips links and subfolders and prefers `.blastospec` when both names exist. The files must be UTF-8 JSON and fit within 512 KiB together. Blasto leaves them unchanged. Add `--out overview.txt` to save a new file in an existing folder.

Use `--language` or `--lang`. Offline, `es`, `spa`, `Spanish`, `español` and `espanol` select formal Spanish (usted). All other choices default to English. Excerpts stay in the language of the specs.

## Ask an AI for a description

Only `--ai` sends your files to a model. For example, `target/release/blasto spec describe --ai spec` uses your [saved choice](connect.md) first, then Claude Code, then Codex. Pick one with `--ai saved`, `--ai claude` or `--ai codex`. Use `./codex` for a folder named `codex`. Blasto prints the provider and file names before sending. Hosted requests may cost money. You can request other languages with AI. Review the result before sharing it.

## The BlastoSpec file format

On the technical side, a BlastoSpec file is JSON. The default extension is `.blastospec`, and `.json` spec files are still read. Version 5 is the current service format. A version 5 file says which version it is, what kind of spec it is, which service and repo it belongs to, and a revision number. It then records the purpose, where the service runs, and its compatibility policy. Rules the service must follow go under `invariants`. The APIs it offers go under `provides`, and the APIs it relies on from other services go under `consumes`. An endpoint lists its method, path, sign-in requirement, and request and response fields with their types.

Older versions, 1 through 4, describe one operation. They list the inputs, the expected output, and saved examples. `blasto spec check` validates those older files and can compare saved results against the examples. Version 5 files are checked with `node spec/contracts.mjs check`, which can also compare two services and flag a breaking change. The released 0.6.0 `blasto spec check` does not accept version 5 files.

## Example BlastoSpec files for the website

This is the website's cart demo spec, `spec/cart.json` in `blastoinc/website`. It is a version 2 file.

```json
{
  "version": 2,
  "operation": "website.cart.total.v1",
  "revision": 1,
  "purpose": "Show the total in whole dollars when a visitor runs the cart demo.",
  "inputs": {
    "price": { "min": 0, "max": 65535, "unit": "dollars" },
    "quantity": { "min": 0, "max": 65535, "unit": "items" }
  },
  "output": { "min": 0, "max": 4294967295, "unit": "dollars" },
  "examples": [
    { "id": "three", "rule": "Three items at $5 each cost $15.", "inputs": { "price": 5, "quantity": 3 }, "expected": 15 },
    { "id": "empty", "rule": "An empty cart costs nothing.", "inputs": { "price": 5, "quantity": 0 }, "expected": 0 },
    { "id": "free", "rule": "Three free items still cost nothing.", "inputs": { "price": 0, "quantity": 3 }, "expected": 0 },
    { "id": "four", "rule": "Four items at $7 each cost $28.", "inputs": { "price": 7, "quantity": 4 }, "expected": 28 }
  ]
}
```

This is the website's signup and billing spec, `spec/signup-billing.json` in `blastoinc/website`. It is labeled version 5, but it uses the older layout with `operation`, `inputs`, `output` and `examples`.

```json
{
  "version": 5,
  "operation": "website.signup.status.v1",
  "revision": 2,
  "purpose": "Serve self-service billing API 2026-12-01 with identical English and Spanish controls and locale-specific dates.",
  "inputs": {
    "request": { "min": 1, "max": 15, "unit": "request_id" }
  },
  "output": { "min": 100, "max": 599, "unit": "http_status" },
  "examples": [
    { "id": "plans", "rule": "GET /api/billing/plans returns USD prices and trial policy even if Blasto Admin is offline.", "inputs": { "request": 1 }, "expected": 200 },
    { "id": "trial", "rule": "POST /api/signup/trial redeems a valid invite before provisioning a workspace and license for 14 days by default without a card.", "inputs": { "request": 2 }, "expected": 201 },
    { "id": "duplicate", "rule": "Reject a repeated trial for the same normalized email and selection.", "inputs": { "request": 3 }, "expected": 409 },
    { "id": "limit", "rule": "Reject attempts beyond the IP or email window.", "inputs": { "request": 4 }, "expected": 429 },
    { "id": "checkout", "rule": "POST /api/signup/checkout validates the invite before returning a subscription session using server prices and optional card trial. Mock sessions also require validation.", "inputs": { "request": 5 }, "expected": 200 },
    { "id": "redirect", "rule": "Reject a checkout return URL outside the site and https://blasto.dev.", "inputs": { "request": 6 }, "expected": 400 },
    { "id": "webhook", "rule": "POST /api/webhooks/stripe verifies HMAC-SHA256 over timestamp and raw body and acknowledges duplicate events once processed. Redeem the session invite once on successful provisioning and log redemption failures without replaying fulfillment.", "inputs": { "request": 7 }, "expected": 200 },
    { "id": "expired", "rule": "Reject a Stripe signature more than 300 seconds from server time.", "inputs": { "request": 8 }, "expected": 400 },
    { "id": "portal", "rule": "POST /api/billing/portal returns a hosted login or an authorized customer session.", "inputs": { "request": 9 }, "expected": 200 },
    { "id": "status", "rule": "GET /api/signup/status verifies completed Checkout and reports subscription dates for en-US and es-ES display.", "inputs": { "request": 10 }, "expected": 200 },
    { "id": "required", "rule": "Both signup POSTs reject missing or blank invite_code (alias inviteCode) with INVITE_REQUIRED.", "inputs": { "request": 11 }, "expected": 400 },
    { "id": "invalid", "rule": "Return INVITE_INVALID for unknown codes. Offline or CI only, BLASTO_INVITE_CODES replaces Admin checks with a comma-separated allowlist and warns once per isolate.", "inputs": { "request": 12 }, "expected": 404 },
    { "id": "unavailable", "rule": "Without the override, missing BLASTO_INVITE_SERVICE_SECRET or unavailable Admin returns INVITE_SERVICE_UNAVAILABLE. Send the secret only on server-side redemption.", "inputs": { "request": 13 }, "expected": 503 },
    { "id": "gone", "rule": "Preserve INVITE_REVOKED, INVITE_EXPIRED and INVITE_EXHAUSTED from Admin.", "inputs": { "request": 14 }, "expected": 410 },
    { "id": "throttled", "rule": "Preserve Admin RATE_LIMITED and Retry-After when supplied.", "inputs": { "request": 15 }, "expected": 429 }
  ]
}
```

## Example AI output for the Blasto website

Here is the Blasto website description from the released 0.6.0 CLI.

This is the public website for a family of software products called Blasto. The specs never state the brand's full story, but the site's address is blasto.dev and the products carry the Blasto name. The site explains the products, shows how to install them, lets people try small demonstrations, and lets invited people start a trial or a paid subscription.

Three groups of people appear in the specs. Visitors read the pages and run the demos. Customers sign up, pay and install the products. The owner approves certain steps in an example restaurant project. The specs do not describe staff accounts or detailed permissions.

### Languages

The site is in English and Spanish, and English is the default. English pages start at the main address and Spanish pages sit under /es/. The address alone decides the language. Older links that name a language in another way are redirected to the matching page. Cookies and browser settings never change the language.

Every piece of text must exist in both languages, with nothing left blank. Spanish must be plain, neutral Latin American Spanish that always uses the formal "usted". Neither language uses em dashes. Dates and times follow the format for each language, using United States English and Spain Spanish formats.

### Installing the products

The site describes one path for customers. A separate stack installer sets up every product, either on Cloudflare, which is an online hosting service, or on the customer's own equipment. It can be used through windows and buttons or through typed commands. The installer's visual screen must never be hosted or embedded on the public website.

Customers are asked for their domain at most, and they sign in through the browser. The installer takes care of licenses, keys and the database. Customers must never be asked to copy or paste a key or a node token. The one exception to the short list of questions is a customer who chooses their own MySQL database server, who must enter its sign-in details.

There are three database choices: Hyperdrive with MySQL, which is recommended, D1, and the customer's own MySQL server. The site must say that MySQL on Cloudflare is provided by PlanetScale and billed monthly through Cloudflare until the database is deleted. It must also say that, on the customer's own equipment, D1 covers only the Core product and the other apps use MySQL on the server.

The site must state what is needed first. Cloudflare needs a domain already active in the customer's account. Installing on the customer's own equipment needs Docker Desktop. The site must also say that Command Center installs without a customer sign-in until it has one. The specs do not say when that will be.

A separate installer, Blasto Node, sets up computing power and the AI worker. It also works through a visual screen or typed commands.

### Running the products

Cloudflare Workers is offered for running the products around the world. Customers can also run them on a rented server, AWS or Kubernetes, using Docker or Node.js, without any Cloudflare services. That option must support private Docker Hub images, SQLite or Postgres databases, file storage on S3, MinIO or a local disk, email through SMTP, and automatic secure web certificates.

A one-click local install works on the customer's own computer. It can use a plain local address, or a secure local address with a single command to trust its certificate. A local Blasto worker is registered by default, and customers can choose to skip this.

Every commercial product must check for a genuine license. Access is denied if the license is missing, invalid, expired or does not cover the use. Skipping the local worker does not avoid this check. Signing keys and source maps, which are files that can reveal original code, must never be published.

### Signing up and paying

Plans are shown with prices in US dollars and the trial terms. They remain available even when Blasto Admin, the internal system that checks invitations, is offline. The specs do not give the plan names, prices or what each plan includes.

Both a trial and a paid signup need an invite code. A valid invite leads to a trial that includes a workspace and a license. The trial lasts 14 days by default and needs no card. The same email address cannot repeat a trial for the same selection. Too many attempts from one internet address or email are refused, but the exact limits are not given.

For a paid signup, the invite is checked before the payment page opens. The server sets the price, and a trial with a card may be included. After payment, customers may only be returned to an address on the site or on blasto.dev. The invite is used once, when setup succeeds. If recording that use fails, the problem is logged and the order is not carried out again.

Payments are handled through Stripe. Messages from Stripe must be proven genuine and must be within 300 seconds of the server's time. Repeated messages are acknowledged once the original has been processed.

Customers can open a hosted billing page, either by logging in there or through an authorized session. They can also check a completed signup and see their subscription dates. The specs do not explain what customers can change on the billing page, or the rules for cancellations and refunds.

People are told when an invite is missing, unknown, withdrawn, expired or already used up. They are also told when the invite service is unavailable or is receiving too many requests. If a waiting time is supplied, it is passed on. When working offline or in automated testing only, a fixed list of accepted codes can replace the usual invite check.

### Demonstrations

The cart demo multiplies a price by a quantity and shows the total in whole dollars. An empty cart or free items cost nothing. Price and quantity can each be from 0 to 65,535. The specs do not mention taxes, discounts, delivery or cents.

The greeting demo lets a visitor request a greeting. Only the server chooses the hour, so an attempt by the visitor to set it is rejected. Only an ordinary page request is accepted. The wording of the greeting is not given.

The tour bus demo counts one seat for every person riding, including guides who ride free. It covers up to four guests and two guides, for a maximum of six seats.

The steakhouse demo deals with the last table at one dinner time. One request receives one confirmation. If two requests arrive, only one confirmation is given in total. The specs do not say which request wins or what the other person is told.

The steakhouse example also covers a restaurant called Alder & Ember, with a website and apps. The Reserve button appears only when there is a link to the restaurant on OpenTable and that link has been verified. A new link stays hidden until the owner checks where it leads, and the button disappears if the link is removed. OpenTable handles the confirmation.

A private mobile test build for the steakhouse is allowed only when the selected account is connected and the owner has approved that particular build. Suggesting a service such as Codemagic is not enough. Approval of a test build does not allow publishing, which needs a separate decision. The specs do not include that decision.

### What is missing or undecided

The site must include a comparison across the main, Core, Node and Cloudflare pages, and a summary across the Pricing, Pulse, Vibe and Bots pages. The specs do not explain what the Core, Pulse, Vibe and Bots products do, or what the comparison and summary should say. English and Spanish previews are required for the self-hosted and Node options, but their content is not described.

The specs also do not cover the site's visual design, how people obtain an invite, customer support, or how personal information is kept and deleted.
