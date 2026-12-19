import { handle } from "./generated/greeting/worker.mjs";

function json(status, body) {
  const headers = { "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" };
  if (status === 405) headers.Allow = "GET";
  return Response.json(body, { status, headers });
}

export default {
  async fetch(request, env) {
    const { pathname, search } = new URL(request.url);
    if (pathname !== "/api/greeting") return env.ASSETS.fetch(request);
    if (request.method !== "GET") return json(405, { error: "method_not_allowed" });
    if (search || request.body) return json(400, { error: "invalid_request" });

    // Call the compiled handler in this Worker. Only the server's UTC hour
    // crosses into WebAssembly. There is no network call to this URL.
    const now = new Date();
    const result = handle(new Request(`https://blasto.dev/api/greeting?hour=${now.getUTCHours()}`));
    if (!result.ok) return json(500, { error: "calculation_failed" });
    const { greeting } = await result.json();
    const code = request.cf?.colo;
    const colo = typeof code === "string" && /^[A-Z]{3}$/.test(code) ? code : null;
    return json(200, { greeting, utc: now.toISOString(), colo });
  },
};
