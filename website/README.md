# Blasto website

[Where does Blasto run?](../docs/CLOUDFLARE.md) Follow a page from GitHub to Cloudflare and see what happens when you run the cart in your browser.

The [file lookup guide](../docs/language/documentation.md#help-an-assistant-pick-a-file) links to a [multiline benchmark](../benchmarks/open-model/lines/). Rebuild the reference when editing it. Keep measured prompts frozen so changes to the live site do not rewrite earlier scores.

## The homepage is a Blasto program

Start with the [draft spec for blasto.dev](spec/). The homepage links to it at `#site-spec`, just below the examples. The demo and Worker tests measure four cart totals and four greeting responses. They check both reports with `target/release/blasto spec check`. Build the current CLI first. The 0.5.0 downloads predate this command. Use the [full project](../README.md) to follow the language, Spec and AI work together.

Introduce [the three projects](../GOALS.md#how-the-three-projects-fit-together) in the same order as the film. Blasto AI asks what you mean. Blasto Spec turns answers into tests. Blasto is the language for building the app. Keep both prototypes labeled. A spec can start with one rule. Checking a whole app is a goal.

At [Blasto Vibe](https://blasto.dev/#vibe), try **Develop**, **Build** and **Deploy** with the mouse and arrow keys. Compare each with the [local steakhouse example](../ai/README.md#review-an-apps-services). The selector changes only the illustration. Keep it usable without JavaScript. Show only invented labels. Never use real account data. Codemagic is a suggestion and the Cloudflare connections are examples.

Under `#projects`, expand **Try a class check-in example**. Try **Check in two** to see **3 seats left**. The empty class and two arrivals match the teacher’s examples. **Check in three more** shows **Class full**. Open **Review question**. The counter starts blank. Pick a number to preview a rule while the app’s current message stays visible. **Decide later** clears the choice and closes the question. **Start over** resets the illustration. Try Tab, Enter and the arrow keys on a phone-sized and a desktop screen.

Keep the illustration separate from the [assistant’s prompt preview](../ai/README.md). Run `node ai/propose.mjs ai/room-context.json` from the repository root. Look for the fixed class description and seat limits. The screen labels, teacher’s examples and saved question belong outside that prompt.

Try the [local comparison](../ai/README.md#explain-what-the-app-did) to see a bug that counts pairs instead of people on native and WASI. The [inspection command](../ai/README.md#inspect-an-existing-app) shows a wrong count before asking about the full class. The website uses the saved example. It never runs the faulty program.

[The homepage](home.blasto) draws three snapshots at build time. [The walkthrough script](public/walkthrough.js) switches between them. The buttons make no requests or saved changes. This page illustrates the [check-in app](https://github.com/blasto333/blasto/blob/ffa5199c4c76632b7705b37f3f6b31f50f58985c/examples/check-in/README.md) and [offline assistant](../ai/README.md). It runs neither tool. The docs test compares the question with the one selected by the offline assistant and checks all six count labels against the draft command.

Use the current source compiler to edit [home.blasto](home.blasto). The homepage, blog, updates, documentation, contact page and Cloudflare guide import [their navigation](navigation.blasto). The 0.5.0 download predates imports. Each section has a function. The top of `main` keeps the release numbers separate so one registry can update before another.

Start with `package_title`. Its `html.template` fills in `{{ name }}` and `{{ version }}` for each package manager. Pass plain text. The template escapes it once, so the test name `A&B` becomes `A&amp;B` in the HTML and reads as **A&B** in a browser. See `provider` for a template that spans several lines.

The [Cloudflare guide](cloudflare.blasto) uses the same syntax to show code as text. In [the ticket desk](../examples/browser/page.blasto), `{% if cgi %}` selects the price path at build time. Both hosting modes load the same script.

Use placeholders only between tags. Keep each template's tags balanced. For the rest of the page, `parts.join("")` combines the parts and `html.escape` escapes plain text and quoted attribute values. Keep destinations fixed and reviewed. Never use untrusted input in scripts, style rules, raw tags or links.

Build the development CLI first. Run `target/release/blasto website/home.blasto` to see the HTML or `target/release/blasto test website/home.blasto` to check how it handles special characters. The [build below](#build-the-demos-and-documentation) writes the page to `public/index.html`. Leave this generated file out of Git. CI compares the native page with a separate WebAssembly build.

The compiler runs only during the build. Cloudflare serves the resulting static page. CSS handles presentation and JavaScript handles playback, copy buttons and prebuilt demos. The [documentation page](docs.blasto), [contact page](contact.blasto) and [404 page](missing.blasto) also compile to static HTML. Edit their Blasto sources. The [migration plan](../PLAN.md#write-the-website-in-blasto) lists the remaining JavaScript and platform work.

## Build the blog from local D1

Read [Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/) or try the [GitHub walkthrough](../docs/showcases/steakhouse.md). Blasto builds both the index and story. Try the OpenTable and Codemagic choices. The [two rules](spec/README.md#check-the-reserve-link-and-a-private-build) run at build time. Expand the last-table exercise to see how a count differs from a reservation. Change **Tonight** to **Tomorrow** to swap the side dish on both screens. The dining room is an illustration. These examples work without JavaScript or a network request after loading.

**Build it now from the reviewed snapshot.** Run `node website/build-docs.mjs` after the [build setup](#build-the-demos-and-documentation). This is the standard CI path. No database or Wrangler installation is needed to render the blog.

**Optional local D1 preview from [PR #155](https://github.com/blasto333/blasto/pull/155).** The first post is an immutable document in a local Cloudflare D1 database. Its [reviewed export](blog/the-last-table.json) travels with the source so CI can build the same pages without database access. Use the following commands only with a source build that includes #155. Use Linux or macOS with Wrangler 4 on PATH. If your CLI lacks these commands, use the ordinary site build below. The 0.5.0 download predates that command. The site build needs Node and the Rust build described below. Run from the repository root in Bash.

```bash
set -eo pipefail
cli=target/release/blasto
"$cli" d1 --help
"$cli" d1 migrate blasto-blog --local
"$cli" d1 push blasto-blog the-last-table-v3 --local < website/blog/the-last-table.json
"$cli" d1 pull blasto-blog the-last-table-v3 --local | node website/build-docs.mjs --blog-stdin
node website/test-docs.mjs
```

The commands create the document table, save the reviewed story if missing and feed the stored text to [blog.blasto](blog.blasto). The database stays under the ignored `.wrangler/state` directory. The build stops on a missing or different export. Running the ordinary build without `--blog-stdin` uses the reviewed export directly. Neither mode creates a production database, contacts a service or deploys anything.

To revise this story, save a new document under a fresh key such as `the-last-table-v4`. Pull it to a new file and review the diff before replacing the snapshot and updating the key here. Never commit unpublished content, private data or database files. The first row is the cover. Its four fields hold the series, title, summary and restaurant name. The eight following rows hold the time, headline, story and technical note. Use plain text only. The [Blasto renderer](blog.blasto) escapes the fields and keeps links and demo placements in trusted code. Site tests compare native and WASI output and reject malformed stories.

For later articles use the [weekly blog guide](blog/posts/README.md). Keep weekly stories separate from the daily feed. The site build reads the original post files, checks them with [Blasto](post.blasto) and adds them to the blog index.

The [one-page vision](public/blasto-vision.pdf) is a standalone, public PDF. Keep the address `https://blasto.dev/blasto-vision.pdf` stable for people sharing it outside GitHub. Compare the handout with the homepage at each vision review. Replace it when its facts change. Check the rendered page, selectable text and links before publishing. It must work without a login.

The README uses the site’s logo and a preview of the film. The separate banner and 1200 × 630 social card are also available for sharing. Keep the image descriptions and site metadata current. The deploy check compares both PNGs with the tested files.

The [origin story](https://blasto.dev/#story) is a short note between installation and the footer. Edit `story()` in [home.blasto](home.blasto). The [project goals](../GOALS.md#how-blasto-started) give the longer version with the model experiment. The [quick start](../docs/language/README.md#how-blasto-started) connects it to the ticket example.

## Daily updates

Review [the homepage](home.blasto), [goals](../GOALS.md), [plan](../PLAN.md) and README together each day. Check what the project actually shipped, what someone can test from source and what remains planned. Keep the waiting list hypothetical. Vibe is a planned self-hosted workspace. Prioritize easy installation in the owner’s own Cloudflare account or on a Docker host. The [rebuild experiment](../ai/README.md#rebuild-and-test-a-seat-counter) handles one rule for a seat counter. Only revise the vision when something changed.

Prepend one short, original note to [updates.json](updates.json) for each New York day. Look at the public work since the last note’s cutoff. Explain a result and why it matters, in plain language. A quiet day can revisit an open question from a public change. Say when nothing new shipped. Never copy private email, raw commit messages, user data, credentials, internal instructions or unverified claims into an update. Use the normal reviewed website PR and publishing process.

- Use a UTC cutoff in `through` like `2026-12-20T21:10:17Z`. It sets the date in New York and the RSS timestamp. Keep earlier dates stable.
- Write plain text in `topic`, `title` and `summary` (up to 36, 96 and 460 characters). Use a verified Blasto pull request number for `pr`. The site makes the link. Check the actual diff and release or deployment status before describing a feature as available.
- Run `node website/test-updates.mjs` and [build the site](#build-the-demos-and-documentation). The validator checks dates, ordering, duplicate days, fields and limits. [updates.blasto](updates.blasto) turns the same checked input into the [HTML page](https://blasto.dev/updates/) and [RSS feed](https://blasto.dev/updates/feed.xml) with stable links. Every date also has a page such as `/updates/2026-12-20/` with a unique title and description for sharing. The program never contacts GitHub or an AI model.
- Review the generated text, links and mobile layout. After publishing, run `node website/check-updates-live.mjs` from the same freshly built revision to compare the public page, RSS, styles and latest date link against the built files. Never commit generated files. Keep well under the compiler’s 1 MiB input and 1,024 entry limits. Archive older years before reaching either limit.

## Run Blasto on Cloudflare

[Try the greeting](https://blasto.dev/cloudflare/). The [guide page](cloudflare.blasto) builds like the homepage. Its button sends a GET request without inputs to `/api/greeting`. The [Worker](edge.mjs) reads the time in UTC and passes only the hour to [greeting.blasto](greeting.blasto). The response includes a greeting, the time and an optional Cloudflare data center code. The browser displays text. There is no polling, request body, database or model call. Each click counts as a Worker request and is subject to Cloudflare usage limits.

[build-edge.mjs](build-edge.mjs) checks the native and WASI programs, builds a Worker with `--emit=worker` and verifies the internal route. Its generated files stay outside `public/`. The public endpoint rejects query parameters and methods other than GET. The hour comes from the server. Static files keep priority on the other paths. Unknown paths use the assets binding to preserve the 404 page.

Cloudflare Workers Static Assets serves [public/](public/). The page, fonts, scripts, and demos are self-hosted. The browser runs three precompiled WebAssembly programs through [runner.js](public/runner.js), which starts a fresh [Web Worker](demo-worker.js) for the selected program. No source code is sent to a compilation service.

The [32-second film](public/blasto.mp4) plays on demand with original music and sound effects. The words appear on screen. Keep the poster, video description and [text version](../GOALS.md#the-film-in-words) in sync. **Explore the vision** pauses the film and jumps to `#projects`. From there **See how AI helps fix a bug** opens a separate walkthrough. Test playback, seeking and the narrow layout. Only the main page can load same-origin media. Demo workers keep their separate policy.

GitHub shows a [short, silent preview](../docs/blasto-demo.webp) from the same film. Its reduced-motion alternative uses the poster. Keep links to the MP4 and the text version next to the animation.

Use the [design notebook](../BRAINSTORM.md) for ideas and research. Check each feature against the released CLI before adding it to the homepage. Keep the proposed features in the roadmap until visitors can actually try them.

## A fix in five steps

The [walkthrough](https://blasto.dev/#walkthrough) uses five static panels about a missing seat. Visitors can step through the story without a GitHub account. This illustration cannot run user code, request a model, start Actions or change a repository. The final decision to release is separate from a merge. Keep the labels in [the workflow](../.github/workflows/repair.yml) and the illustrated draft consistent. Check the walkthrough at phone and desktop widths with the keyboard as well as a pointer.

The [guide](https://blasto.dev/cloudflare/#browser-example) also shows how to call `shop.seating(5)` in a separate [ticket desk example](../examples/browser/). The development build generates the JavaScript and WebAssembly files for that example. The guide displays the code as text and preserves the three fixed demos on blasto.dev.

The [hosting section](https://blasto.dev/cloudflare/#own-hosting) links to the [CGI upload guide](../examples/browser/cgi/) and [Apache and Nginx examples](../examples/browser/proxy/). Keep native programs, server configuration and CGI files outside the Cloudflare assets.

## What the browser demos can do

Only `hello`, `gate` and `cart` are available. The build embeds one module of at most 256 KiB into each worker. The page sends only arguments and the expected SHA-256. The worker rejects extra message fields and checks the embedded program against the build manifest before compiling it. The manifest catches a mismatched file. It cannot protect a page if its scripts and manifest are both replaced. Treat the entire site, including the generated Rust and WebAssembly, as public.

The worker accepts a fixed 4 MiB linear memory import and a small WASI interface for arguments, empty environment, standard output and exit. It gets no file or network functions. The page uses plain text for results. Each run allows three arguments of up to 256 UTF-8 bytes each, 4 KiB total output, and a two-second worker timeout including startup. One run can be active at a time. These limits cover the demo host, not the total memory cost of the browser. Only serve reviewed programs.

The build uses Blasto's Rust output and the same checked release settings as ordinary WASI builds. Two browser-only linker flags import memory and cap its size. Tests compare all three programs with native results, reject an incorrect hash and oversized data, and check recovery after a stalled worker.

The links to lists, loops and comparing answers describe Blasto 0.5.0. Run the examples as part of the generated documentation checks. The interactive browser still accepts only the three bundled demos.

## CLI examples on the page

The installation section links directly to the signed Windows installer, Windows ZIP, Linux x64 and Apple silicon archives and checksums. Verify the download names and checksums against the public release. The package manager panel opens with Cargo. Each option lists its own release and has a separate copy button. Verify each channel against the [installation guide](../README.md#install-with-cargo) before updating the commands. Use the source build for TypeScript-style syntax. Keep original package versions visible until a tested release ships.

The [runnable cart](../examples/migration/cart.blasto) uses the correct `total` function imported from [PHP](../examples/migration/cart.php). The browser runs the compiled WebAssembly on your device. The CLI command `target/release/blasto run examples/migration/cart.blasto -- 5 3` prints the same total of `15`. The [local HTTP guide](../docs/language/web.md) covers the native server. With `--emit=worker`, Blasto builds a [local Cloudflare Worker](../docs/language/worker.md) from the same route functions. The website serves static documentation and demos without exposing these local endpoints.

The repair panel uses a [separate cart with a bug](../examples/cart.blasto). Switch between the $8 mistake and the $15 fix. The panel illustrates a saved AI suggestion. Run the displayed command from the checkout to check that suggestion offline on native and WebAssembly builds. The [walkthrough](../docs/language/fix.md) explains how to ask a local model for a fresh fix and how to opt in to saving it.

The walkthrough links to two examples for the latest development checkout. [Browser repair](../examples/browser-repair/) checks a saved suggestion on a local copy. [Alert intake](../examples/alerts/) stores a minimal incident. Neither tool runs on the public site.

## Language reference and agent files

The current development guides show [several values on one line](https://blasto.dev/docs/#print-a-label-and-a-number). Use `src/agent/short.txt` and `src/agent/text.txt` for the current TypeScript-style language. Keep historical benchmark inputs separate from live compiler guides.

The development command `blasto doc --agent` supplies [the short guide](https://blasto.dev/llms-short.txt). Use `doc --agent=text` for [text examples](https://blasto.dev/llms-text.txt) and `doc --agent=read` for [reading examples](https://blasto.dev/llms-read.txt). Tests compare the public copies with the compiler’s text and JSON and run the examples on native and WASI. Update [the source guides](../src/agent/) with the compiler and pin the guide version in each experiment. Verify that the [offline reading prompt](../docs/language/cli.md#ask-what-a-program-prints) supplies the same reading guide as the website. The CLI adds the user’s local program and arguments only on request.

The experimental [four examples](https://blasto.dev/llms-examples.txt) are a separate download for a [small-model comparison](../benchmarks/open-model/CARDS.md). The site gets the guide from `doc --agent=examples`, compares it to `src/agent/cards.txt` and tests all four examples on native and WASI. Keep the CLI guide and recorded prompts stable while we compare options.

[docs.blasto](docs.blasto) renders the full reference and the table of contents during the build. [reference.blasto](reference.blasto) and [reference-inline.blasto](reference-inline.blasto) read the project’s Markdown subset, escape HTML and allow only absolute HTTPS links. Keep each subsection within 1,024 lines and the combined rendered text within 1 MiB. Check the page with scripts disabled. Copying, highlighting the current section and closing the mobile contents panel use browser APIs. Only **Copy Markdown** requests the raw guide.

The [Markdown chapters](../docs/language/) are the source for [/docs/](https://blasto.dev/docs/), the separate chapter downloads and the combined `/docs/language.md` and `/llms-full.txt`. [build-docs.mjs](build-docs.mjs) also creates a short `/llms.txt` index and runs `blasto doc` on [tickets.blasto](../examples/tickets.blasto) to publish its Markdown and JSON. The [web example](../examples/web.blasto) supplies route metadata for `/docs/routes.json`. The [SDK chapter](../docs/language/sdk.md) describes the optional offline toolchain. The [agent examples](../docs/language/agent-card.md) are embedded in `/llms.txt`. The syntax guide supplies `/docs/blasto.ebnf`. [Compatibility tests](../verification/syntax/v2.json) supply `/docs/syntax-v2.json`. The CLI supplies `/docs/builtins.json`. Generated files are ignored by Git.

Each chapter uses one top-level title, subheadings, paragraphs, simple lists, inline code and absolute HTTPS links. Pair each fenced `blasto` program with a fenced `output` block after a blank line. Write the exact lines printed by the program. [test-docs.mjs](test-docs.mjs) checks the examples on native and WASI, runs their declared tests, and compares diagnostic, route, import, repair and generation JSON with the CLI. Review the examples as executable code.

The [Go specification](https://go.dev/ref/spec#Notation) informed the grammar notation. [Zig’s reference](https://ziglang.org/documentation/master/) pairs programs with output. [Rust documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) informed the regression checks. The [Javadoc comment specification](https://docs.oracle.com/en/java/javase/23/docs/specs/javadoc/doc-comment-spec.html) describes attaching `///` comments to declarations. Blasto uses plain text for descriptions. The [llms.txt proposal](https://llmstxt.org/) informed the agent index.

## Build the demos and documentation

Run all commands from the repository root. Use Rust 1.88 or newer with rustup, Cargo, a C compiler and a host linker, plus Node.js 22.19+ with npm.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node website/build-edge.mjs
node website/test-edge.mjs
node website/build-demos.mjs
node website/test-demos.mjs
node website/build-docs.mjs
node website/test-docs.mjs
```

After both builds, you can [replay the cart and greeting](spec/README.md#save-and-replay-eight-results) or [include the restaurant](spec/README.md#save-the-restaurant-checks-too) to check 19 examples. To check the form itself, [compare Chromium with the offline runner](spec/README.md#measure-the-cart-in-chromium).

The script builds and runs the checked-in examples locally. It writes three `.wasm` files and an `index.json` with the source, generated Rust, and native output to `website/public/demos/`. This directory is ignored by Git. Regenerate it on a fresh checkout and after compiler or example changes.

## Check before deployment

Run a local dry run to validate the configuration and collect the static assets. It does not upload files or change DNS.

```sh
npx --yes wrangler@4.176.0 deploy --dry-run --config website/wrangler.jsonc
```

To test the live route and static files together with Cloudflare’s local server, run the following command.

```sh
npx --yes wrangler@4.176.0 dev --local --config website/wrangler.jsonc
```

Open the local URL printed by Wrangler. Visit `/cloudflare/` and click **Run on Cloudflare**. Expect the current UTC time and a greeting. The data center code may be unavailable locally. Check that `/api/greeting?hour=0` returns HTTP 400. Visit `/docs/` and `/contact/` on desktop and mobile. Check the Contact links on the homepage, docs and 404 page. Test section links, copy buttons, `/llms.txt` and `/llms-full.txt`. Run each example with its defaults and compare the result to `output` in `/demos/index.json`. In the gate demo, try a group larger than the available seats and check for `Waitlist`. In the cart demo, change the quantity to `0` and press Enter. The total should change from `15` to `0`. Only the default inputs should show “Matches native”.

On desktop and mobile, expand all four installation options in turn and check that each copy button copies only the visible commands. Check that `/missing-page` returns HTTP 404 with a link home. The [security headers](public/_headers) allow WebAssembly compilation only under `/demos/workers/`. The worker policy blocks network connections and nested workers. The page blocks inline scripts and styles.

CI builds and tests the examples on Linux and archives the static files as `blasto-dev`. The checked-in Inter and Space Grotesk Latin variable fonts are distributed with their SIL Open Font Licenses in [public/fonts/](public/fonts/). The source for each example and matching native output are visible in the generated index.

## Production target

[wrangler.jsonc](wrangler.jsonc) maps the `blasto-dev` Worker to the apex domain `blasto.dev`. The `workers.dev` subdomain and preview URLs are disabled. A production deployment requires an active Cloudflare zone and an authorized account. Check existing DNS records and routes before publishing because a Workers custom domain manages DNS and TLS for the hostname.

### Publish with GitHub Actions

Create an [account API token](https://dash.cloudflare.com/?to=/:account/api-tokens) for the Cloudflare account containing `blasto.dev`. Restrict the zone permissions to `blasto.dev` and choose a short expiry. The workflow looks up the account ID from the active zone.

| Scope | Permission | Access |
| --- | --- | --- |
| Account | Workers Scripts | Edit |
| Zone | Workers Routes | Edit |
| Zone | Zone | Read |
| Zone | DNS | Read |

Store the token as the [Actions repository secret](https://github.com/blasto333/blasto/settings/secrets/actions/new) `CLOUDFLARE_API_TOKEN`. Keep it out of commits and chat. The account permission can deploy Workers across the selected account. Revoke the token after deployment if ongoing access is unnecessary.

Run [Publish blasto.dev](https://github.com/blasto333/blasto/actions/workflows/website.yml) from `main`. With **Deploy** unchecked it compiles the pages, three browser programs and the server greeting, compares WebAssembly with native output and checks Wrangler packaging without Cloudflare credentials. Check **Deploy** to publish.

[deploy.mjs](deploy.mjs) checks the active zone, Worker routes, apex address records and existing custom domain before publishing. It uploads the Worker and assets with Wrangler and attaches only the apex using Cloudflare's single-domain API. It stops on a conflicting site. If a first deployment uploads the Worker but fails during hostname setup, check that the Worker is this build before attaching the domain in Cloudflare. [verify-live.mjs](verify-live.mjs) then checks the greeting, server time, HTTPS, the content security policy, the missing-page response and the released files against the build. DNS and certificate issuance can take longer than this check. Retry the verification separately if needed.
