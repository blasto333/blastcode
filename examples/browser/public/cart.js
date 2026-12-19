import { Blasto } from "./seat-kit/blasto.mjs";

const quantity = document.getElementById("quantity");
const rows = document.getElementById("rows");
const seats = document.querySelectorAll("#seats i");
const request = document.getElementById("request");
// Read the fixed path chosen by page.blasto before showing a sample request.
const quotePath = request.textContent;
const ask = document.getElementById("ask");
const result = document.getElementById("result");

try {
  // Load our own prebuilt program once. Each call below runs on this device.
  const shop = await Blasto.load("/seat-kit/program.wasm");

  function showSeats() {
    const count = Number(quantity.value);
    rows.textContent = shop.seating(count);
    seats.forEach((seat, index) => seat.classList.toggle("taken", index < count));
    request.textContent = "GET " + quotePath + "?quantity=" + count;
    result.textContent = "No quote yet";
  }

  showSeats();
  quantity.addEventListener("change", showSeats);
  quantity.disabled = false;
  ask.disabled = false;
} catch {
  rows.textContent = "Could not load the seating guide. Reload to try again.";
}

// Wait for a click before sending the quantity to the server.
ask.addEventListener("click", async () => {
  quantity.disabled = true;
  ask.disabled = true;
  result.textContent = "Getting a price…";
  try {
    const response = await fetch(quotePath + "?quantity=" + quantity.value, {
      signal: AbortSignal.timeout(8000),
      mode: "same-origin",
      credentials: "omit",
      redirect: "error"
    });
    if (!response.ok) throw new Error("Quote failed");
    const { dollars } = await response.json();
    if (!Number.isSafeInteger(dollars) || dollars < 0) throw new Error("Invalid quote");
    result.textContent = "$" + dollars;
  } catch {
    result.textContent = "Could not get a price. Try again.";
  } finally {
    quantity.disabled = false;
    ask.disabled = false;
  }
});
