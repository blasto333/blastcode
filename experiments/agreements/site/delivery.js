// The browser displays the Worker’s answers. Only a quote number crosses
// the boundary. The server uses its own copy of every quote and limit.
const buttons = [...document.querySelectorAll(".quotes button")];
const status = document.querySelector("#status");
const detail = document.querySelector("#detail");
const labels = new Map([
  ["allowed", "Allowed"],
  ["needs_approval", "Needs approval"],
  ["rejected", "Rejected"],
]);

async function read(path) {
  const response = await fetch(path, {
    credentials: "omit", redirect: "error", cache: "no-store",
    signal: AbortSignal.timeout(8000),
  });
  if (!response.ok) throw new Error("Could not check the quote");
  return response.json();
}

let current;
async function check(button) {
  // Ignore replies for a previous selection, even if a visitor clicks twice.
  const request = {};
  current = request;
  for (const item of buttons) item.setAttribute("aria-pressed", String(item === button));
  const name = button.querySelector("strong").textContent;
  status.textContent = "Checking " + name + "…";
  status.removeAttribute("data-result");
  detail.textContent = "";
  try {
    const answer = await read("/api/decision?choice=" + button.value);
    if (request !== current) return;
    if (!labels.has(answer.status)) throw new Error("Unexpected verdict");
    status.dataset.result = answer.status;
    status.textContent = name + " · " + labels.get(answer.status);
    detail.textContent = button.querySelector(".reason").textContent;
  } catch {
    if (request !== current) return;
    status.textContent = "No decision";
    detail.textContent = "Couldn’t check this quote. Select it again to retry.";
  }
}

for (const button of buttons) {
  button.addEventListener("click", () => check(button));
  button.disabled = false;
}
try {
  const { choice } = await read("/api/preferred");
  const preferred = buttons.find(button => button.dataset.id === choice);
  if (preferred) {
    preferred.classList.add("preferred");
    preferred.setAttribute("aria-description", "Preferred by the shipping rules");
    if (!current) check(preferred);
  }
} catch {
  // The four individual checks still work without a recommendation.
}
