// Offline example with a synthetic title. Omit the owner's answer to skip.
// node ai/job_189.mjs [yes|no|skip]
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";

const example = {
  "title": "map of the moon",
  "question": "In title case, should small words like “of” and “the” stay lowercase in the middle of a title?",
  "choices": {
    "yes": { "smallWords": "lowercase", "preview": "Map of the Moon" },
    "no": { "smallWords": "capitalize", "preview": "Map Of The Moon" },
    "skip": { "smallWords": "undecided" }
  },
  "savedReplies": {
    "topicOnly": { "topic": "smallWords" },
    "assumedAnswer": { "topic": "smallWords", "answer": "yes" }
  }
};

export function reviewTitleCase(owner = "skip") {
  const { title, question, choices, savedReplies } = example;
  if (typeof owner !== "string" || !Object.hasOwn(choices, owner)) {
    throw new Error("Choose yes, no or skip.");
  }

  // A suggestion can raise the topic. Only the owner can choose a style.
  const suggestions = {};
  for (const [name, reply] of Object.entries(savedReplies)) {
    suggestions[name] = isDeepStrictEqual(reply, { topic: "smallWords" }) ? "useful" : "ignored";
  }
  return { title, question, options: Object.keys(choices), suggestions, draft: { ...choices[owner] } };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const [owner, ...extra] = process.argv.slice(2);
    if (extra.length) throw new Error("Give just one answer.");
    console.log(JSON.stringify(reviewTitleCase(owner), null, 2));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
