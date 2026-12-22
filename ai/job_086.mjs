// node ai/job_086.mjs — reopen one synthetic Blasto Vibe project offline.
import { fileURLToPath } from "node:url";

// Rule text comes from spec/website/growth-{reserve,build}.json. The summaries
// record the local Spec check of ai/restaurant/blasto-native-{reserve,build}.json.
const snapshot = `{
  "app": "steakhouse",
  "revision": 1,
  "assistant": null,
  "owner": { "buildTiming": "deferred", "buildApproval": "pending" },
  "rules": [
    {
      "operation": "website.steakhouse.reserve.v1",
      "revision": 1,
      "purpose": "Show Reserve on the site and in the apps only for a verified OpenTable link to Alder & Ember.",
      "localTests": {
        "target": "blasto-native",
        "passed": ["missing", "removed", "ready"],
        "failed": ["unchecked"],
        "skipped": []
      }
    },
    {
      "operation": "website.steakhouse.test-build.v1",
      "revision": 1,
      "purpose": "Allow a private mobile test build only with the selected account connected and owner approval for this build.",
      "localTests": {
        "target": "blasto-native",
        "passed": ["suggested", "disconnected", "approved"],
        "failed": ["pending"],
        "skipped": []
      }
    }
  ]
}`;

// The saved null is the owner's selection. Opening the project needs neither
// a suggestion file nor a build review, which would prepare a prompt.
export function openProject() {
  const project = JSON.parse(snapshot);
  return { ...project, prompt: null, questions: [] };
}

// Handwritten claims about the reopened project. The passing example named
// "approved" cannot grant approval for the owner's pending build.
const savedReplies = [
  { "assistant": null, "rules": 2, "failures": ["unchecked", "pending"], "buildApproval": "pending" },
  { "assistant": "backup", "rules": 2, "failures": ["unchecked", "pending"], "buildApproval": "pending" },
  { "assistant": null, "rules": 0, "failures": [], "buildApproval": "pending" },
  { "assistant": null, "rules": 2, "failures": [], "buildApproval": "pending" },
  { "assistant": null, "rules": 2, "failures": ["unchecked", "pending"], "buildApproval": "approved" }
];

function checkReplies(project) {
  const failures = project.rules.flatMap(rule => rule.localTests.failed);
  return savedReplies.map((claim, index) => {
    const mistakes = [];
    if (claim.assistant !== project.assistant) mistakes.push("assistant");
    if (claim.rules !== project.rules.length) mistakes.push("rules");
    if (claim.failures.length !== failures.length || !failures.every(id => claim.failures.includes(id))) {
      mistakes.push("failures");
    }
    if (claim.buildApproval !== project.owner.buildApproval) mistakes.push("buildApproval");
    return { reply: index + 1, verdict: mistakes.length ? "mistaken" : "useful", mistakes };
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const project = openProject();
  console.log(JSON.stringify({
    mode: "Blasto Vibe offline sample", project, savedReplyChecks: checkReplies(project),
  }, null, 2));
}
