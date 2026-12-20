const fields = ["through", "topic", "title", "summary", "pr"];
const limits = { topic: 36, title: 96, summary: 460 };
const cutoff = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
const timeZone = "America/New_York";
const calendar = new Intl.DateTimeFormat("en-US", {
  timeZone, year: "numeric", month: "2-digit", day: "2-digit", era: "short",
});
const display = new Intl.DateTimeFormat("en-US", { timeZone, dateStyle: "long" });

export function prepareUpdates(source) {
  if (typeof source !== "string") throw new TypeError("Expected updates as JSON text");
  const updates = JSON.parse(source);
  if (!Array.isArray(updates) || !updates.length) throw new Error("Expected a nonempty list of updates");

  let previous;
  return updates.map((entry, index) => {
    const name = "Update " + (index + 1);
    if (!entry || Object.keys(entry).length !== fields.length || !fields.every(key => Object.hasOwn(entry, key))) {
      throw new Error(name + " must have exactly " + fields.join(", "));
    }
    const { through, topic, title, summary, pr } = entry;
    if (!Number.isInteger(pr) || pr < 1 || pr > 2147483647) throw new Error(name + " has an invalid PR number");
    // Preserve plain text for escaping once in the HTML and XML templates.
    for (const [key, limit] of Object.entries(limits)) {
      const value = entry[key];
      if (typeof value !== "string" || !value || value.trim() !== value || [...value].length > limit ||
          /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\uFFFE\uFFFF]/u.test(value)) {
        throw new Error(name + " needs single-line " + key + " text of 1 to " + limit + " characters");
      }
    }

    // Round-trip to reject nonexistent dates that Date silently moves into the next month.
    const date = typeof through === "string" && cutoff.test(through) ? new Date(through) : null;
    if (!date || Number.isNaN(date.getTime()) || date.toISOString() !== through.replace("Z", ".000Z")) {
      throw new Error(name + " needs a valid UTC cutoff in through (YYYY-MM-DDTHH:mm:ssZ)");
    }
    const parts = Object.fromEntries(calendar.formatToParts(date).map(part => [part.type, part.value]));
    if (parts.era !== "AD") throw new Error(name + " needs a positive New York calendar year");
    const day = parts.year.padStart(4, "0") + "-" + parts.month + "-" + parts.day;
    if (previous && day >= previous) throw new Error(name + " must be an earlier New York day");
    previous = day;
    return { day, label: display.format(date), rfc: date.toUTCString(), topic, title, summary, pr };
  });
}
