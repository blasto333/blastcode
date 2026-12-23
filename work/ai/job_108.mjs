// Offline library review. Both synthetic replies concern the same book loan.
// The book has been renewed once. Neither reply is an owner decision.
const savedReplies = {
  "A": { "renewalLimit": 1, "secondRenewalAllowed": false },
  "B": { "renewalLimit": 2, "secondRenewalAllowed": true }
};

function describe(label, { renewalLimit, secondRenewalAllowed }) {
  const unit = renewalLimit === 1 ? "renewal" : "renewals";
  const result = secondRenewalAllowed ? "allows" : "denies";
  return `Reply ${label} sets a limit of ${renewalLimit} ${unit} and ${result} a second renewal.`;
}

const { A, B } = savedReplies;
const disagree = A.renewalLimit !== B.renewalLimit;

// Keep the review on stderr. Even matching replies cannot authorize a draft.
console.error([
  disagree ? "The library replies disagree on the renewal limit." : "The replies give the same limit.",
  "A reader has renewed a book once and asks to renew it again.",
  describe("A", A),
  describe("B", B),
  "Both examples remain separate. No combined draft until the library owner decides.",
  "How many renewals should the library allow per book loan?"
].join("\n"));
if (disagree) process.exitCode = 3;
