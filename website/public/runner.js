import hashes from "./demos/hashes.js";

let running = false;

// Download only the selected local build. Check bounds as the body arrives,
// even when a compressed response has no usable Content-Length.
async function download(slug) {
  const response = await fetch(new URL(`./demos/${slug}.wasm`, import.meta.url), {
    mode: "same-origin", credentials: "omit", redirect: "error", signal: AbortSignal.timeout(8000),
  });
  if (!response.ok) throw new Error("Demo download failed");
  const reader = response.body.getReader();
  const buffer = new Uint8Array(256 * 1024);
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (value.length > buffer.length - size) {
      await reader.cancel();
      throw new Error("Demo too large");
    }
    buffer.set(value, size);
    size += value.length;
  }
  const bytes = buffer.subarray(0, size);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  if (btoa(String.fromCharCode(...new Uint8Array(digest))) !== hashes[slug]) {
    throw new Error("Unexpected demo build");
  }
  return bytes;
}

export async function runDemo(slug, args = []) {
  if (!["hello", "gate", "cart"].includes(slug)) throw new Error("Unknown demo");
  if (running) throw new Error("Demo already running");
  if (!Array.isArray(args) || args.length > 3 ||
      args.some(a => typeof a !== "string" || a.length > 256 || a.includes("\0"))) {
    throw new Error("Invalid argument");
  }
  const encoder = new TextEncoder();
  const argv = [slug, ...args].map(arg => encoder.encode(arg + "\0"));
  if (argv.some(a => a.length > 257)) throw new Error("Invalid argument");

  running = true;
  let worker, timer;
  try {
    const bytes = await download(slug);
    worker = new Worker(new URL("./demo-worker.js", import.meta.url), { type: "module", credentials: "omit" });
    return await new Promise((resolve, reject) => {
      timer = setTimeout(() => reject(new Error("Demo timed out")), 2000);
      worker.onerror = worker.onmessageerror = () => reject(new Error("Demo worker failed"));
      worker.onmessage = ({ data }) => {
        if (typeof data !== "string" || data.length > 4096) reject(new Error("Demo failed"));
        else resolve(data);
      };
      worker.postMessage({ bytes, argv }, [bytes.buffer]);
    });
  } finally {
    running = false;
    clearTimeout(timer);
    worker?.terminate();
  }
}
