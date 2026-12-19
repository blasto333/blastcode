import { parentPort } from "node:worker_threads";
import "./public/demo-worker.js";

globalThis.postMessage = value => parentPort.postMessage(value);
parentPort.on("message", data => globalThis.onmessage({ data }));
