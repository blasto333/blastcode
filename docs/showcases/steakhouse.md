# Our Website Started in a Facebook Group.

The owners of Alder & Ember, a high-end Wagyu steakhouse, post a photo in a local Facebook group. By dinner dozens of people are asking for the menu.

Maya, a server, suggests a website. Neither owner has built one, so Maya looks into it and finds Blasto Vibe.

<img src="../../website/public/vibe/dinner.jpg" width="230" alt="Sliced steak and a glass of red wine at a candlelit table">

[This story](https://blasto.dev/blog/the-last-table/) follows the fictional restaurant through a year with [Blasto Vibe](../../PLAN.md#blasto-vibe). The workspace is a proposal. You can [try the rules offline](#try-the-source-preview) today.

## Week one · A menu you can find

Blasto Vibe’s guide explains how Cloudflare can host a private workspace and a public site. It walks Jo, one of the owners, through costs, permissions and setup in the restaurant’s own Cloudflare account. Blasto Vibe would be self-hosted only, with Docker as another option.

Jo chooses an AI. Maya starts vibe coding in plain English.

> Show tonight’s menu, our hours and directions. Make it easy to read on a phone.

Maya checks the private preview on her phone. Jo approves publishing the site. Maya posts the link in the group.

## Week two · A place to book

Bookings by phone keep Maya away from her tables. Blasto Vibe suggests OpenTable and asks about an existing account. Jo reviews costs and terms directly with OpenTable, sets up the account and approves the restaurant’s booking link.

Jo asks Blasto Vibe to keep one rule with the project. **Show Reserve only with a verified link for Alder & Ember.** Guests follow it to OpenTable to choose a time and confirm.

## Month one · The right hours on Google

A guest sees old hours on Google Maps. Blasto Vibe suggests claiming the existing Google Business Profile, or creating one only if none exists. Jo claims the listing, completes verification with Google and adds the site link and matching hours.

## Month three · A request from the regulars

> Can we have the menu and Reserve button on iPhone and Android too?

Jo opens the same project in Blasto Vibe and vibe codes two Flutter apps. They reuse the website’s menu, hours and approved OpenTable link. The team can preview all three using the existing Cloudflare connection. Maya checks that a missing link hides **Reserve** on every screen.

## Month four · A private tasting

Blasto Vibe suggests Codemagic to build the Flutter apps in the cloud. It asks about an existing account first. Jo reviews costs and grants access at Codemagic, then approves one private build.

With Jo’s permission, Codemagic sends the iOS build to TestFlight and the Android build to Google Play internal testing for staff to try. Each public release needs separate approval.

## First anniversary · One change before dinner

> Tomorrow, switch the charred asparagus to wild mushrooms. Leave tonight’s menu alone.

Jo changes one menu in Blasto Vibe. The team checks the website and both apps before Jo approves it. The link Maya posted a year ago still works.

## Try the source preview

Switch **Tonight** to **Tomorrow** in the [story](https://blasto.dev/blog/the-last-table/). Both [menu previews](../../website/dining.blasto) should switch from charred asparagus ($16) to wild mushrooms ($18). The phone is an illustration on the page.

From the repository root with Node 24, compare the [saved examples](../../ai/README.md#review-an-apps-services).

```sh
node ai/vibe.mjs steakhouse develop
node ai/vibe.mjs steakhouse build
node ai/vibe.mjs steakhouse deploy
node ai/vibe.mjs shop build
node ai/vibe.mjs shop develop
```

- **Develop** shows Cloudflare with the restaurant group’s **Menu preview** label. **Deploy** shows only the app’s **Dining site** label.
- **Build** suggests Codemagic and asks about an existing account. The shop already lists Codemagic and skips the question. Its **Catalog archive** label belongs to the shop’s account and stays out of the restaurant’s view.

The samples use fictional connections and handwritten replies. Blasto Vibe would give the AI only the details needed for the task. Secret values stay private. Group and account access would require an explicit link to the app.

For the source preview after 0.5.0, use Rust 1.88 and the `wasm32-wasip1` target. Build from this checkout and run the [two rules](../../website/spec/README.md#check-the-reserve-link-and-a-private-build) and the separate [last-table example](../../website/test-steakhouse.mjs).

```sh
cargo build --release --locked
node website/test-growth.mjs
node website/test-steakhouse.mjs
```

Blasto Spec checks eight examples on native and WASI. **Reserve** needs a verified link. A private build needs a connected account and the owner’s approval. The examples use yes or no inputs. They never contact a service, verify a real link, run a model or build an app.

> **What about the last table?** The [three counts](../../website/spec/steakhouse.json) cover a single call. Two requests together return one confirmation. Two separate calls can each return one. The helper stores no bookings. [Testing simultaneous requests and retries](../../PLAN.md#test-the-last-table) remains future work.
