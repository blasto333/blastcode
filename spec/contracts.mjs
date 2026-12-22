#!/usr/bin/env node
// Node 20 or later. Service specs are data. Nothing here runs a service or opens a connection.
import { closeSync, constants, fstatSync, openSync, readSync, realpathSync } from "node:fs";
import { pathToFileURL } from "node:url";

const limit = 256 * 1024;
const usage = "Usage: node spec/contracts.mjs check <spec.json> [more.json...] [--against <base.json>] [--strict-all] [--json]";

// Read a regular UTF-8 JSON file. Throw if it is unsafe, malformed or repeats a key.
export function readJsonUnique(path) {
  let fd, text, data;
  try {
    fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const info = fstatSync(fd);
    if (!info.isFile() || info.size > limit) throw new Error("size");
    const bytes = Buffer.alloc(info.size + 1);
    if (readSync(fd, bytes) !== info.size) throw new Error("size");
    text = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, info.size));
    data = JSON.parse(text);
  } catch {
    throw new Error("Use a regular UTF-8 JSON file up to 256 KiB.");
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
  // The text is valid JSON, so only braces, strings and the colon after a key matter.
  // Decode each key first so that "a" and "\u0061" count as the same name.
  const objects = [];
  for (const [token, colon] of text.matchAll(/"(?:[^"\\]|\\.)*"(\s*:)?|[{}]/g)) {
    if (token === "{") objects.push(new Set());
    else if (token === "}") objects.pop();
    else if (colon) {
      const key = JSON.parse(token.slice(0, -colon.length));
      if (objects.at(-1).has(key)) throw new Error("Duplicate key " + JSON.stringify(key) + ".");
      objects.at(-1).add(key);
    }
  }
  return data;
}

// Each schema rule is a function that adds every problem it finds to `errors`.
const rule = (test, hint) => (value, at, errors) => {
  if (!test(value)) errors.push(at + ": " + hint);
};
const isRecord = value => value !== null && typeof value === "object" && !Array.isArray(value);
const isText = value => typeof value === "string" && value.trim() !== "";
const text = rule(isText, "use non-empty text");
const flag = rule(value => typeof value === "boolean", "use true or false");
const matching = pattern => rule(value => typeof value === "string" && pattern.test(value), "must match " + pattern);
const oneOf = (...values) => rule(value => values.includes(value), "use " + values.map(v => JSON.stringify(v)).join(" or "));

const itself = value => value;
const list = (item, { min = 0, unique } = {}) => (value, at, errors) => {
  if (!Array.isArray(value)) return errors.push(at + ": use a list");
  if (value.length < min) errors.push(at + ": add at least " + min);
  const seen = new Set();
  value.forEach((entry, i) => {
    item(entry, at + "[" + i + "]", errors);
    const key = unique === itself || (unique && isRecord(entry)) ? unique(entry) : undefined;
    if (key === undefined) return;
    if (seen.has(key)) errors.push(at + "[" + i + "]: repeats " + JSON.stringify(key));
    seen.add(key);
  });
};

const shape = (required, optional = {}) => (value, at, errors) => {
  if (!isRecord(value)) return errors.push((at || "spec") + ": use an object");
  const path = key => (at ? at + "." : "") + key;
  for (const key of Object.keys(required)) {
    if (!Object.hasOwn(value, key)) errors.push(path(key) + ": required");
  }
  for (const key of Object.keys(value)) {
    const check = Object.hasOwn(required, key) ? required[key] : Object.hasOwn(optional, key) && optional[key];
    if (check) check(value[key], path(key), errors);
    else errors.push(path(key) + ": unknown field");
  }
};

const mapOf = item => (value, at, errors) => {
  if (!isRecord(value)) return errors.push(at + ": use an object");
  for (const [key, entry] of Object.entries(value)) item(entry, at + "." + key, errors);
};

const texts = list(text);
const serviceId = matching(/^[a-z][a-z0-9_-]{0,47}$/);
const interfaceId = matching(/^[a-z][a-z0-9_.-]{0,63}$/);
const route = rule(value => typeof value === "string" && value.startsWith("/"), 'start with "/"');
const method = oneOf("GET", "POST", "PUT", "PATCH", "DELETE", "WS");
const fields = mapOf(shape({ type: text }, { required: flag, default: () => {}, description: text }));
const endpointName = endpoint => endpoint.method + " " + endpoint.path;

const provided = shape({
  id: interfaceId,
  api_version: text,
  capabilities: list(text, { unique: itself }),
  envelope: shape({ success_fields: texts, error_fields: texts, content_type: text }),
  compatibility: shape({ additive_only: flag, defaults_for_missing_fields: flag }, { min_supported_version: text }),
  endpoints: list(shape({
    method,
    path: route,
    auth: oneOf("none", "bearer", "session", "bearer_or_session", "worker_token"),
  }, { request_fields: fields, response_fields: fields, notes: text }), { unique: endpointName }),
}, { discovery_endpoint: route });

