import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { checkCompatibility, checkCrossRepoContracts, readJsonUnique, validateServiceSpec } from "./contracts.mjs";

const at = name => fileURLToPath(new URL(name, import.meta.url));
const providerFile = at("examples/service-provider.blastospec");
const consumerFile = at("examples/service-consumer.blastospec");
const tmp = mkdtempSync(join(tmpdir(), "contracts-"));
after(() => rmSync(tmp, { recursive: true, force: true }));

// Return a fresh example after applying an optional edit.
function load(file, edit) {
  const spec = JSON.parse(readFileSync(file, "utf8"));
  edit?.(spec);
  return spec;
}
const provider = edit => load(providerFile, edit);
const consumer = edit => load(consumerFile, edit);

function write(data, name = "input.json") {
  const file = join(tmp, name);
  writeFileSync(file, typeof data === "string" || Buffer.isBuffer(data) ? data : JSON.stringify(data));
  return file;
}

function run(code, ...args) {
  const result = spawnSync(process.execPath, [at("contracts.mjs"), ...args], { encoding: "utf8", timeout: 5000 });
  assert.equal(result.status, code, result.stderr + result.stdout);
  assert.equal(result.stderr, "");
  return JSON.parse(result.stdout);
}

test("reads unique keys, including braces and colons inside text", () => {
  const data = { a: '{"a": 1}, "a":', b: [{ a: 1 }, { a: 2 }], 'q"\\': { a: "\\" } };
  assert.deepEqual(readJsonUnique(write(JSON.stringify(data, null, 2))), data);
});

test("rejects duplicate keys at any depth", () => {
  for (const json of ['{"a":1,"a":1}', '{"a":1,"\\u0061":2}', '{"x":[{"b":{},"a":1,"b" :2}]}',
    '{"__proto__":1,"__proto__":2}']) {
    assert.throws(() => readJsonUnique(write(json)), /Duplicate key/, json);
  }
});

test("rejects unsafe or malformed files", t => {
  const bad = [tmp, join(tmp, "absent.json"), write("{", "broken.json"), write("", "empty.json"),
    write(Buffer.from([0x22, 0xff, 0x22]), "encoding.json"),
    write('"' + "a".repeat(256 * 1024 - 1) + '"', "large.json")];
  for (const file of bad) assert.throws(() => readJsonUnique(file), /256 KiB/, file);
  assert.equal(readJsonUnique(write('"' + "a".repeat(256 * 1024 - 2) + '"')).length, 256 * 1024 - 2);
  if (process.platform === "win32") return t.diagnostic("Skipped the link check on Windows.");
  const link = join(tmp, "link.json");
  symlinkSync(providerFile, link);
  assert.throws(() => readJsonUnique(link), /256 KiB/);
});

test("accepts both examples", () => {
  assert.deepEqual(validateServiceSpec(provider()),
    { state: "valid", service: "class-api", provides: 1, consumes: 0, invariants: 1 });
  assert.deepEqual(validateServiceSpec(consumer()),
    { state: "valid", service: "class-website", provides: 0, consumes: 1, invariants: 1 });
});

test("accepts every optional field", () => {
  const spec = provider(s => {
    s.architecture = {
      boundaries: ["Only this service writes bookings."],
      storage: { durable_backends: ["sqlite"], blob_backends: [], worker_local_rules: [] },
      auth: { mechanisms: ["bearer"], rbac_scopes: [], mfa_methods: [], invariants: [] },
      vcs_providers: ["github"],
      client_parity: { counterpart_repo: "example/class-app", rules: [] },
    };
    s.provides[0].discovery_endpoint = "/v1/about";
    s.provides[0].compatibility.min_supported_version = "v1";
    s.provides[0].endpoints[0].notes = "Public";
    s.provides[0].endpoints[1].request_fields.guests.default = null;
  });
  assert.equal(validateServiceSpec(spec).state, "valid");
  spec.architecture = {};
  assert.equal(validateServiceSpec(spec).state, "valid");
});

