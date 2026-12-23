// Run the offline review with node ai/job_176.mjs.
// Only an explicit owner choice (--after 4 or --after 5) writes a draft to stdout.
import { pathToFileURL } from "node:url";
import { exact, requireThat } from "./context.mjs";

// Two handwritten replies to the same synthetic, single-word example.
const savedReplies = [
  { "word": "notebook", "width": 5, "lines": ["noteb", "ook"] },
  { "word": "notebook", "width": 5, "lines": ["note", "book"] }
];

const word = "notebook";
const width = 5;

function breakPosition(reply) {
  exact(reply, ["word", "width", "lines"], "Use only the word, width and proposed lines.");
  requireThat(reply.word === word && reply.width === width, "Both replies must match this wrap example.");
  const { lines } = reply;
  requireThat(Array.isArray(lines) && lines.length === 2 &&
    lines.every(line => typeof line === "string" && line.length > 0 && line.length <= width) &&
    lines.join("") === word, "The two lines must fit and preserve the whole word.");
  return lines[0].length;
}

export function compareWrapReplies(replies = savedReplies, ownerBreak = null) {
  requireThat(Array.isArray(replies) && replies.length === 2, "Supply two saved wrap replies.");
  const first = breakPosition(replies[0]);
  const second = breakPosition(replies[1]);
  const linesAt = after => [word.slice(0, after), word.slice(after)];
  const disagreement = first !== second;
  const review = [
    `Wrapping "${word}" at width ${width}. Each | marks a line break.`,
    `Reply 1 breaks after ${first} letters   ${linesAt(first).join(" | ")}`,
    `Reply 2 breaks after ${second} letters   ${linesAt(second).join(" | ")}`,
    disagreement ? "The replies disagree on where to split the word." : "The replies agree."
  ];

  if (ownerBreak === null) {
    review.push(disagreement
      ? `Should the first line contain ${first} or ${second} letters? The owner decides.`
      : "The owner still needs to choose the break.");
    review.push("No combined draft created.");
    return { review, disagreement, combinedDraft: null };
  }

  // The choice refers to a break in this word, independent of reply order.
  requireThat(ownerBreak === first || ownerBreak === second, "Choose one of the proposed break positions.");
  const combinedDraft = { word, width, lines: linesAt(ownerBreak) };
  return { review, disagreement, combinedDraft };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const args = process.argv.slice(2);
    requireThat(args.length === 0 || (args.length === 2 && args[0] === "--after" && /^[1-9]$/.test(args[1])),
      "Usage: node ai/job_176.mjs [--after 4|5]");
    const result = compareWrapReplies(savedReplies, args.length ? Number(args[1]) : null);
    console.error(result.review.join("\n"));
    if (result.combinedDraft) console.log(JSON.stringify(result.combinedDraft));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
