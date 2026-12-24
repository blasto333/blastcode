# Web service modules

**Source preview.** Your cafe already keeps tickets, payments and deliveries in other services. These modules let a Blasto program ask those services for a record or send a small update. Each call uses the same web client as [`blasto:http`](http.md), so a native program and a Cloudflare Worker send the same request.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Look up the weather

You need an OpenWeather account and an API key. Save the key in an environment variable. Never write the key in the `.blasto` file.

Save this program as `weather.blasto`.

```text
import { current } from "blasto:openweather";

function main(): void {
    console.log(current("London"));
}
```

Build it, give it the key, then run it.

```sh
target/release/blasto build weather.blasto -o weather
export OPENWEATHER_KEY='your-api-key'
./weather
```

It prints the JSON reply from OpenWeather. A small sample looks like this.

```text
{"name":"London","weather":[{"main":"Clouds"}]}
```

The first build downloads Rust packages and can take a few minutes. No AI is involved. The program reads the key when it runs.

To try the same call against a mock server on your computer, set the base address too.

```sh
export OPENWEATHER_BASE_URL='http://127.0.0.1:8080'
```

## Keep keys out of the code

Every option holds the name of an environment variable, never its value.

```text
current("London", { tokenEnv: "CAFE_WEATHER_KEY", baseUrlEnv: "CAFE_WEATHER_URL" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

A Basic sign-in value is `name:password`. If the value has no colon, Blasto adds one, which is what EasyPost and Freshdesk expect for a key with an empty password.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const report = current("London")) {
    console.log(report);
} else (const reason) {
    console.log(reason);
}
```

When the service answers with a status outside 200 to 299, the reason is JSON such as `{"ok":false,"status":401,"code":"unauthorized"}`. Other failures keep a short text reason, such as a missing environment variable.

In `test`, every call fails with `the network is off in tests`. Use a backup so the test can still check what your program does next.

## Choose a module

Each module needs its own import. Two modules can share a name such as `track` or `listTickets`, so use [local names](stdlib.md) or import those in separate files.

| Module | What you can do | Default variables |
| --- | --- | --- |
| `blasto:appstore` | Read an App Store transaction, history, subscription or order. | `APPSTORE_TOKEN`, `APPSTORE_BASE_URL` |
| `blasto:apns` | Send a push notification to one device. | `APNS_TOKEN`, `APNS_TOPIC`, `APNS_BASE_URL` |
| `blasto:applepay` | Start an Apple Pay merchant session. | `APPLEPAY_TOKEN`, `APPLEPAY_BASE_URL` |
| `blasto:cloudkit` | Query, look up or change CloudKit records. | `CLOUDKIT_TOKEN`, `CLOUDKIT_BASE_URL` |
| `blasto:quickbooks` | Read a company or invoice, create an invoice, or run a query. | `QUICKBOOKS_TOKEN`, `QUICKBOOKS_BASE_URL` |
| `blasto:xero` | Read the organisation, invoices or contacts, or create an invoice. | `XERO_TOKEN`, `XERO_TENANT_ID`, `XERO_BASE_URL` |
| `blasto:plaid` | Create a Link token, exchange a public token, or read accounts and transactions. | `PLAID_CLIENT_ID`, `PLAID_SECRET`, `PLAID_BASE_URL` |
| `blasto:coinbase` | Read accounts or exchange rates, or send money. | `COINBASE_TOKEN`, `COINBASE_BASE_URL` |
| `blasto:zendesk` | Read, list, create or update tickets. Set `ZENDESK_BASE_URL` to your Zendesk site. | `ZENDESK_BASIC`, `ZENDESK_BASE_URL` |
| `blasto:intercom` | Read or create a contact, list conversations, or send a reply. | `INTERCOM_TOKEN`, `INTERCOM_BASE_URL` |
| `blasto:freshdesk` | Read, list, create or update tickets. Set `FRESHDESK_BASE_URL` to your Freshdesk site. | `FRESHDESK_BASIC`, `FRESHDESK_BASE_URL` |
| `blasto:shippo` | Create a shipment, read rates, buy a label, or track a parcel. | `SHIPPO_TOKEN`, `SHIPPO_BASE_URL` |
| `blasto:easypost` | Create or buy a shipment, or read and create a tracker. | `EASYPOST_KEY`, `EASYPOST_BASE_URL` |
| `blasto:ups` | Track a parcel, ask for a rate, or create a shipment. | `UPS_TOKEN`, `UPS_BASE_URL` |
| `blasto:fedex` | Track a parcel, ask for a rate, or create a shipment. | `FEDEX_TOKEN`, `FEDEX_BASE_URL` |
| `blasto:usps` | Track a parcel, ask for a rate, or create a label. | `USPS_TOKEN`, `USPS_BASE_URL` |
| `blasto:mux` | Create or read a video asset or live stream. | `MUX_BASIC`, `MUX_BASE_URL` |
| `blasto:cloudinary` | Upload, read or delete an image. The first input is the cloud name. | `CLOUDINARY_BASIC`, `CLOUDINARY_BASE_URL` |
| `blasto:elevenlabs` | Turn text into speech, or list and read voices. Speech comes back as base64. | `ELEVENLABS_KEY`, `ELEVENLABS_BASE_URL` |
| `blasto:spotify` | Read a track, playlist or profile, or search for a track. | `SPOTIFY_TOKEN`, `SPOTIFY_BASE_URL` |
| `blasto:figma` | Read a file, nodes or comments, or post a comment. | `FIGMA_TOKEN`, `FIGMA_BASE_URL` |
| `blasto:gmaps` | Geocode an address, reverse a point, or ask for directions or a distance. | `GMAPS_KEY`, `GMAPS_BASE_URL` |
| `blasto:mapbox` | Geocode a place, reverse a point, or ask for driving directions. | `MAPBOX_TOKEN`, `MAPBOX_BASE_URL` |
| `blasto:openweather` | Read current weather, a forecast, or a place name. | `OPENWEATHER_KEY`, `OPENWEATHER_BASE_URL` |