test("names the field for each schema error", () => {
  const cases = [
    ["version", s => { s.version = 4; }],
    ["kind", s => { s.kind = "app"; }],
    ["service", s => { s.service = "Class"; }],
    ["repo", s => { s.repo = "class-api"; }],
    ["revision", s => { s.revision = 0; }],
    ["revision", s => { s.revision = 1.5; }],
    ["purpose", s => { s.purpose = " "; }],
    ["purpose", s => { s.purpose = "a".repeat(401); }],
    ["runtime", s => { s.runtime = []; }],
    ["runtime[0]", s => { s.runtime = [""]; }],
    ["compatibility.policy", s => { s.compatibility.policy = "none"; }],
    ["compatibility.rules", s => { delete s.compatibility.rules; }],
    ["compatibility.supports_unupdated_clients", s => { s.compatibility.supports_unupdated_clients = "yes"; }],
    ["invariants[0].severity", s => { s.invariants[0].severity = "may"; }],
    ["invariants[1]", s => { s.invariants.push(s.invariants[0]); }],
    ["provides", s => { s.provides = {}; }],
    ["provides[0]", s => { s.provides = [null]; }],
    ["provides[1]", s => { s.provides.push(s.provides[0]); }],
    ["provides[0].id", s => { s.provides[0].id = "Class"; }],
    ["provides[0].api_version", s => { s.provides[0].api_version = ""; }],
    ["provides[0].discovery_endpoint", s => { s.provides[0].discovery_endpoint = "about"; }],
    ["provides[0].capabilities[2]", s => { s.provides[0].capabilities.push("seats.read"); }],
    ["provides[0].envelope.content_type", s => { delete s.provides[0].envelope.content_type; }],
    ["provides[0].compatibility.additive_only", s => { s.provides[0].compatibility.additive_only = 1; }],
    ["provides[0].endpoints[0].method", s => { s.provides[0].endpoints[0].method = "get"; }],
    ["provides[0].endpoints[0].path", s => { s.provides[0].endpoints[0].path = "v1"; }],
    ["provides[0].endpoints[0].auth", s => { s.provides[0].endpoints[0].auth = "basic"; }],
    ["provides[0].endpoints[2]", s => { s.provides[0].endpoints.push(s.provides[0].endpoints[0]); }],
    ["provides[0].endpoints[0].response_fields.name.type",
      s => { delete s.provides[0].endpoints[0].response_fields.name.type; }],
    ["architecture.storage.blob_backends",
      s => { s.architecture = { storage: { durable_backends: [], worker_local_rules: [] } }; }],
    ["extra", s => { s.extra = true; }],
    ["constructor", s => { s.constructor = true; }],
    ["consumes", s => { delete s.consumes; }],
  ];
  for (const [path, edit] of cases) {
    const { state, errors } = validateServiceSpec(provider(edit));
    assert.equal(state, "invalid", path);
    assert.equal(errors.length, 1, path + "\n" + errors.join("\n"));
    assert.ok(errors[0].startsWith(path + ": "), errors[0]);
  }
  for (const key of ["service", "interface", "api_version", "required_capabilities", "required_endpoints", "fallback_behavior"]) {
    const { errors } = validateServiceSpec(consumer(s => { delete s.consumes[0][key]; }));
    assert.deepEqual(errors, ["consumes[0]." + key + ": required"]);
  }
  for (const value of [null, [], "spec", 5]) assert.equal(validateServiceSpec(value).state, "invalid");
});

test("matches the example pair in either order", () => {
  assert.deepEqual(checkCrossRepoContracts([provider(), consumer()], { strictAll: true }),
    { state: "contracts-match", services: ["class-api", "class-website"], checked: 1, unresolved: [] });
  assert.equal(checkCrossRepoContracts([consumer(), provider()]).state, "contracts-match");
});

