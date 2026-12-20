// The reviewed file is the authority. Advice cannot set an owner, add credentials,
// pick a deployment account, or replace existing examples.
import { isDeepStrictEqual } from "node:util";
import { validateAdvice } from "./advisor.mjs";

const capabilities = ["http", "database", "objects", "schedule", "queue"];
const text = (s, limit) => typeof s === "string" && s.trim() && s.length <= limit &&
  !/[\p{Cc}\p{Cf}\p{Cs}\u2028\u2029]/u.test(s);
const distinct = items => Array.isArray(items) && new Set(items).size === items.length;

export function validate(spec, routes) {
  const fields = ["name", "goal", "needs", "cron", "secrets", "questions", "promises", "suggestions", "decisions", "routes"];
  if (!spec || typeof spec !== "object" || Object.keys(spec).some(k => !fields.includes(k)) ||
      typeof spec.name !== "string" || !/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(spec.name) ||
      spec.name.length > 32 || !text(spec.goal, 1000)) throw Error("Check the spec fields, short name and one-line goal.");
  const { needs, secrets = [], questions = [], promises = [], decisions = [], suggestions = [] } = spec;
  if (Object.hasOwn(spec, "routes") && !isDeepStrictEqual(spec.routes, routes)) {
    throw Error("GET routes changed. Review the paths, output fields, types and input limits against the saved spec.");
  }
  if (!distinct(needs) || !needs.includes("http") || needs.some(n => !capabilities.includes(n))) {
    throw Error("List distinct supported needs, including http.");
  }
  if (needs.includes("schedule") ? (typeof spec.cron !== "string" ||
      !/^(?:[0-9]|[1-5][0-9]) (?:[0-9]|1[0-9]|2[0-3]) \* \* \*$/.test(spec.cron)) :
      Object.hasOwn(spec, "cron")) throw Error("A schedule needs a daily UTC time such as 0 12 * * *.");
  if (!distinct(secrets) || secrets.length > 12 ||
      secrets.some(s => typeof s !== "string" || !/^[A-Z][A-Z0-9_]{0,47}$/.test(s) ||
        ["DB", "OBJECTS", "QUEUE"].includes(s))) {
    throw Error("Supply secret names only, never values.");
  }
  if (!distinct(questions) || questions.length > 32 || !questions.every(q => text(q, 240)) ||
      !Array.isArray(promises) || !Array.isArray(suggestions) || promises.length + suggestions.length > 64) {
    throw Error("Resolve open questions or shorten the draft. Allow 32 questions and 64 total examples.");
  }
  if (!Array.isArray(decisions) || decisions.length > 64 || decisions.some(row =>
    !row || typeof row !== "object" || Object.keys(row).length !== 2 ||
    !text(row.question, 240) || !text(row.answer, 240) || questions.includes(row.question)) ||
    !distinct(decisions.map(row => row.question))) throw Error("Record each decision with its original question and answer.");
  // Reuse exactly the same route, input and answer constraints for human and model cases.
  const keys = new Set();
  for (const promise of [...promises, ...suggestions]) {
    validateAdvice({ provider: "cloudflare", needs, rationale: "Example", questions: [], promises: [promise] },
      { routes, needs });
    const key = exampleKey(promise);
    if (keys.has(key)) throw Error("Duplicate or contradictory example.");
    keys.add(key);
  }
  return spec;
}

function exampleKey({ path, inputs }) {
  return JSON.stringify([path, Object.keys(inputs).sort().map(key => [key, inputs[key]])]);
}

export function questionsFor(spec, routes) {
  const result = [...(spec.questions ?? [])];
  for (const [i, row] of (spec.suggestions ?? []).entries()) {
    result.push("Review suggestion " + (i + 1) + " for GET " + row.path + " in the interview.");
  }
  for (const route of routes) {
    if (!spec.promises?.some(row => row.path === route.path)) {
      result.push("Which inputs and expected answer should we preserve for GET " + route.path + "?");
    }
  }
  return result;
}

export function changes(before, after) {
  const current = new Map((after.promises ?? []).map(p => [exampleKey(p), p]));
  const issues = [];
  for (const old of before.decisions ?? []) {
    if (!after.decisions?.some(row => isDeepStrictEqual(old, row))) issues.push("Removed or changed a decision");
  }
  for (const question of before.questions ?? []) {
    if (!after.questions?.includes(question) && !after.decisions?.some(row => row.question === question)) {
      issues.push("Removed a question without recording an answer");
    }
  }
  for (const [i, old] of (before.promises ?? []).entries()) {
    const match = current.get(exampleKey(old));
    if (!match) issues.push("Removed or changed inputs for example " + (i + 1));
    else if (!isDeepStrictEqual(old, match)) issues.push("Changed rule or answer for example " + (i + 1));
  }
  for (const key of ["name", "goal", "cron"]) {
    if (before[key] !== after[key]) issues.push("Changed " + key);
  }
  for (const key of ["needs", "secrets"]) {
    if (!isDeepStrictEqual([...(before[key] ?? [])].sort(), [...(after[key] ?? [])].sort())) issues.push("Changed " + key);
  }
  return issues;
}

export function proposed(spec, draft) {
  const suggestions = [...(spec.suggestions ?? [])];
  const original = new Map([...(spec.promises ?? []), ...suggestions].map(p => [exampleKey(p), p]));
  const questions = new Set([...(spec.questions ?? []), ...draft.questions]);
  for (const promise of draft.promises) {
    const saved = original.get(exampleKey(promise));
    if (!saved) suggestions.push(promise);
    else if (!isDeepStrictEqual(saved, promise)) {
      questions.add("A suggestion disagrees with a saved example for " + promise.path + ". Which rule should apply?");
    }
  }
  for (const need of draft.needs) {
    if (!spec.needs.includes(need)) questions.add("Does this app need " + need + "? Confirm before adding it.");
  }
  for (const { question } of spec.decisions ?? []) questions.delete(question);
  return { ...spec, suggestions, questions: [...questions] };
}
