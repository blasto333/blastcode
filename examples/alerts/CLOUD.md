# Connect a deployment's cloud logs

Use an installed cloud CLI to read one deployment's logs. [cloud-input.py](cloud-input.py) filters its JSON on your machine. The [alert receiver](README.md) saves small incident files for review through `--stdin`. This path needs Python 3.11+, the source preview of Blasto and Node.js 22+. It needs no listening port or webhook token.

The app must already log a structured `blasto.watch.v1` record as a standalone message. Ordinary exceptions, HTTP status codes and text containing “panic” do not qualify. The filter never contacts a cloud, changes an app or calls a model.

## Try it offline

In `examples/alerts`, simulate one Worker invocation and inspect the output.

```sh
python3 -B test-cloud-input.py
printf '%s\n' '{"logs":[{"message":[{"schema":"blasto.watch.v1","handler":"seats","event":"panic"}]}]}' |
  python3 cloud-input.py cloudflare --handler seats
```

```json
{"schema":"blasto.watch.v1","event":"panic","handler":"seats"}
```

## Pin one deployment

Use Bash for the examples. Replace the sample service `demo`, handler `seats` and cloud resource names together. Set `DEPLOYED_SHA` to the exact 40-character lowercase Git commit from the deployment record. Set `INCIDENT_DIR` to a fresh private queue path for this service, handler and commit. A cloud revision ID and a Git commit can differ.

```sh
set -o pipefail
collect_seat_alerts() {
  python3 cloud-input.py "$1" --handler seats |
    blasto alerts --service demo --handler seats --stdin \
      --revision "${DEPLOYED_SHA:?set the deployed commit}" \
      --queue "${INCIDENT_DIR:?choose a private queue}"
}
```

The records omit service and revision. Choose a stream or resource filter that identifies exactly one deployed version. Stop on a rollout and update the mapping. If revisions share a stream you cannot separate, skip collection. Only use trusted application logs where users cannot inject structured records. Keep raw output out of files, shell tracing and CI logs.

Choose one provider below. Login commands are optional interactive steps for an authorized operator. Use a dedicated read-only identity and existing CLI credentials where possible.

### Cloudflare Workers

