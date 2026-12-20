// This is an illustration only. All five panels are part of the static page.
const steps = [...document.querySelectorAll(".tour-steps button")];
const previous = document.getElementById("previous-step");
const next = document.getElementById("next-step");
const position = document.getElementById("step-count");
let current = 0;

window.addEventListener("hashchange", () => {
  if (location.hash === "#projects" || location.hash === "#walkthrough") {
    document.querySelector("#film video").pause();
  }
  if (location.hash === "#walkthrough") show(0);
});

function show(index) {
  current = index;
  for (const [i, button] of steps.entries()) {
    button.setAttribute("aria-pressed", String(i === index));
    document.getElementById(button.getAttribute("aria-controls")).hidden = i !== index;
  }
  previous.disabled = index === 0;
  next.textContent = index === steps.length - 1 ? "Replay ↻" : "Next →";
  position.textContent = (index + 1) + " of " + steps.length;
}

steps.forEach((button, i) => button.addEventListener("click", () => show(i)));
previous.addEventListener("click", () => show(Math.max(0, current - 1)));
next.addEventListener("click", () => show((current + 1) % steps.length));

// Cycle through the class snapshots printed by home.blasto.
const tour = document.getElementById("class-tour");
const snapshots = [...tour.querySelectorAll("[data-action]")];
const advance = tour.querySelector("button");
const review = tour.querySelector("details");
const left = document.getElementById("class-left");
const draft = document.getElementById("class-draft");
function clearChoice() {
  left.value = "";
  draft.textContent = "";
}
left.addEventListener("change", () => {
  draft.textContent = left.value ? "Draft · After 5 arrivals, show " + left.value + "." : "";
});
review.addEventListener("toggle", () => {
  if (!review.open) clearChoice();
});
function showClass(index) {
  clearChoice();
  snapshots.forEach((row, i) => { row.hidden = index !== i; });
  advance.textContent = snapshots[index].dataset.action;
  review.open = false;
  review.hidden = index !== snapshots.length - 1;
}
let snapshot = 0;
advance.addEventListener("click", () => {
  snapshot = (snapshot + 1) % snapshots.length;
  showClass(snapshot);
});
showClass(0);
document.getElementById("class-example").hidden = false;
