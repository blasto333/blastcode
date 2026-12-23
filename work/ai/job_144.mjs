// Local format sketch for one synthetic extension of examples/guest-names.blasto.
// Trim names and skip blanks first. Compare the remaining names exactly, in order.
// These are alternative first drafts. Neither ai/define.mjs nor Spec reads this format.
import { isDeepStrictEqual } from "node:util";

const sample = {
  "choices": [
    {
      "owner": {
        "version": 1, "operation": "guests.clean.v1", "baseRevision": 0,
        "decisions": [{ "id": "repeat", "dropRepeats": false }]
      },
      "rule": "Keep every occurrence of each cleaned name.",
      "expected": ["Jo", "Lee", "Jo"]
    },
    {
      "owner": {
        "version": 1, "operation": "guests.clean.v1", "baseRevision": 0,
        "decisions": [{ "id": "repeat", "dropRepeats": true }]
      },
      "rule": "Keep only the first occurrence of each cleaned name.",
      "expected": ["Jo", "Lee"]
    }
  ],
  "inputs": { "names": [" Jo ", "  ", "Lee", "Jo"] },
  "unanswered": {
    "version": 1, "operation": "guests.clean.v1", "baseRevision": 0,
    "decisions": [{ "id": "repeat" }]
  },
  "question": "After trimming names and skipping blanks, should we keep both entries for Jo or only the first?",
  "measurement": {
    "version": 1, "operation": "guests.clean.v1", "revision": 1,
    "results": [{ "id": "repeat", "actual": ["Jo", "Lee", "Jo"] }]
  },
  "savedReplies": {
    "useful": {
      "version": 1, "operation": "guests.clean.v1", "revision": 1,
      "scenario": "repeat", "inputs": { "names": [" Jo ", "  ", "Lee", "Jo"] }
    },
    "mistaken": {
      "version": 1, "operation": "guests.clean.v1", "revision": 1,
      "scenario": "repeat", "inputs": { "names": [" Jo ", "  ", "Lee", "Jo"] },
      "dropRepeats": false
    }
  }
};

// The useful reply suggests inputs. The mistaken reply treats the observed
// repeat as permission to keep it. Neither reply can supply the owner document.
export const fixtures = structuredClone(sample);

// Match the entire owner document for this fixed case. A report mixed into
// an otherwise valid choice must fail too. Shape alone cannot prove authorship.
export function draftCleanup(owner) {
  if (isDeepStrictEqual(owner, sample.unanswered)) {
    return { state: "needs-decision", question: sample.question, draft: null };
  }
  const choice = sample.choices.find(entry => isDeepStrictEqual(entry.owner, owner));
  if (!choice) throw new Error("Supply only the owner decision with a boolean dropRepeats.");

  const { version, operation, baseRevision, decisions } = choice.owner;
  const { id, dropRepeats } = decisions[0];
  const inputs = structuredClone(sample.inputs);
  const example = { id, inputs, rule: choice.rule, expected: [...choice.expected] };
  return {
    state: "review-needed",
    draft: { version, operation, revision: baseRevision + 1, dropRepeats, examples: [example] },
  };
}
