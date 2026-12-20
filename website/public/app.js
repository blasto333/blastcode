import { runDemo } from "./runner.js";

const el = id => document.getElementById(id);
let programs;
let selected = "hello";
let view = "source";
const run = el("run");
const result = el("result");
const status = el("status");
const inputs = { gate: el("gate-inputs"), cart: el("cart-inputs") };
let revision = 0;

function showSource() {
  const code = el("code");
  const tokens = /(\/\/.*|"(?:\\.|[^"\\])*"|@GET\b|\b(?:function|const|let|return|string|boolean|void|interface|console|log|if|else|test|checked_u32|fn|println|str|u\d+|i\d+)\b|\b\d+\b)/g;
  code.replaceChildren();
  for (const line of programs[selected][view].trimEnd().split("\n")) {
    const row = document.createElement("span");
    row.className = "line";
    line.split(tokens).forEach((part, index) => {
      if (index % 2 === 0) {
        row.append(part);
      } else {
        const span = document.createElement("span");
        span.className = part.startsWith("//") ? "comment" : part.startsWith('"') ? "string" :
          /^\d/.test(part) ? "numeric" : "keyword";
        span.textContent = part;
        row.append(span);
      }
    });
    code.append(row);
  }
  code.scrollLeft = 0;
}

function select(group, apply) {
  const items = document.querySelectorAll("[data-" + group + "]");
  items.forEach(button => button.addEventListener("click", () => {
    if (!programs) return;
    items.forEach(item => item.setAttribute("aria-pressed", String(button === item)));
    apply(button.dataset[group]);
    showSource();
  }));
}
function resetOutput() {
  revision++;
  result.textContent = "Press Run to start.";
  status.textContent = "WASM";
  result.className = "";
}
el("demo").addEventListener("input", resetOutput);
select("file", slug => {
  selected = slug;
  for (const [name, fields] of Object.entries(inputs)) {
    fields.hidden = fields.disabled = name !== slug;
  }
  resetOutput();
});
select("view", language => { view = language; });

el("demo").addEventListener("submit", async event => {
  event.preventDefault();
  if (!programs || run.disabled) return;
  const slug = selected;
  const started = revision;
  const args = Array.from(inputs[slug]?.elements ?? [], field =>
    field.type === "number" ? String(field.valueAsNumber) : field.value
  );
  const defaults = programs[slug].args;
  run.disabled = true;
  status.textContent = "Running";
  result.className = "";
  result.textContent = "";
  try {
    const output = await runDemo(slug, args);
    if (revision !== started) return;
    result.textContent = output;
    result.className = "done";
    status.textContent = "WASM";
    if (args.length === defaults.length && args.every((arg, i) => arg === defaults[i])) {
      status.textContent = output === programs[slug].output ? "✓ Matches native" : "Output differs";
    }
  } catch {
    if (revision === started) {
      status.textContent = "Error";
      result.textContent = "Unable to run WebAssembly. Check your connection and browser settings.";
    }
  } finally {
    run.disabled = false;
  }
});

document.querySelectorAll("[data-copy]").forEach(button => {
  const label = button.textContent;
  let timer;
  button.addEventListener("click", async () => {
    const id = button.dataset.copy;
    const text = id === "code" && programs ? programs[selected][view] : el(id).textContent;
    try {
      await navigator.clipboard.writeText(text);
      button.textContent = "Copied!";
    } catch {
      const range = document.createRange();
      range.selectNodeContents(el(id));
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = "Select and copy";
    }
    clearTimeout(timer);
    timer = setTimeout(() => { button.textContent = label; }, 1700);
  });
});

try {
  const response = await fetch("/demos/index.json");
  if (!response.ok) throw new Error("Missing examples");
  programs = await response.json();
  for (const [slug, fields] of Object.entries(inputs)) {
    programs[slug].args.forEach((arg, i) => { fields.elements[i].value = arg; });
  }
  showSource();
  run.disabled = false;
} catch {
  result.textContent = "Examples could not load. Reload the page to try again.";
  status.textContent = "Offline";
}
