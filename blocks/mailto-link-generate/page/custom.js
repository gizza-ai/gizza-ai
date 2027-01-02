// mailto-link-generate page module: three versions of the link with a copy button each. The
// core returns JSON; everything is put on the page as text, never as HTML.

const $ = (id) => document.getElementById(id);
const BREAKS = /[\r\n\v\f\u0085\u2028\u2029]+/g;
// What a line break becomes in a field with one line. The browser would remove it without a
// trace and join two addresses or words.
const ONE_LINE = { to: ", ", cc: ", ", bcc: ", ", subject: " ", link_text: " " };

function flatten(text, glue) {
  // A line that already ends with a separator needs no second one.
  return text.trim().replace(glue === " " ? BREAKS : /\s*[,;]?[^\S\r\n]*[\r\n\v\f\u0085\u2028\u2029]+\s*/g, glue);
}

export function setup() {
  // It would copy labels and buttons too. Each version has its own button.
  $("tool-copy-output")?.remove();
  const query = new URLSearchParams(location.search);
  for (const [name, glue] of Object.entries(ONE_LINE)) {
    const field = $(`in-${name}`);
    const linked = query.get(name);
    if (linked && linked.search(BREAKS) >= 0) field.value = flatten(linked, glue);
    field.addEventListener("paste", (event) => {
      const text = event.clipboardData?.getData("text/plain") || "";
      if (text.search(BREAKS) < 0) return;
      event.preventDefault();
      field.setRangeText(flatten(text, glue), field.selectionStart, field.selectionEnd, "end");
      field.dispatchEvent(new Event("input", { bubbles: true }));
    });
  }
}

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

function version(name, value) {
  const row = make("div", "mailto-row");
  const head = make("div", "mailto-head");
  const text = make("textarea", "mailto-text");
  text.readOnly = true;
  text.value = value;
  text.rows = Math.min(8, Math.max(2, Math.ceil(value.length / 80)));
  text.setAttribute("aria-label", name);
  text.addEventListener("focus", () => text.select());
  const button = make("button", "mailto-copy", "Copy");
  button.type = "button";
  button.setAttribute("aria-label", `Copy ${name}`);
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(value);
    } catch {
      text.select();
      done = "Press Ctrl+C";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy"; }, 1500);
  });
  head.append(make("span", "", name), button);
  row.append(head, text);
  return row;
}

export function renderResult(value, { out }) {
  if (!value) return false;
  const link = JSON.parse(value);
  const open = make("a", "mailto-open", "Open in email app");
  open.href = link.uri;
  const foot = make("p", "mailto-foot");
  foot.append(open, ` (${link.length} characters)`);
  out.replaceChildren(version("Mailto link", link.uri), version("HTML", link.html), version("Markdown", link.markdown), foot);
  if (link.notes.length) {
    const list = make("ul", "mailto-notes");
    list.append(...link.notes.map((note) => make("li", "", note)));
    out.append(list);
  }
  return true;
}
