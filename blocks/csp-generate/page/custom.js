// csp-generate page module: each form of the policy on its own, with its own copy button.
// The core returns JSON; everything is put on the page as text.

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

let drawn = null;

export function setup() {
  // It would copy all forms and the notes at once.
  document.getElementById("tool-copy-output")?.remove();
  // The preset comes first for people. In meta.toml it is second, because the CLI example uses
  // the first field, and the preset "empty" alone is an error.
  const preset = document.getElementById("in-preset");
  const label = document.querySelector('label[for="in-preset"]');
  document.querySelector('label[for="in-default_src"]')?.before(label, preset);
}

function part(id, title, text) {
  const button = make("button", "csp-copy", "Copy");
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
  const head = make("div", "csp-head");
  head.append(make("span", "", title), button);
  const box = make("pre", "csp-text", text);
  box.id = `csp-${id}`;
  box.tabIndex = 0;
  box.setAttribute("role", "region");
  box.setAttribute("aria-label", title);
  const section = make("div", "csp-part");
  section.append(head, box);
  return section;
}

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".csp-text")) return true;
  drawn = value;
  const r = JSON.parse(value);
  const parts = [
    ["header", "Header", r.header],
    ["report-only", "Report-Only header (blocks nothing)", r.report_only_header],
    ["reporting", "Second header, for the reports", r.reporting_header],
    ["nginx", "nginx", r.nginx],
    ["apache", "Apache", r.apache],
    ["meta", "Meta tag, if you cannot send headers", r.meta],
  ].filter(([, , text]) => text);
  out.replaceChildren(...parts.map((p) => part(...p)));
  if (r.notes.length) {
    const list = make("ul", "csp-notes");
    list.append(...r.notes.map((note) => make("li", note.startsWith("Warning:") ? "csp-warning" : "", note)));
    out.append(list);
  }
  return true;
}
