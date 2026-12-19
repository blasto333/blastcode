const reference = document.getElementById("reference");
const toc = document.getElementById("toc");
const contents = document.getElementById("contents");
const mobile = matchMedia("(max-width: 760px)");
const sections = [];

function element(tag, text = "") {
  const node = document.createElement(tag);
  node.textContent = text;
  return node;
}

function enableCopy(button, text) {
  const label = button.textContent;
  let reset;
  button.disabled = false;
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(text);
      button.textContent = "Copied!";
    } catch {
      button.textContent = "Copy blocked";
    }
    clearTimeout(reset);
    reset = setTimeout(() => { button.textContent = label; }, 1800);
  });
}

// The reference uses a limited Markdown subset. Treat HTML as plain text.
function inline(node, text) {
  const spans = /`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\((https:\/\/[^\s)]+)\)/g;
  let cursor = 0;
  for (const match of text.matchAll(spans)) {
    node.append(text.slice(cursor, match.index));
    const [raw, code, bold, label, url] = match;
    if (code) node.append(element("code", code));
    if (bold) node.append(inline(element("strong"), bold));
    if (url) {
      const link = element("a", label);
      link.href = url;
      node.append(link);
    }
    cursor = match.index + raw.length;
  }
  node.append(text.slice(cursor));
  return node;
}

function heading(level, title) {
  const node = element("h" + level);
  const label = title.replace(/[`*]/g, "");
  const slug = label.toLowerCase().replace(/[^a-z0-9\s-]/g, "").trim().replace(/\s+/g, "-") || "section";
  node.id = slug;
  for (let n = 2; document.getElementById(node.id); n++) node.id = slug + "-" + n;
  if (level === 1) return inline(node, title);
  const anchor = element("a");
  anchor.href = "#" + node.id;
  node.append(inline(anchor, title));
  if (level === 2) {
    const item = element("a", label);
    item.href = anchor.hash;
    toc.append(item);
    sections.push({ node, item });
  }
  return node;
}

function sample(language, code) {
  const figure = element("figure");
  const title = element("figcaption");
  const copy = element("button", "Copy code");
  enableCopy(copy, code);
  title.append(element("span", language || "Code"), copy);
  const pre = element("pre");
  pre.tabIndex = 0;
  pre.append(element("code", code));
  figure.append(title, pre);
  return figure;
}

function render(markdown) {
  reference.replaceChildren();
  const lines = markdown.split(/\r?\n/);
  for (let i = 0; i < lines.length;) {
    const line = lines[i++];
    if (!line.trim()) continue;
    const title = line.match(/^(#{1,4}) (.+)$/);
    if (title) {
      reference.append(heading(title[1].length, title[2]));
    } else if (line.startsWith("```")) {
      const code = [];
      while (i < lines.length && !lines[i].startsWith("```")) code.push(lines[i++]);
      i++;
      reference.append(sample(line.slice(3).trim(), code.join("\n")));
    } else if (line.startsWith("- ")) {
      const list = element("ul");
      i--;
      while (lines[i]?.startsWith("- ")) list.append(inline(element("li"), lines[i++].slice(2)));
      reference.append(list);
    } else {
      let text = line;
      while (lines[i]?.trim() && !/^(#{1,4} |```|- )/.test(lines[i])) text += " " + lines[i++].trim();
      reference.append(inline(element("p"), text));
    }
  }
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

try {
  const response = await fetch("/docs/language.md");
  if (!response.ok) throw new Error("Missing reference");
  const text = await response.text();
  render(text);
  enableCopy(document.getElementById("copy-doc"), text);
  document.getElementById(location.hash.slice(1))?.scrollIntoView({ behavior: "instant" });
  updateSection();
  window.addEventListener("scroll", updateSection, { passive: true });
} catch {
  reference.replaceChildren(element("h1", "Blasto language reference"),
    element("p", "Couldn’t load the reference. Try Raw Markdown above or reload this page."));
}