[Wrangler login](https://developers.cloudflare.com/workers/wrangler/commands/general/#login) opens a browser. Run `wrangler login --scopes-list` to inspect the installed version's scopes. Export `CLOUDFLARE_ACCOUNT_ID` and set `WORKER_VERSION_ID` for the selected deployment.

```sh
wrangler login --scopes account:read user:read workers_tail:read
wrangler tail demo --version-id "${WORKER_VERSION_ID:?set the deployed version}" --format json |
  collect_seat_alerts cloudflare
```

[Wrangler tail](https://developers.cloudflare.com/workers/wrangler/commands/workers/#tail) streams multi-line JSON. The filter reads a single object or JSON string in each `logs[].message` argument array. Omit `--status error` because a handled error can have a successful invocation status. [Live logs](https://developers.cloudflare.com/workers/observability/logs/real-time-logs/) can be sampled. Stop with Ctrl+C.

### AWS CloudWatch Logs

Use a configured [IAM Identity Center profile](https://docs.aws.amazon.com/cli/latest/reference/sso/login.html) with `logs:FilterLogEvents` on the selected log group. Query one stream from the last 15 minutes. The filter reads `events[].message`.

```sh
aws sso login --profile demo-log-reader
now=$(date +%s)
aws logs filter-log-events --profile demo-log-reader --region us-east-1 \
  --log-group-name /demo/tickets --log-stream-names tickets-build-42 \
  --start-time "$(((now-900)*1000))" --end-time "$((now*1000))" \
  --filter-pattern '{ $.schema = "blasto.watch.v1" }' \
  --max-items 50 --page-size 50 --output json --no-cli-pager | collect_seat_alerts aws
```

See [filter-log-events](https://docs.aws.amazon.com/cli/latest/reference/logs/filter-log-events.html) for paging.

### Azure Monitor

Use [Azure CLI login](https://learn.microsoft.com/cli/azure/authenticate-azure-cli-interactively) and read access to the selected workspace's `ContainerLogV2` table. Set `TENANT_ID`, `SUBSCRIPTION_ID` and `WORKSPACE_ID`. Pin the container and pod for this release. The [Log Analytics query](https://learn.microsoft.com/cli/azure/monitor/log-analytics#az-monitor-log-analytics-query) returns rows with a `LogMessage` field.

```sh
az login --tenant "$TENANT_ID" --output none
az monitor log-analytics query --subscription "$SUBSCRIPTION_ID" --workspace "$WORKSPACE_ID" \
  --timespan PT15M --only-show-errors --output json \
  --analytics-query 'ContainerLogV2
    | where PodNamespace == "demo" and PodName == "tickets-42-k4z9" and ContainerName == "tickets"
    | where tostring(LogMessage) contains "blasto.watch.v1"
    | project LogMessage=tostring(LogMessage)
    | take 50' | collect_seat_alerts azure
```

### Google Cloud Logging

Use [gcloud login](https://cloud.google.com/sdk/gcloud/reference/auth/login) with Logs Viewer on a dedicated project. [Read logs](https://cloud.google.com/sdk/gcloud/reference/logging/read) for one Cloud Run revision. The filter accepts `jsonPayload` or a JSON string in `textPayload`.

```sh
gcloud auth login
gcloud logging read 'resource.type="cloud_run_revision" AND
  resource.labels.service_name="demo" AND resource.labels.location="us-central1" AND
  resource.labels.revision_name="demo-00042-abc" AND
  (jsonPayload.schema="blasto.watch.v1" OR textPayload:"blasto.watch.v1")' \
  --project=demo-project --freshness=15m --limit=50 --format=json | collect_seat_alerts gcp
```

## What reaches the receiver

The adapter accepts only the schema, an allowed handler and `panic`, `repeated_500` or `slow`. A repeated failure can include `count` equal to 3. A slow event can include both `budget_ms` and `elapsed_us` at or above the budget. Unknown fields inside the record disqualify it. Envelope metadata is discarded. Repeat `--handler` for a local allowlist, but use one handler per receiver.

Each snapshot or Worker invocation is limited to 1 MiB and 256 entries. Oversized batches exit nonzero. Malformed records and message strings over 64 KiB are skipped. The query examples are bounded samples. They do not follow pagination or guarantee complete coverage. Earlier queued incidents survive later input failures.

## Datadog and New Relic

For either service, use the [authenticated custom webhook examples](README.md#connect-a-sender). A one-time setup by an operator avoids storing cloud credentials in Blasto.

- **Datadog** supports [confidential OAuth integrations](https://docs.datadoghq.com/extend/authorization/). A [partner client](https://docs.datadoghq.com/extend/integrations/api_integration/) works only in the partner organization until Datadog publishes it. An integration can request [create_webhooks](https://docs.datadoghq.com/api/latest/webhooks-integration/create-a-webhooks-integration/) and route a chosen monitor to [`@webhook-NAME`](https://docs.datadoghq.com/integrations/webhooks/). [Log search](https://docs.datadoghq.com/api/latest/logs/search-logs-post/) separately requires `logs_read_data`.
- **New Relic** documents a user key in the [NerdGraph](https://docs.newrelic.com/docs/apis/nerdgraph/get-started/introduction-new-relic-nerdgraph/) `API-Key` header and permissions from the user's roles. Configure a [webhook destination](https://docs.newrelic.com/docs/apis/nerdgraph/examples/nerdgraph-api-notifications-destinations/), channel and [alert workflow](https://docs.newrelic.com/docs/apis/nerdgraph/examples/nerdgraph-api-workflows/). This adapter provides no New Relic OAuth sign-in.
