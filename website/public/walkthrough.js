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