const consumed = shape({
  service: serviceId,
  interface: interfaceId,
  api_version: text,
  required_capabilities: texts,
  required_endpoints: list(shape({ method, path: route },
    { required_request_fields: texts, required_response_fields: texts })),
  fallback_behavior: text,
});

const architecture = shape({}, {
  boundaries: texts,
  storage: shape({ durable_backends: texts, blob_backends: texts, worker_local_rules: texts }),
  auth: shape({ mechanisms: texts, rbac_scopes: texts, mfa_methods: texts, invariants: texts }),
  vcs_providers: texts,
  client_parity: shape({ rules: texts }, { counterpart_repo: text }),
});

const serviceSpec = shape({
  version: oneOf(5),
  kind: oneOf("service"),
  service: serviceId,
  repo: matching(/^[a-zA-Z0-9_.-]+\/[a-zA-Z0-9_.-]+$/),
  revision: rule(value => Number.isSafeInteger(value) && value > 0, "use a positive whole number"),
  purpose: rule(value => isText(value) && value.length <= 400, "use 1 to 400 characters"),
  runtime: list(text, { min: 1 }),
  compatibility: shape({
    policy: oneOf("additive-only", "strict-semver", "rolling"),
    min_client_api_version: text,
    supports_unupdated_clients: flag,
    rules: texts,
  }),
  invariants: list(shape({ id: text, rule: text, severity: oneOf("must", "should") }), { unique: entry => entry.id }),
  provides: list(provided, { unique: entry => entry.id }),
  consumes: list(consumed),
}, { architecture });

export function validateServiceSpec(spec) {
  const errors = [];
  serviceSpec(spec, "", errors);
  if (errors.length) return { state: "invalid", errors };
  return {
    state: "valid",
    service: spec.service,
    provides: spec.provides.length,
    consumes: spec.consumes.length,
    invariants: spec.invariants.length,
  };
}

const findEndpoint = (provider, wanted) => provider.endpoints.find(e => endpointName(e) === endpointName(wanted));
// A caller must send this field because the provider has nothing to use instead.
const mustSend = field => field.required === true && !Object.hasOwn(field, "default");

// Compare what each service needs with what the others offer. Expects valid specs.
export function checkCrossRepoContracts(specs, { strictAll = false } = {}) {
  const mismatches = [];
  const unresolved = new Set();
  const services = new Map();
  const owners = new Map();
  let checked = 0;

  for (const spec of specs) {
    if (services.has(spec.service)) mismatches.push({ kind: "duplicate-service", service: spec.service });
    else services.set(spec.service, spec);
    for (const { id } of spec.provides) {
      if (owners.has(id)) {
        mismatches.push({ kind: "duplicate-interface", interface: id, services: [owners.get(id), spec.service] });
      } else owners.set(id, spec.service);
    }
  }

  for (const { service: consumer, consumes } of specs) {
    for (const need of consumes) {
      const where = { consumer, service: need.service, interface: need.interface };
      const report = (kind, detail) => mismatches.push({ kind, ...where, ...detail });
      if (!services.has(need.service)) {
        unresolved.add(need.service);
        if (strictAll) report("unresolved-service");
        continue;
      }
      checked++;
      const provider = services.get(need.service).provides.find(p => p.id === need.interface);
      if (!provider) {
        report("missing-interface");
        continue;
      }
      if (provider.api_version !== need.api_version) {
        report("api-version", { expected: need.api_version, actual: provider.api_version });
      }
      for (const capability of need.required_capabilities) {
        if (!provider.capabilities.includes(capability)) report("missing-capability", { capability });
      }
      for (const wanted of need.required_endpoints) {
        const endpoint = endpointName(wanted);
        const offered = findEndpoint(provider, wanted);
        if (!offered) {
          report("missing-endpoint", { endpoint });
          continue;
        }
        const { request_fields: request, response_fields: response } = offered;
        const { required_request_fields: sent, required_response_fields: read = [] } = wanted;
        for (const field of response ? read : []) {
          if (!Object.hasOwn(response, field)) report("missing-response-field", { endpoint, field });
        }
        if (!sent || !request) continue;
        for (const field of sent) {
          if (!Object.hasOwn(request, field)) report("unknown-request-field", { endpoint, field });
        }
        for (const [field, details] of Object.entries(request)) {
          if (mustSend(details) && !sent.includes(field)) report("omitted-request-field", { endpoint, field });
        }
      }
    }
  }

  const summary = { services: [...services.keys()], checked, unresolved: [...unresolved] };
  return mismatches.length
    ? { state: "contract-mismatch", mismatches, ...summary }
    : { state: "contracts-match", ...summary };
}

