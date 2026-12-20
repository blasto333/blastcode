import { validate } from "./spec.mjs";

const limits = { u8: 255, u16: 65535, u32: 4294967295 };

function whole(text, max) {
  if (!/^(0|[1-9][0-9]{0,9})$/.test(text) || Number(text) > max) {
    throw Error("Use one whole number from 0 to " + max + ".");
  }
  return Number(text);
}

function answer(text) {
  if (!text.startsWith('"')) return text;
  try {
    const value = JSON.parse(text);
    if (typeof value === "string") return value;
  } catch { /* Keep possibly private input out of the error. */ }
  throw Error("Use plain text or one quoted JSON string.");
}

function signature({ path, field, params, result }) {
  const inputs = params.map(p => p.name + " 0.." + p.max).join(", ");
  return "GET " + path + " (" + inputs + ") → " + field + " " + result;
}

// Only an explicit acceptance moves a suggested example into the saved rules.
export async function interview(spec, routes, ask) {
  const updated = structuredClone(validate(spec, routes));
  async function read(prompt) {
    const raw = await ask(prompt + " [Enter to defer] ");
    if (typeof raw !== "string") throw Error("Interview interrupted.");
    const text = raw.trim();
    return /^defer$/i.test(text) ? "" : text;
  }

  for (const question of spec.questions ?? []) {
    const reason = await read("Open question " + JSON.stringify(question) + " What is your decision and why?");
    if (!reason) continue;
    (updated.decisions ??= []).push({ question, answer: reason });
    updated.questions = updated.questions.filter(q => q !== question);
    validate(updated, routes);
  }

  for (const row of spec.suggestions ?? []) {
    const route = routes.find(r => r.path === row.path);
    const decision = await read([
      signature(route), "Suggested rule " + JSON.stringify(row.rule),
      JSON.stringify(row.inputs) + " → " + JSON.stringify(row.expected),
      "Check the example independently. Type accept or reject.",
    ].join("\n"));
    if (!decision) continue;
    if (!["accept", "reject"].includes(decision)) throw Error("Use accept, reject or defer for a suggestion.");
    updated.suggestions.splice(updated.suggestions.findIndex(p => p.path === row.path &&
      route.params.every(({ name }) => p.inputs[name] === row.inputs[name])), 1);
    if (decision === "accept") (updated.promises ??= []).push(row);
  }
  routeLoop:
  for (const route of routes) {
    const { method, path, params, result } = route;
    if (method !== "GET") continue;
    const current = (updated.promises ?? []).filter(row => row.path === path);
    const lines = [signature(route)];
    for (const row of current) {
      const pairs = params.map(({ name }) => name + "=" + row.inputs[name]);
      const example = pairs.length ? pairs.join(", ") : "no inputs";
      lines.push("Saved rule " + JSON.stringify(row.rule) + " (" + example + " → " + JSON.stringify(row.expected) + ")");
    }
    lines.push(current.length ? "What additional rule should a new example check?" : "In plain words, what should this do?");
    const rule = await read(lines.join("\n"));
    // questionsFor derives a question for every uncovered route. Persisting
    // a second copy here would leave a stale prompt once the case is filled.
    if (!rule) continue;
    function incomplete() {
      if (current.length) throw Error("The extra example is incomplete. Finish it or defer at the rule prompt.");
    }
    const entries = [];
    for (const { name, max } of params) {
      const value = await read("Example value for " + name + " (0 to " + max + ")?");
      if (!value) { incomplete(); continue routeLoop; }
      entries.push([name, whole(value, max)]);
    }
    const text = await read(result === "string" ?
      'What text should it return? Use "" for empty text.' :
      "What number should it return (0 to " + limits[result] + ")?");
    if (!text) { incomplete(); continue; }
    const expected = result === "string" ? answer(text) : whole(text, limits[result]);
    (updated.promises ??= []).push({ rule, path, inputs: Object.fromEntries(entries), expected });
    validate(updated, routes);
  }

  return validate(updated, routes);
}
