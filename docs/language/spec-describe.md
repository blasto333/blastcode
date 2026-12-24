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

Older versions, 1 through 4, describe one operation. They list the inputs, the expected output, and saved examples. `blasto spec check` validates those older files and can compare saved results against the examples. Version 5 files are checked with `node spec/contracts.mjs check`, which can also compare two services and flag a breaking change. The released 0.7.0 `blasto spec check` does not accept version 5 files.

## Example BlastoSpec files

This is the cart spec in this repository, [`spec/cart.blastospec`](../../spec/cart.blastospec). It is a version 2 file.

```json
{
  "version": 2,
  "operation": "cart.total.v1",
  "revision": 1,
  "purpose": "Show the total price of identical items in cents.",
  "inputs": {
    "price": { "min": 0, "max": 65535, "unit": "cents" },
    "quantity": { "min": 0, "max": 65535, "unit": "items" }
  },
  "output": { "min": 0, "max": 4294967295, "unit": "cents" },
  "examples": [
    {
      "id": "three",
      "rule": "Three items at five cents each cost fifteen cents.",
      "inputs": { "price": 5, "quantity": 3 },
      "expected": 15
    },
    {
      "id": "empty",
      "rule": "With no items, the total is zero.",
      "inputs": { "price": 5, "quantity": 0 },
      "expected": 0
    },
    {
      "id": "free",
      "rule": "A free item adds nothing to the total.",
      "inputs": { "price": 0, "quantity": 3 },
      "expected": 0
    }
  ]
}
```

This is a public version 5 service example, [`spec/examples/service-provider.blastospec`](../../spec/examples/service-provider.blastospec). It describes a class booking API with seats and reservations.

```json
{
  "version": 5,
  "kind": "service",
  "service": "class-api",
  "repo": "example/class-api",
  "revision": 1,
  "purpose": "Keep the seat count for each pottery class and save bookings.",
  "runtime": ["node"],
  "compatibility": {
    "policy": "additive-only",
    "min_client_api_version": "v1",
    "supports_unupdated_clients": true,
    "rules": ["Add new fields. Keep the old ones."]
  },
  "invariants": [
    { "id": "no-overbooking", "rule": "Never book more seats than the class has left.", "severity": "must" }
  ],
  "provides": [
    {
      "id": "class.bookings",
      "api_version": "v1",
      "capabilities": ["seats.read", "bookings.create"],
      "envelope": {
        "success_fields": ["data"],
        "error_fields": ["error"],
        "content_type": "application/json"
      },
      "compatibility": { "additive_only": true, "defaults_for_missing_fields": true },
      "endpoints": [
        {
          "method": "GET",
          "path": "/v1/classes/{id}",
          "auth": "none",
          "response_fields": {
            "name": { "type": "string" },
            "seats_left": { "type": "integer", "description": "Seats still open" }
          }
        },
        {
          "method": "POST",
          "path": "/v1/bookings",
          "auth": "bearer",
          "request_fields": {
            "class_id": { "type": "string", "required": true },
            "guests": { "type": "integer", "required": true, "default": 1 }
          },
          "response_fields": {
            "booking_id": { "type": "string" },
            "seats_left": { "type": "integer" }
          }
        }
      ]
    }
  ],
  "consumes": []
}
```

## Example description for a class booking app

Here is a short offline-style description of the class and cart examples in this repository.

A teacher runs a pottery class with five seats. The class starts empty. Each check-in uses one seat. Undo puts a seat back. Reset starts the next class. Two arrivals leave three seats. Five arrivals fill the room.

A shop cart multiplies a price by a quantity and shows the total in cents. An empty cart costs nothing. A free item adds nothing. Price and quantity can each be from 0 to 65,535.

### What the examples cover

The class file lists the starting seats, the actions and the expected seats after each step. The cart file lists prices, quantities and the totals a visitor should see.

### What is missing or undecided

The class examples do not cover a waiting list, payments or shared devices. The cart examples do not cover tax, discounts or delivery. A description does not check or approve a rule. Compare the text with the spec files before you share it.
