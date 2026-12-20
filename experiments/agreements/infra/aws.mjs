// Keep the runtime independent of AWS. Only forward validated HTTP input.
const adapter = String.raw`import { handle } from "./runtime/worker.mjs";

function error(statusCode, error) {
  const headers = { "content-type": "application/json", "cache-control": "no-store" };
  if (statusCode === 405) headers.allow = "GET";
  return { statusCode, headers, body: JSON.stringify({ error }) };
}

export async function handler(event) {
  const method = event?.requestContext?.http?.method;
  // A successful return would acknowledge a scheduled job or queue delivery.
  if (event?.version !== "2.0" || typeof method !== "string") {
    throw new Error("Expected an API Gateway HTTP API v2 event.");
  }
  if (method !== "GET") return error(405, "method_not_allowed");
  const { rawPath, rawQueryString, body } = event;
  // Check before constructing a URL, which could otherwise normalize a bad path.
  // Preserve query order and duplicate fields for the Blasto argument checker.
  if (typeof rawPath !== "string" || !/^\/(?:[\w-]+(?:\/[\w-]+)*)?$/.test(rawPath) ||
      typeof rawQueryString !== "string" || !/^[\w=&]*$/.test(rawQueryString) ||
      (body != null && body !== "")) return error(400, "invalid_request");
  const url = "https://blasto.invalid" + rawPath + (rawQueryString ? "?" + rawQueryString : "");
  const response = await handle(new Request(url));
  return {
    statusCode: response.status, headers: Object.fromEntries(response.headers),
    body: await response.text(), isBase64Encoded: false,
  };
}
`;

function get(path) {
  return {
    Type: "HttpApi",
    Properties: { ApiId: { Ref: "HttpApi" }, Path: path, Method: "GET", PayloadFormatVersion: "2.0" },
  };
}

// The caller validates the common manifest. This function only makes files.
export function aws({ name, needs, cron, secrets = [] }) {
  const resources = ["API Gateway HTTP API", "AWS Lambda"];
  const notes = [
    "Review this AWS SAM plan offline. AWS resources can incur charges.",
    "The gateway requires IAM-signed GET requests. Limit which identities can invoke it.",
    "Keep the local draft private. Review packaging separately, including 0644 files and 0755 directories for Lambda.",
  ];
  const events = { Root: get("/"), Routes: get("/{proxy+}") };
  const definitions = {
    HttpApi: {
      Type: "AWS::Serverless::HttpApi",
      Properties: {
        StageName: "$default",
        Auth: { EnableIamAuthorizer: true, DefaultAuthorizer: "AWS_IAM" },
      },
    },
    App: {
      Type: "AWS::Serverless::Function",
      Properties: {
        Runtime: "nodejs22.x", Handler: "index.handler", CodeUri: "./",
        MemorySize: 256, Timeout: 5, Events: events,
      },
    },
  };

  // Resource names alone grant no data access to the HTTP function.
  const variables = {};
  if (needs.includes("database")) {
    definitions.Database = {
      Type: "AWS::DynamoDB::Table", DeletionPolicy: "Retain", UpdateReplacePolicy: "Retain",
      Properties: {
        BillingMode: "PAY_PER_REQUEST",
        AttributeDefinitions: [{ AttributeName: "id", AttributeType: "S" }],
        KeySchema: [{ AttributeName: "id", KeyType: "HASH" }],
      },
    };
    variables.DB = { Ref: "Database" };
    resources.push("DynamoDB table");
    notes.push("DB is a proposed key-value store with a string id. SQL schemas need a different design.");
  }
  if (needs.includes("objects")) {
    definitions.Objects = {
      Type: "AWS::S3::Bucket", DeletionPolicy: "Retain", UpdateReplacePolicy: "Retain",
      Properties: {
        PublicAccessBlockConfiguration: {
          BlockPublicAcls: true, BlockPublicPolicy: true, IgnorePublicAcls: true, RestrictPublicBuckets: true,
        },
      },
    };
    variables.OBJECTS = { Ref: "Objects" };
    resources.push("S3 bucket");
    notes.push("OBJECTS blocks public access. Review retention and access before storing files.");
  }
  if (needs.includes("queue")) {
    definitions.Queue = { Type: "AWS::SQS::Queue", Properties: { SqsManagedSseEnabled: true } };
    variables.QUEUE = { Ref: "Queue" };
    resources.push("SQS queue");
    notes.push("QUEUE has no producer or consumer yet. Decide how to retry and prevent duplicate work.");
  }
  if (Object.keys(variables).length) {
    definitions.App.Properties.Environment = { Variables: variables };
    notes.push("Resource references are placeholders for a future adapter. No data permissions are granted.");
  }
  if (needs.includes("schedule")) {
    const [minute, hour] = cron.split(" ");
    events.Daily = {
      Type: "ScheduleV2",
      Properties: {
        ScheduleExpression: "cron(" + minute + " " + hour + " * * ? *)",
        ScheduleExpressionTimezone: "UTC", State: "DISABLED", FlexibleTimeWindow: { Mode: "OFF" },
      },
    };
    resources.push("EventBridge Scheduler");
    notes.push("The UTC schedule is disabled. Implement the scheduled handler before enabling it.");
  }
  for (const key of secrets) {
    notes.push("Plan separate secret storage and restricted read access for " + key + ".");
  }
  const template = {
    AWSTemplateFormatVersion: "2010-09-09",
    Transform: "AWS::Serverless-2016-10-31",
    Description: "Blasto experiment for " + name,
    Resources: definitions,
  };
  return {
    files: { "template.json": JSON.stringify(template, null, 2) + "\n", "index.mjs": adapter },
    resources,
    notes,
  };
}