// Compare a revised spec with its approved base. Expects valid specs for the same service.
export function checkCompatibility(spec, base) {
  const breaking = [];
  const additive = [];

  if (base.compatibility.supports_unupdated_clients && !spec.compatibility.supports_unupdated_clients) {
    breaking.push({ kind: "weakened-supports-unupdated-clients" });
  }
  for (const old of base.provides) {
    const where = { interface: old.id };
    const next = spec.provides.find(p => p.id === old.id);
    if (!next) {
      breaking.push({ kind: "removed-interface", ...where });
      continue;
    }
    if (next.api_version !== old.api_version) {
      breaking.push({ kind: "changed-api-version", ...where, from: old.api_version, to: next.api_version });
    }
    if (old.compatibility.additive_only && !next.compatibility.additive_only) {
      breaking.push({ kind: "weakened-additive-only", ...where });
    }
    for (const capability of old.capabilities) {
      if (!next.capabilities.includes(capability)) breaking.push({ kind: "removed-capability", ...where, capability });
    }
    for (const capability of next.capabilities) {
      if (!old.capabilities.includes(capability)) additive.push({ kind: "added-capability", ...where, capability });
    }
    for (const endpoint of old.endpoints) {
      const revised = findEndpoint(next, endpoint);
      const at = { ...where, endpoint: endpointName(endpoint) };
      if (revised) compareFields(endpoint, revised, at, breaking, additive);
      else breaking.push({ kind: "removed-endpoint", ...at });
    }
    for (const endpoint of next.endpoints) {
      if (!findEndpoint(old, endpoint)) additive.push({ kind: "added-endpoint", ...where, endpoint: endpointName(endpoint) });
    }
  }
  for (const { id } of spec.provides) {
    if (!base.provides.some(p => p.id === id)) additive.push({ kind: "added-interface", interface: id });
  }

  return breaking.length
    ? { state: "breaking-change", breaking_changes: breaking, additive_changes: additive }
    : { state: "compatible", additive_changes: additive };
}

function compareFields(old, next, at, breaking, additive) {
  const { request_fields: oldRequest = {}, response_fields: oldResponse = {} } = old;
  const { request_fields: request = {}, response_fields: response = {} } = next;
  for (const [field, { type }] of Object.entries(oldResponse)) {
    if (!Object.hasOwn(response, field)) breaking.push({ kind: "removed-response-field", ...at, field });
    else if (response[field].type !== type) {
      breaking.push({ kind: "retyped-response-field", ...at, field, from: type, to: response[field].type });
    }
  }
  for (const field of Object.keys(response)) {
    if (!Object.hasOwn(oldResponse, field)) additive.push({ kind: "added-response-field", ...at, field });
  }
  for (const [field, details] of Object.entries(request)) {
    const existed = Object.hasOwn(oldRequest, field);
    // An optional field that becomes required breaks old callers just like a new one.
    if (mustSend(details) && !(existed && mustSend(oldRequest[field]))) {
      breaking.push({ kind: "required-request-field", ...at, field });
    } else if (!existed) additive.push({ kind: "added-request-field", ...at, field });
  }
}

function parseArgs([command, ...args]) {
  const options = { files: [], strictAll: false };
  if (command !== "check") throw new Error(usage);
  while (args.length) {
    const arg = args.shift();
    if (arg === "--strict-all") options.strictAll = true;
    else if (arg === "--against" && !options.against && args[0] && !args[0].startsWith("--")) options.against = args.shift();
    // Output is always JSON, as in the other spec tools. The flag lets scripts say so.
    else if (arg === "--json") continue;
    else if (arg.startsWith("--")) throw new Error(usage);
    else options.files.push(arg);
  }
  if (!options.files.length) throw new Error(usage);
  if (options.against && (options.files.length > 1 || options.strictAll)) {
    throw new Error("Use --against with one spec and without --strict-all.");
  }
  return options;
}

function check(args) {
  let options;
  try {
    options = parseArgs(args);
  } catch (error) {
    return { state: "invalid", errors: [error.message] };
  }
  const { files, against, strictAll } = options;
  const paths = against ? [...files, against] : files;
  const errors = [];
  let result;
  const specs = paths.map(path => {
    const prefix = paths.length > 1 ? path + ": " : "";
    try {
      const spec = readJsonUnique(path);
      result = validateServiceSpec(spec);
      errors.push(...(result.errors ?? []).map(error => prefix + error));
      return spec;
    } catch (error) {
      errors.push(prefix + error.message);
    }
  });
  if (errors.length) return { state: "invalid", errors };
  if (against) {
    const [spec, base] = specs;
    if (spec.service !== base.service) return { state: "invalid", errors: ["--against needs a base for the same service."] };
    return checkCompatibility(spec, base);
  }
  return specs.length > 1 || strictAll ? checkCrossRepoContracts(specs, { strictAll }) : result;
}

if (process.argv[1] && import.meta.url === pathToFileURL(realpathSync(process.argv[1])).href) {
  const result = check(process.argv.slice(2));
  console.log(JSON.stringify(result));
  process.exitCode = { invalid: 1, "breaking-change": 3, "contract-mismatch": 4 }[result.state] ?? 0;
}