test("reports each way the apps can disagree", () => {
  const api = s => s.provides[0];
  const cases = [
    [{ kind: "missing-interface" }, s => { api(s).id = "class.other"; }],
    [{ kind: "api-version", expected: "v1", actual: "v2" }, s => { api(s).api_version = "v2"; }],
    [{ kind: "missing-capability", capability: "seats.read" }, s => { api(s).capabilities.shift(); }],
    [{ kind: "missing-endpoint", endpoint: "GET /v1/classes/{id}" }, s => { api(s).endpoints.shift(); }],
    [{ kind: "missing-endpoint", endpoint: "POST /v1/bookings" }, s => { api(s).endpoints[1].method = "PUT"; }],
    [{ kind: "missing-response-field", endpoint: "GET /v1/classes/{id}", field: "seats_left" },
      s => { delete api(s).endpoints[0].response_fields.seats_left; }],
    [{ kind: "unknown-request-field", endpoint: "POST /v1/bookings", field: "class_id" },
      s => { delete api(s).endpoints[1].request_fields.class_id; }],
    [{ kind: "omitted-request-field", endpoint: "POST /v1/bookings", field: "guests" },
      s => { delete api(s).endpoints[1].request_fields.guests.default; }],
  ];
  for (const [expected, edit] of cases) {
    const { state, mismatches } = checkCrossRepoContracts([provider(edit), consumer()]);
    assert.equal(state, "contract-mismatch");
    assert.deepEqual(mismatches,
      [{ consumer: "class-website", service: "class-api", interface: "class.bookings", ...expected }]);
  }
});

test("compares fields only when they are declared", () => {
  const quiet = provider(s => {
    for (const endpoint of s.provides[0].endpoints) {
      delete endpoint.request_fields;
      delete endpoint.response_fields;
    }
  });
  assert.equal(checkCrossRepoContracts([quiet, consumer()]).state, "contracts-match");
  const silent = consumer(s => { delete s.consumes[0].required_endpoints[1].required_request_fields; });
  assert.equal(checkCrossRepoContracts([provider(), silent]).state, "contracts-match");
  const empty = consumer(s => { s.consumes[0].required_endpoints[1].required_request_fields = []; });
  assert.deepEqual(checkCrossRepoContracts([provider(), empty]).mismatches.map(m => m.field), ["class_id"]);
  const inherited = consumer(s => { s.consumes[0].required_endpoints[0].required_response_fields = ["toString"]; });
  assert.deepEqual(checkCrossRepoContracts([provider(), inherited]).mismatches.map(m => m.field), ["toString"]);
});

test("reports duplicate services and interfaces", () => {
  const sameName = provider(s => { s.provides = []; });
  assert.deepEqual(checkCrossRepoContracts([provider(), sameName]).mismatches,
    [{ kind: "duplicate-service", service: "class-api" }]);
  const sameInterface = provider(s => { s.service = "class-copy"; });
  assert.deepEqual(checkCrossRepoContracts([provider(), sameInterface]).mismatches,
    [{ kind: "duplicate-interface", interface: "class.bookings", services: ["class-api", "class-copy"] }]);
});

test("fails on unresolved services only with strict-all", () => {
  const specs = [provider(), consumer(s => { s.consumes[0].service = "mailer"; })];
  const relaxed = checkCrossRepoContracts(specs);
  assert.equal(relaxed.state, "contracts-match");
  assert.deepEqual(relaxed.unresolved, ["mailer"]);
  assert.equal(relaxed.checked, 0);
  const strict = checkCrossRepoContracts(specs, { strictAll: true });
  assert.equal(strict.state, "contract-mismatch");
  assert.deepEqual(strict.mismatches.map(m => m.kind), ["unresolved-service"]);
});

test("lists safe additions", () => {
  assert.deepEqual(checkCompatibility(provider(), provider()), { state: "compatible", additive_changes: [] });
  const next = provider(s => {
    const [api] = s.provides;
    api.capabilities.push("bookings.cancel");
    api.endpoints[0].response_fields.teacher = { type: "string" };
    api.endpoints[1].request_fields.note = { type: "string" };
    api.endpoints[1].request_fields.language = { type: "string", required: true, default: "en" };
    api.endpoints.push({ method: "DELETE", path: "/v1/bookings/{id}", auth: "bearer",
      request_fields: { reason: { type: "string", required: true } } });
    s.provides.push({ ...api, id: "class.reviews" });
  });
  assert.equal(validateServiceSpec(next).state, "valid");
  const { state, additive_changes: changes } = checkCompatibility(next, provider());
  assert.equal(state, "compatible");
  assert.deepEqual(changes.map(c => [c.kind, c.capability ?? c.field ?? c.endpoint ?? c.interface]), [
    ["added-capability", "bookings.cancel"],
    ["added-response-field", "teacher"],
    ["added-request-field", "note"],
    ["added-request-field", "language"],
    ["added-endpoint", "DELETE /v1/bookings/{id}"],
    ["added-interface", "class.reviews"],
  ]);
});