`tokenEnv` names the token, key or Basic value. `baseUrlEnv` names the base address. Leave both out to use the defaults in the table. Plaid also takes `clientIdEnv`. APNs takes `topicEnv`. Xero takes `tenantEnv`.

## Function names

- App Store: `getTransaction`, `getTransactionHistory`, `getSubscriptionStatuses`, `lookupOrder`
- APNs: `send`
- Apple Pay: `startSession`
- CloudKit: `queryRecords`, `lookupRecords`, `modifyRecords`
- QuickBooks: `getCompany`, `getInvoice`, `createInvoice`, `query`
- Xero: `getOrganisation`, `getInvoices`, `createInvoice`, `getContacts`
- Plaid: `createLinkToken`, `exchangePublicToken`, `getAccounts`, `getTransactions`
- Coinbase: `getAccounts`, `getAccount`, `sendMoney`, `getExchangeRates`
- Zendesk and Freshdesk: `getTicket`, `createTicket`, `listTickets`, `updateTicket`
- Intercom: `getContact`, `createContact`, `listConversations`, `reply`
- Shippo: `createShipment`, `getRates`, `createTransaction`, `getTracking`
- EasyPost: `createShipment`, `buyShipment`, `getTracker`, `createTracker`
- UPS, FedEx and USPS: `track`, `rate`, and `ship` or `createLabel`
- Mux: `createAsset`, `getAsset`, `createLiveStream`, `getLiveStream`
- Cloudinary: `upload`, `getResource`, `deleteResource`
- ElevenLabs: `textToSpeech`, `listVoices`, `getVoice`
- Spotify: `getTrack`, `search`, `getPlaylist`, `getMe`
- Figma: `getFile`, `getFileNodes`, `getComments`, `postComment`
- Google Maps: `geocode`, `reverseGeocode`, `directions`, `distanceMatrix`
- Mapbox: `geocode`, `reverseGeocode`, `directions`
- OpenWeather: `current`, `forecast`, `geocode`

A create or update call takes JSON text. An id uses letters, digits and `- _ . : @`. Mapbox place names and coordinates can also use spaces and commas. A Cloudinary public id can include `/`.

## Use it in a web server or a Worker

A `@GET` route can call these modules. Build a native server with `serve`, or a Worker with `build --emit=worker`. The Worker uses Cloudflare's `fetch` and reads secrets from the Worker environment.

These modules work in native programs, native servers and Cloudflare Workers. They do not work in browser, CGI, assembly or non-desktop `--target` builds.
