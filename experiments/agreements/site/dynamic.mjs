import site from "./worker.mjs";
import { invoke } from "../generated/invoke.mjs";
import security from "../generated/headers.json";
import home from "../generated/home.wasm";
import cloudflare from "../generated/cloudflare.wasm";
import docs from "../generated/docs.wasm";
import contact from "../generated/contact.wasm";
import delivery from "../generated/delivery.wasm";
import missing from "../generated/missing.wasm";

// Only these reviewed modules can run. Paths never become filenames.
const pages = new Map([
  ["/", home], ["/cloudflare/", cloudflare], ["/docs/", docs],
  ["/contact/", contact], ["/delivery/", delivery], ["/404.html", missing],
]);

function render(program, method) {
  const headers = new Headers(security);
  headers.set("Cache-Control", "no-store");
  if (method !== "GET" && method !== "HEAD") {
    headers.set("Allow", "GET, HEAD");
    return new Response(null, { status: 405, headers });
  }
  try {
    // The shared WASI helper strips the final newline from stdout. Restore
    // that byte so the result matches the page written by the native build.
    const body = method === "HEAD" ? null : invoke(program, [], 256 * 1024 - 1) + "\n";
    headers.set("Content-Type", "text/html; charset=utf-8");
    headers.set("X-Blasto-Render", "wasm");
    return new Response(body, { status: program === missing ? 404 : 200, headers });
  } catch {
    return new Response(null, { status: 500, headers });
  }
}

export default {
  async fetch(request, env) {
    const { pathname } = new URL(request.url);
    const page = pages.get(pathname);
    if (page) return render(page, request.method);

    // Pass API calls and non-HTML assets through unchanged. Let the Blasto
    // missing page handle unknown paths after checking the assets binding.
    const result = await site.fetch(request, env);
    if (result.status === 404 && (request.method === "GET" || request.method === "HEAD")) {
      return render(missing, request.method);
    }
    return result;
  },
};
