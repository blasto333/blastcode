const reference = document.getElementById("reference");
const toc = document.getElementById("toc");
const contents = document.getElementById("contents");
const mobile = matchMedia("(max-width: 760px)");
const sections = Array.from(toc.querySelectorAll("a"), item => ({
  item, node: document.getElementById(item.hash.slice(1)),
}));

function enableCopy(button, read) {
  const label = button.textContent;
  let reset;
  button.disabled = false;
  button.addEventListener("click", async () => {
    try {
      const value = read();
      if (typeof value === "string") {
        await navigator.clipboard.writeText(value);
      } else if (typeof ClipboardItem === "function" && navigator.clipboard?.write) {
        // Start the write during the click, even when the raw guide is still loading.
        const plain = value.then(text => new Blob([text], { type: "text/plain" }));
        await navigator.clipboard.write([new ClipboardItem({ "text/plain": plain })]);
      } else {
        await navigator.clipboard.writeText(await value);
      }
      button.textContent = "Copied!";
    } catch {
      button.textContent = "Copy blocked";
    }
    clearTimeout(reset);
    reset = setTimeout(() => { button.textContent = label; }, 1800);
  });
}

let active;
function updateSection() {
  const current = sections.findLast(({ node }) => node.getBoundingClientRect().top < 100);
  if (current === active) return;
  active?.item.removeAttribute("aria-current");
  current?.item.setAttribute("aria-current", "location");
  active = current;
}

contents.open = !mobile.matches;
mobile.addEventListener("change", () => { contents.open = !mobile.matches; });
toc.addEventListener("click", () => { if (mobile.matches) contents.open = false; });

// Blasto already rendered the guide. Only a copy request needs the original file.
enableCopy(document.getElementById("copy-doc"), async () => {
  const response = await fetch("/docs/language.md");
  if (!response.ok) throw new Error("Missing reference");
  return response.text();
});
for (const figure of reference.querySelectorAll("figure")) {
  enableCopy(figure.querySelector("button"), () => figure.querySelector("pre code").textContent);
}
updateSection();
window.addEventListener("scroll", updateSection, { passive: true });
