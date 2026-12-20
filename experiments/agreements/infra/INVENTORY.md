# What infrastructure do we already have?

Suppose a project needs a database and a local export lists `sample-db`. That gives the reviewer a name to check. Someone still needs to confirm the owner, account, region, data model, access rules, backups and whether the app may use it. A Lambda function or Worker in the list might have no HTTP endpoint.

## Supply a private snapshot

Use a separate private directory outside your checkout per provider, account, region and environment. Record scope and export time for the reviewer. Choose a trusted directory on Linux and do not modify it during the scan. Keep names private and use synthetic examples in reviews. The reader runs locally with Node 24. It never logs in to the cloud, executes files, sends data to a model or changes resources.

Use a **complete** list from the provider's console, CLI or API. Prefer a names-only projection. Keep credentials, account identifiers, environment variables, code and response bodies out of the snapshot. A raw Lambda list in particular can contain secrets. The following small JSON examples show the relevant fields. Use the exact filenames.

| File | Cloudflare |
| --- | --- |
| `workers.json` | `[{"name":"sample-worker"}]` |
| `d1.json` | `[{"name":"sample-db"}]` |
| `buckets.json` | `[{"name":"sample-files"}]` |
| `queues.json` | `[{"queue_name":"sample-jobs"}]` |
| `schedules.json` | `[{"cron":"0 12 * * *"}]` |

The reader also accepts successful Cloudflare API envelopes with `result` containing one of these arrays. R2 and schedules may nest the array under `buckets` and `schedules`, respectively. Worker records can use `script_name`. If the API identifies a script only by ID, supply a reviewed list of names instead. Trigger support covers daily UTC times only. Use a schedule export for one Worker and verify which Worker it belongs to.

| File | AWS |
| --- | --- |
| `functions.json` | `{"Functions":[{"FunctionName":"sample"}]}` |
| `tables.json` | `{"TableNames":["sample-db"]}` |
| `buckets.json` | `{"Buckets":[{"Name":"sample-files"}]}` |
| `queues.json` | `{"QueueUrls":["https://sqs.us-east-1.amazonaws.com/000000000000/sample-jobs"]}` |
| `schedules.json` | `{"Schedules":[{"Name":"sample-daily"}]}` |

For SQS the reader keeps only the queue name from the regional AWS URL. Replace the account number with twelve zeros before saving. Schedule names come from EventBridge Scheduler. DynamoDB tables require their own access patterns and data migration. A similar name does not establish SQL compatibility.

## Interpret the results

From this directory, run the following example with your own directory path.

```sh
node --input-type=module -e 'import {inventory} from "./inventory.mjs"; console.log(inventory(process.argv[1], "cloudflare"))' /path/to/snapshots
```

Only the five expected files for the selected provider are read. Each must be a regular UTF-8 file up to 1 MiB and 4,096 entries. The reader discards entire lists with malformed content, links, detected pagination, duplicate keys or unsupported names. Names are limited to simple ASCII identifiers. The output includes selected names and generic warnings only.

**Unknown means check again.** A missing list cannot establish absence. An empty list describes a single export. A stale or manually truncated export can look complete when pagination metadata is missing. Verify the scope, freshness and permissions separately before proposing changes. Never commit your inventory or use it as automatic consent to reuse a resource.