test("reports each breaking change", () => {
  const post = s => s.provides[0].endpoints[1];
  const cases = [
    ["removed-interface", s => { s.provides = []; }],
    ["changed-api-version", s => { s.provides[0].api_version = "v2"; }],
    ["removed-capability", s => { s.provides[0].capabilities.pop(); }],
    ["removed-endpoint", s => { s.provides[0].endpoints.pop(); }],
    ["removed-response-field", s => { delete post(s).response_fields.booking_id; }],
    ["retyped-response-field", s => { post(s).response_fields.booking_id.type = "integer"; }],
    ["required-request-field", s => { post(s).request_fields.email = { type: "string", required: true }; }],
    ["required-request-field", s => { delete post(s).request_fields.guests.default; }],
    ["weakened-additive-only", s => { s.provides[0].compatibility.additive_only = false; }],
    ["weakened-supports-unupdated-clients", s => { s.compatibility.supports_unupdated_clients = false; }],
  ];
  for (const [kind, edit] of cases) {
    const result = checkCompatibility(provider(edit), provider());
    assert.equal(result.state, "breaking-change", kind);
    assert.deepEqual(result.breaking_changes.map(c => c.kind), [kind]);
    assert.deepEqual(result.additive_changes, []);
  }
});

test("allows stronger promises and relaxed requests", () => {
  const base = provider(s => {
    s.compatibility.supports_unupdated_clients = false;
    s.provides[0].compatibility.additive_only = false;
  });
  const next = provider(s => { s.provides[0].endpoints[1].request_fields.class_id.required = false; });
  assert.equal(checkCompatibility(next, base).state, "compatible");
});

test("command line returns the documented states and exit codes", () => {
  assert.deepEqual(run(0, "check", providerFile), validateServiceSpec(provider()));
  assert.deepEqual(run(0, "check", "--json", providerFile), validateServiceSpec(provider()));
  assert.equal(run(0, "check", providerFile, consumerFile, "--strict-all", "--json").state, "contracts-match");
  assert.equal(run(4, "check", consumerFile, "--strict-all").state, "contract-mismatch");
  assert.equal(run(0, "check", providerFile, "--against", providerFile).state, "compatible");

  const removed = write(provider(s => { s.provides = []; }), "removed.json");
  assert.equal(run(3, "check", removed, "--against", providerFile).state, "breaking-change");
  assert.equal(run(4, "check", removed, consumerFile).state, "contract-mismatch");

  const invalid = write(provider(s => { s.version = 4; }), "invalid.json");
  assert.deepEqual(run(1, "check", invalid), { state: "invalid", errors: ["version: use 5"] });
  assert.deepEqual(run(1, "check", invalid, consumerFile).errors, [invalid + ": version: use 5"]);
  assert.deepEqual(run(1, "check", providerFile, "--against", invalid).errors, [invalid + ": version: use 5"]);
  assert.match(run(1, "check", write('{"a":1,"a":2}')).errors[0], /Duplicate key "a"/);
  assert.match(run(1, "check", consumerFile, "--against", providerFile).errors[0], /same service/);
});

test("command line rejects incorrect usage", () => {
  for (const args of [[], ["check"], ["verify", providerFile], ["check", providerFile, "--other"],
    ["check", providerFile, "--against"], ["check", providerFile, "--against", "--json"],
    ["check", providerFile, consumerFile, "--against", providerFile],
    ["check", providerFile, "--strict-all", "--against", providerFile]]) {
    assert.equal(run(1, ...args).state, "invalid", args.join(" "));
  }
});
