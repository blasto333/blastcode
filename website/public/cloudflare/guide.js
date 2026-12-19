const button = document.getElementById("greet");
const label = button.querySelector("span");
const greeting = document.getElementById("greeting");
const time = document.getElementById("utc");
const center = document.getElementById("colo");
const status = document.getElementById("status");
const greetings = ["Good morning", "Good afternoon", "Good evening"];

button.addEventListener("click", async () => {
  button.disabled = true;
  label.textContent = "Running…";
  greeting.textContent = "Waiting for reply";
  time.textContent = "—";
  center.textContent = "—";
  status.textContent = "Contacting Cloudflare…";

  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 8000);
  try {
    const response = await fetch("/api/greeting", {
      signal: controller.signal,
      cache: "no-store",
      credentials: "omit",
      redirect: "error"
    });
    if (!response.ok) throw new Error("Request failed");
    const { greeting: message, utc, colo } = await response.json();
    if (!greetings.includes(message) || typeof utc !== "string" ||
        new Date(utc).toISOString() !== utc ||
        !(colo === null || (typeof colo === "string" && /^[A-Z]{3}$/.test(colo)))) {
      throw new Error("Unexpected reply");
    }
    greeting.textContent = message;
    time.textContent = utc.slice(11, 19) + " UTC";
    center.textContent = colo ?? "Unavailable";
    status.textContent = colo
      ? colo + " is the code for the Cloudflare data center that answered. Run again for a fresh time."
      : "This reply has no data center code. Run again for a fresh time.";
    label.textContent = "Run again";
  } catch {
    greeting.textContent = "No reply";
    status.textContent = controller.signal.aborted
      ? "The request timed out. Try again in a moment."
      : "Couldn’t get a greeting. Check your connection and try again.";
    label.textContent = "Try again";
  } finally {
    clearTimeout(timeout);
    button.disabled = false;
  }
});
button.disabled = false;
