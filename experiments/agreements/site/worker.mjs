import website from "../../../website/edge.mjs";
import { handle } from "../generated/shipping/worker.mjs";

export default {
  fetch(request, env) {
    const { pathname } = new URL(request.url);
    // The compiled adapter checks the HTTP method, query shape and choice
    // bounds before calling Wasm. Expose only these two demo operations.
    if (pathname === "/api/decision" || pathname === "/api/preferred") {
      return handle(request);
    }
    return website.fetch(request, env);
  },
};
