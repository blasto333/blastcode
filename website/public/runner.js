import hashes from "./demos/hashes.js";

let running = false;

// Each URL contains a single prebuilt program. Messages cannot supply code.
const demos = new Map([
  ["hello", new URL("./demos/workers/hello.js", import.meta.url)],
  ["gate", new URL("./demos/workers/gate.js", import.meta.url)],
  ["cart", new URL("./demos/workers/cart.js", import.meta.url)],
]);

export async function runDemo(slug, args = []) {
  if (!demos.has(slug)) throw new Error("Unknown demo");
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
    worker = new Worker(demos.get(slug), { type: "module", credentials: "omit" });
    return await new Promise((resolve, reject) => {
      timer = setTimeout(() => reject(new Error("Demo timed out")), 2000);
      worker.onerror = worker.onmessageerror = () => reject(new Error("Demo worker failed"));
      worker.onmessage = ({ data }) => {
        if (typeof data !== "string" || data.length > 4096) reject(new Error("Demo failed"));
        else resolve(data);
      };
      worker.postMessage({ expected: hashes[slug], argv });
    });
  } finally {
    running = false;
    clearTimeout(timer);
    worker?.terminate();
  }
}
