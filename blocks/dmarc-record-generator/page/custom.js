// dmarc-record-generator page module: the name and the value on their own, each with a copy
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
  const button = make("button", "dmarc-copy", "Copy");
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
  const head = make("div", "dmarc-head");
  head.append(make("span", "", title), button);
  const box = make("pre", "dmarc-text", text);
  box.id = `dmarc-${id}`;
  box.tabIndex = 0;
  box.setAttribute("role", "region");
  box.setAttribute("aria-label", title);
  const section = make("div", "dmarc-part");
  section.append(head, box);
  return section;
}

function remarks(className, title, list) {
  if (!list.length) return [];
  const ul = make("ul", className);
  ul.append(...list.map((text) => make("li", "", text)));
  return [make("h3", "", title), ul];
}

function tags(list) {
  const table = make("table", "dmarc-tags");
  const body = make("tbody");
  for (const t of list) {
    const row = make("tr");
    const name = make("th", "", `${t.tag}=${t.value}`);
    name.scope = "row";
    row.append(name, make("td", "", t.in_record ? t.meaning : `${t.meaning} (default, not in the record)`));
    body.append(row);
  }
  table.append(body);
  return [make("h3", "", "What each tag means"), table];
}

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".dmarc-text")) return true;
  drawn = value;
  const r = JSON.parse(value);
  out.replaceChildren(
    make("p", "dmarc-summary", r.summary),
    part("name", "Name (host) of the TXT record", r.name),
    part("value", "Value", r.value),
    make("p", "", r.where_to_publish),
    ...remarks("dmarc-warnings", "Warnings", r.warnings),
    ...remarks("dmarc-notes", "Notes", r.notes),
  );
  if (r.authorization_records.length) {
    out.append(make("h3", "", "Records that other domains must publish"));
    r.authorization_records.forEach((a, i) => {
      out.append(make("p", "", a.explanation), part(`authorization-${i + 1}`, `TXT record for the owner of ${a.publisher}`, a.zone_line));
    });
  }
  out.append(part("zone", "Line for a zone file", r.zone_line), ...tags(r.tags));
  out.append(make("h3", "", "Rollout in three steps"));
  for (const s of r.rollout) {
    const title = `Step ${s.step}: ${s.policy}${s.chosen ? " (the policies you chose)" : ""}`;
    out.append(make("p", "dmarc-before", `Before step ${s.step}: ${s.before}`), part(`step-${s.step}`, title, s.value));
  }
  return true;
}
