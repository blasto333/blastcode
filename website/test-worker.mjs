import { parentPort, workerData } from "node:worker_threads";
switch (workerData) {
  case "hello": await import("./public/demos/workers/hello.js"); break;
  case "gate": await import("./public/demos/workers/gate.js"); break;
  case "cart": await import("./public/demos/workers/cart.js"); break;
  default: throw new Error("Unknown demo");
}
globalThis.postMessage = value => parentPort.postMessage(value);
parentPort.on("message", data => globalThis.onmessage({ data }));
