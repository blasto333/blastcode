const form = document.querySelector("form");
const fields = [...form.querySelectorAll("input")];
const submit = form.querySelector("button");
const result = document.querySelector("#result");
const max = 4294967295;
let pending;

function show(text, error = false) {
  result.classList.toggle("error", error);
  result.value = text;
}

function reset() {
  pending?.abort();
  pending = undefined;
  submit.disabled = false;
  show("—");
}

form.addEventListener("input", reset);
form.addEventListener("submit", async event => {
  event.preventDefault();
  const query = new URLSearchParams();
  for (const field of fields) {
    if (!/^[0-9]+$/.test(field.value) || field.valueAsNumber > max) {
      show("Use whole numbers from 0 to 4,294,967,295.", true);
      field.focus();
      return;
    }
    query.append(field.name, String(field.valueAsNumber));
  }
  const request = new AbortController();
  pending = request;
  submit.disabled = true;
  show("Calculating…");
  const timeout = setTimeout(() => request.abort(), 8000);
  try {
    const response = await fetch("/calculate?" + query, {
      signal: request.signal, credentials: "omit", cache: "no-store", redirect: "error",
    });
    if (!response.ok) throw new Error("Calculation failed");
    const { result: answer } = await response.json();
    if (!Number.isInteger(answer) || answer < 0 || answer > max) throw new Error("Unexpected result");
    if (pending === request) show(String(answer));
  } catch {
    if (pending === request) show("Couldn’t calculate. Check the numbers and the local server.", true);
  } finally {
    clearTimeout(timeout);
    if (pending === request) {
      pending = undefined;
      submit.disabled = false;
    }
  }
});

// Blasto templates allow variable text only between tags. Copy the checked
// parameter names into the controls after registering the form handlers.
for (const field of fields) {
  field.name = field.closest("label").querySelector("span").textContent;
}
submit.disabled = false;
