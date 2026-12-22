// New class, offline. Omit a choice or use "skip" to leave it undecided.
// Synthetic owner choices: node ai/job_053.mjs assistant skip
//                          node ai/job_053.mjs assistant remaining
import { pathToFileURL } from "node:url";

const topics = {
  "who": {
    "question": "Who will use the class counter?",
    "choices": {
      "teacher": "The teacher",
      "assistant": "A class assistant",
      "both": "The teacher and a class assistant",
      "skip": "undecided"
    }
  },
  "show": {
    "question": "What should the counter show as people arrive?",
    "choices": {
      "arrivals": "People checked in",
      "remaining": "Seats left",
      "both": "People checked in and seats left",
      "skip": "undecided"
    }
  }
};

// Handwritten suggestions can only pick the order of the two topics.
const savedReplies = [{ "topic": "who" }, { "topic": "show" }];

const record = value => value !== null && typeof value === "object" && !Array.isArray(value);

export function draftClassIntake(owner = {}, replies = savedReplies) {
  const pending = new Set(Object.keys(topics));
  if (!record(owner) || Object.keys(owner).some(key => !pending.has(key))) {
    throw new Error("Use only the owner's who and show choices.");
  }
  if (!Array.isArray(replies) || replies.length !== pending.size) {
    throw new Error("Supply a saved suggestion for each topic.");
  }

  const questions = [];
  const draft = {};
  for (const reply of replies) {
    if (!record(reply) || Object.keys(reply).length !== 1 || !Object.hasOwn(reply, "topic") ||
        !pending.delete(reply.topic)) {
      throw new Error("Each saved reply must name a different intake topic and nothing else.");
    }
    const { topic } = reply;
    const { question, choices } = topics[topic];
    const choice = Object.hasOwn(owner, topic) ? owner[topic] : "skip";
    if (typeof choice !== "string" || !Object.hasOwn(choices, choice)) {
      throw new Error("Choose a listed option or skip.");
    }
    questions.push({ topic, question, options: Object.keys(choices) });
    draft[topic] = choices[choice];
  }
  return { questions, draft };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const [who = "skip", show = "skip", ...extra] = process.argv.slice(2);
    if (extra.length) throw new Error("Too many choices.");
    console.log(JSON.stringify(draftClassIntake({ who, show }), null, 2));
  } catch {
    console.error("Usage: node ai/job_053.mjs [teacher|assistant|both|skip] [arrivals|remaining|both|skip]");
    process.exitCode = 1;
  }
}
