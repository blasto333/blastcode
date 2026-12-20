// Input comes from the shared manifest validator. Keep the adapter independent
// of app text and pass only the HTTP request to the compiled GET runtime.
export function cloudflare(app) {
  const { name, needs, cron, secrets = [] } = app;
  const config = {
    name: name + "-local",
    main: "index.mjs",
    compatibility_date: "2025-09-01",
    workers_dev: false,
    preview_urls: false,
    dev: { ip: "127.0.0.1" },
  };
  const resources = ["Cloudflare Worker"];
  const notes = [
    "Run Wrangler dev with --local on 127.0.0.1. Only compiled GET routes run.",
    "Bindings describe setup. The compiled program cannot access storage or secrets.",
  ];
  if (needs.includes("database")) {
    config.d1_databases = [{
      binding: "DB", database_name: name + "-db", database_id: name + "-local-db",
    }];
    resources.push("D1 database");
    notes.push("DB uses a local placeholder ID. Review the SQL schema and migrations separately.");
  }
  if (needs.includes("objects")) {
    config.r2_buckets = [{ binding: "OBJECTS", bucket_name: name + "-objects" }];
    resources.push("R2 bucket");
    notes.push("Decide who can read and write OBJECTS and when files expire.");
  }
  if (needs.includes("queue")) {
    config.queues = { producers: [{ binding: "QUEUE", queue: name + "-jobs" }] };
    resources.push("Cloudflare Queue");
    notes.push("QUEUE has only a producer binding. Define a consumer, retry limits and duplicate handling.");
  }
  if (needs.includes("schedule")) {
    config.triggers = { crons: [cron] };
    resources.push("Cron Trigger");
    notes.push("The UTC schedule has no job yet. The scheduled handler fails explicitly until one is implemented.");
  }
  for (const key of secrets) {
    notes.push("Configure " + key + " separately as a Worker secret. Keep its value out of the manifest.");
  }

  const schedule = needs.includes("schedule") ? `
  scheduled(controller) {
    controller.noRetry();
    throw new Error("This preview has no scheduled job.");
  },` : "";
  const worker = `import { handle } from "./runtime/worker.mjs";

export default {
  fetch(request) {
    const host = new URL(request.url).hostname;
    if (host !== "127.0.0.1" && host !== "localhost") return new Response(null, { status: 403 });
    return handle(request);
  },${schedule}
};
`;
  return {
    files: { "wrangler.jsonc": JSON.stringify(config, null, 2) + "\n", "index.mjs": worker },
    resources,
    notes,
  };
}
