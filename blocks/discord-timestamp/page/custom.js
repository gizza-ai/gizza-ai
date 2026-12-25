// discord-timestamp page module: a date picker next to the text field, and the codes as a
// list with a copy button each. The core returns JSON; everything is put on the page as text.

const $ = (id) => document.getElementById(id);

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

/** The text field stays the input that is read; the picker only writes to it. */
function addPicker() {
  const field = $("in-datetime");
  const row = make("div", "dts-pick");
  const label = make("label", "", "Or pick it:");
  const picker = make("input");
  picker.type = "datetime-local";
  picker.id = "dts-picker";
  picker.max = "9998-12-31T23:59";
  label.htmlFor = picker.id;
  picker.addEventListener("input", () => {
    if (!picker.value) return;
    field.value = picker.value.replace("T", " ");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  // Typed text makes the picked value out of date.
  field.addEventListener("input", (e) => { if (e.isTrusted) picker.value = ""; });
  document.addEventListener("click", (e) => {
    if (e.target.closest(".tool-example-chip, #tool-reset")) picker.value = "";
  }, true);
  row.append(label, picker);
  field.after(row);
}

export function setup() {
  // It would copy the whole table as one text. Each code has its own button.
  $("tool-copy-output")?.remove();
  addPicker();
}

function copyButton(code) {
  const button = make("button", "dts-copy", "Copy");
  button.type = "button";
  button.setAttribute("aria-label", `Copy ${code}`);
  // Leaving the text field after typing makes the page compute again. That would replace this
  // button in the middle of the click, so the field keeps the focus.
  button.addEventListener("mousedown", (e) => e.preventDefault());
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(code);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy"; }, 1500);
  });
  return button;
}

let shown = "";

export function renderResult(value, { out }) {
  if (!value) return false;
  // The same result again, when the keyboard focus moves on: keep the buttons.
  if (value === shown && out.querySelector(".dts-main")) return true;
  shown = value;
  const data = JSON.parse(value);
  const main = make("div", "dts-main");
  main.append(make("code", "dts-code", data.code), copyButton(data.code));
  const time = (iso) => iso.slice(0, 19).replace("T", " ");
  const local = `${time(data.local)} in ${data.timezone}`;
  const when = data.timezone === "UTC" ? local : `${local} (UTC${data.local.slice(19)}), ${time(data.utc)} UTC`;
  out.replaceChildren(main, make("p", "dts-when", when));

  if (data.notes.length) {
    const notes = make("ul", "dts-notes");
    notes.append(...data.notes.map((note) => make("li", "", note)));
    out.append(notes);
  }

  const table = make("table", "dts-table");
  table.append(make("caption", "", "All styles"));
  const body = make("tbody");
  for (const { name, code, example } of data.codes) {
    const row = make("tr");
    const shows = make("td", "", example);
    shows.append(make("span", "dts-name", name));
    const text = make("td");
    text.append(make("code", "", code));
    const copy = make("td");
    copy.append(copyButton(code));
    row.append(shows, text, copy);
    body.append(row);
  }
  table.append(body);
  out.append(table);
  return true;
}
