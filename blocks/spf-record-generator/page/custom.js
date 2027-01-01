// spf-record-generator page module: the name and the value on their own, each with a copy
// button. The core returns JSON; everything is put on the page as text, never as HTML.

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

let drawn = null;

export function setup() {
  // It would copy labels and notes too. Each part has its own button.
  document.getElementById("tool-copy-output")?.remove();
}

function part(id, title, text) {
  const button = make("button", "spf-copy", "Copy");
  button.type = "button";
  button.setAttribute("aria-label", `Copy: ${title}`);
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy"; }, 1500);
  });
  const head = make("div", "spf-head");
  head.append(make("span", "", title), button);
  const box = make("pre", "spf-text", text);
  box.id = `spf-${id}`;
  box.tabIndex = 0;
  box.setAttribute("role", "region");
  box.setAttribute("aria-label", title);
  const section = make("div", "spf-part");
  section.append(head, box);
  return section;
}

function remarks(className, title, list) {
  if (!list.length) return [];
  const ul = make("ul", className);
  ul.append(...list.map((text) => make("li", "", text)));
  return [make("h3", "", title), ul];
}

function terms(list) {
  const table = make("table", "spf-tags");
  const body = make("tbody");
  for (const t of list) {
    const row = make("tr");
    const name = make("th", "", t.term);
    name.scope = "row";
    row.append(name, make("td", "", t.lookups ? `${t.meaning} (${t.lookups} DNS lookup)` : t.meaning));
    body.append(row);
  }
  table.append(body);
  return [make("h3", "", "What each term means"), table];
}

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".spf-text")) return true;
  drawn = value;
  const r = JSON.parse(value);
  out.replaceChildren(
    make("p", "spf-summary", r.summary),
    part("name", "Name (host) of the TXT record", r.name),
    part("value", "Value", r.value),
    make("p", "", r.where_to_publish),
    ...remarks("spf-warnings", "Warnings", r.warnings),
    ...remarks("spf-notes", "Notes", r.notes),
    make("h3", "", "DNS lookups"),
    make("p", "spf-lookups", `${r.lookups.text}.`),
    ...terms(r.terms),
    part("zone", "Line for a zone file", r.zone_line),
  );
  return true;
}
