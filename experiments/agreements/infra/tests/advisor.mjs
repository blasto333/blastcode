import assert from "node:assert/strict";
import { askOllama, promptFor, validateAdvice } from "../advisor.mjs";

const masked = "DO_NOT_INCLUDE";
const route = {
  method: "GET", path: "/price", field: "answer", result: "u16",
  params: [{ name: "quantity", max: 5, hint: masked }], source: masked,
};
const context = {
  goal: "Each ticket costs five dollars.", needs: ["http"], credentials: masked,
  routes: [route, { ...route, path: "/name", result: "string", params: [] }],
  catalog: [{ provider: "aws", need: "database", summary: "Store records", service: "DynamoDB", excerpt: masked }],
  observations: [masked], inventory: [masked], path: masked,
};
const example = { rule: "Three tickets cost $15.", path: "/price", inputs: { quantity: 3 }, expected: 15 };
const draft = {
  provider: "cloudflare", needs: ["http"], rationale: "One handler is enough.",
  questions: ["Can an order be empty?"], promises: [example],
};

const prompt = promptFor(context);
assert.ok(prompt.includes(context.goal) && prompt.includes("DynamoDB") && prompt.includes("/price"));
assert.ok(!prompt.includes(masked));
assert.match(promptFor({ ...context, hints: ["secret", masked] }), /"requiresSecretReview":true/);
assert.throws(() => promptFor({ ...context, goal: "🧑".repeat(9000) }));
assert.deepEqual(validateAdvice(draft, context), draft);
validateAdvice({ ...draft, needs: ["http", "queue"], promises: [] }, context);
validateAdvice({ ...draft, promises: [{ ...example, path: "/name", inputs: {}, expected: "A" }] }, context);
assert.throws(() => validateAdvice(draft, { ...context, needs: ["http", "queue"] }));
for (const invalid of [
  { provider: "other" }, { needs: ["queue"] }, { needs: ["http", "http"] },
  { needs: ["http", "secret"] }, { action: "apply" }, { rationale: "" },
  { questions: [masked + "\n"] }, { questions: Array(9).fill("question") },
  { rationale: "x".repeat(501) }, { promises: [example, { ...example, expected: 14 }] },
]) assert.throws(() => validateAdvice({ ...draft, ...invalid }, context));
for (const invalid of [
  { path: "/other" }, { rule: "bad\u202e" }, { exec: "unknown" },
  { inputs: { quantity: 1, side: true } }, { inputs: {} }, { inputs: { quantity: -1 } },
  { inputs: { quantity: 1.5 } }, { inputs: { quantity: 6 } },
  { expected: "15" }, { expected: 65536 }, { expected: -1 },
  { path: "/name", inputs: {}, expected: 1 },
]) assert.throws(() => validateAdvice({ ...draft, promises: [{ ...example, ...invalid }] }, context));

const model = "qwen2.5-coder:1.5b";
const reply = JSON.stringify(draft);
const envelope = (content = reply, fields = {}) =>
  Response.json({ done: true, message: { role: "assistant", content }, ...fields });
let requests = 0;
const fetcher = async (url, options) => {
  requests++;
  assert.equal(url, "http://127.0.0.1:11434/api/chat");
  assert.equal(options.method, "POST");
  assert.ok(options.signal instanceof AbortSignal);
  assert.equal(options.redirect, "error");
  assert.equal(options.credentials, "omit");
  const message = JSON.parse(options.body);
  assert.equal(message.model, model);
  assert.equal(message.stream, false);
  assert.deepEqual(message.format.properties.promises.items.oneOf[0].properties.path, { const: "/price" });
  assert.equal(message.format.properties.promises.items.oneOf[0].properties.inputs.properties.quantity.maximum, 5);
  assert.deepEqual(message.messages, [{ role: "user", content: prompt }]);
  return envelope();
};
assert.deepEqual(await askOllama(context, model, fetcher), draft);
for (const bad of ["", null, "../model", "foo:cloud", "remote", "a:b:c", "https://example.invalid", "a".repeat(129)]) {
  await assert.rejects(askOllama(context, bad, fetcher), /local Ollama model/);
}
assert.equal(requests, 1);
for (const response of [
  new Response("bad"), new Response("x".repeat(65537)), new Response(null, { status: 302 }),
  envelope("[]"), envelope(reply, { done: false }), envelope(reply, { done_reason: "length" }),
  envelope(reply, { message: { role: "assistant", content: reply, tool_calls: [{}] } }),
  envelope(reply.replace('"expected":15', '"expected":14,"expected":15')),
  envelope(reply.replace('"expected":15', '"expected":15.00000000000000001')),
]) await assert.rejects(askOllama(context, model, async () => response));
await assert.rejects(askOllama(context, model, async () => { throw Error(masked); }),
  error => !error.message.includes(masked));
console.log("Advice checks passed. Prompts, promise bounds and mock Ollama replies verified offline.");
