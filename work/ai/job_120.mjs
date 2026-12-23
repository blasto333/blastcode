// Offline tour CSV review. Only these two unquoted, synthetic files are used.
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

const fields = ["paidTickets", "guides"];
const samples = [
  { "name": "Original", "csv": "paidTickets,guides\n3,1" },
  { "name": "Reordered", "csv": "guides,paidTickets\n1,3" }
];

// Each saved reply proposes a source for each destination. Positions start at 1.
const savedReplies = [
  { "by": "position", "sources": { "paidTickets": 1, "guides": 2 } },
  { "by": "header", "sources": { "paidTickets": "paidTickets", "guides": "guides" } },
  { "by": "position", "sources": { "paidTickets": 2, "guides": 1 } },
  { "by": "header", "sources": { "paidTickets": "guides", "guides": "paidTickets" } }
];

// Check the claimed method independently of what the owner wants.
function checkReply(reply) {
  const by = reply?.by;
  if (by !== "position" && by !== "header") return false;
  const sources = Object.fromEntries(fields.map((field, i) => [field, by === "position" ? i + 1 : field]));
  return isDeepStrictEqual(reply, { by, sources });
}

function preview({ name, csv }, position, header) {
  const [labels, counts] = csv.split("\n").map(line => line.split(","));
  const rows = fields.map(field => {
    const fixed = position.sources[field] - 1;
    const named = labels.indexOf(header.sources[field]);
    return { field, position: counts[fixed], header: counts[named] };
  });
  return { name, csv, rows };
}

export function reviewCsv(ownerChoice = "open") {
  if (!["open", "deferred", "position", "header"].includes(ownerChoice)) {
    throw new Error("Unknown owner choice.");
  }
  const checks = savedReplies.map(reply => ({
    by: reply.by, sources: { ...reply.sources }, verdict: checkReply(reply) ? "useful" : "mistaken",
  }));
  const useful = checks.filter(reply => reply.verdict === "useful");
  const position = useful.find(reply => reply.by === "position");
  const header = useful.find(reply => reply.by === "header");
  if (!position || !header) throw new Error("The review needs both mappings.");
  return {
    ownerChoice,
    comparisons: samples.map(sample => preview(sample, position, header)),
    checks,
    question: ownerChoice === "open"
      ? "If the CSV columns move, should each field follow its original position or its header name?"
      : null,
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const review = reviewCsv();
  console.log("Synthetic tour CSV · Original positions are 1 for paidTickets and 2 for guides.");
  for (const { name, csv, rows } of review.comparisons) {
    console.log("\n" + name + "\n" + csv);
    console.log("Destination    By position    By header name");
    for (const row of rows) {
      console.log(row.field.padEnd(15) + row.position.padEnd(15) + row.header);
    }
  }
  console.log("\nSaved replies · Does each mapping follow its stated method?");
  for (const { by, sources, verdict } of review.checks) {
    console.log(by + " · " + fields.map(field => field + " ← " + sources[field]).join(", ") + " · " + verdict);
  }
  console.log("\nOwner choice · " + review.ownerChoice);
  if (review.question) console.log(review.question);
}
