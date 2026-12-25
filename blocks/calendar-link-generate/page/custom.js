// calendar-link-generate page module: date pickers that follow "All day", and the list of
// links. The core returns JSON; everything is put on the page as text, never as HTML.

const PICKERS = [["in-start", "09:00"], ["in-end", "10:00"]];
const DAY = /^\d{4}-\d{2}-\d{2}$/;
const $ = (id) => document.getElementById(id);

/** Days only for an all-day event, else days and times. A field with typed text stays as it is. */
function setAllDay(on) {
  $("in-all_day").checked = on;
  for (const [id, time] of PICKERS) {
    const el = $(id);
    const type = on ? "date" : "datetime-local";
    if (el.type === type || el.type === "text") continue;
    const value = el.value;
    if (on) el.dataset.time = value.slice(11);
    el.type = type;
    el.value = !value ? "" : on ? value.slice(0, 10) : `${value}T${el.dataset.time || time}`;
  }
  for (const id of ["in-duration_minutes", "in-timezone"]) $(id).disabled = on;
  if (on) $("in-duration_minutes").value = "";
}

/** Before an example or Reset fills the fields. */
function resetPickers(on) {
  for (const [id] of PICKERS) {
    const el = $(id);
    delete el.dataset.time;
    el.value = "";
    el.type = "datetime-local";
  }
  setAllDay(on);
}

export function setup({ cfg }) {
  // It would copy buttons and labels as one text. Each link has its own button.
  $("tool-copy-output")?.remove();

  // A picker silently drops what it cannot show, such as "2027-03-10T14:00Z" in a deep link.
  // Show that as text, and let the tool read it or explain it.
  const query = new URLSearchParams(location.search);
  const [start, end] = [query.get("start") || "", query.get("end") || ""];
  setAllDay($("in-all_day").checked || (DAY.test(start) && (!end || DAY.test(end))));
  for (const [id, value] of [["in-start", start], ["in-end", end]]) {
    if (!value) continue;
    $(id).value = value;
    if ($(id).value) continue;
    $(id).type = "text";
    $(id).value = value;
  }

  $("in-all_day").addEventListener("change", (e) => setAllDay(e.target.checked));
  // Capturing, so that the pickers have the right type when the page fills them.
  document.addEventListener("click", (e) => {
    const chip = e.target.closest(".tool-example-chip");
    if (chip) resetPickers(cfg.examples[Number(chip.dataset.example)]?.params.all_day === "true");
    else if (e.target.closest("#tool-reset")) resetPickers(false);
  }, true);
}

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

function copyButton(label, text, name) {
  const button = make("button", "cal-copy", label);
  button.type = "button";
  if (name) button.setAttribute("aria-label", `${label} ${name}`);
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = label; }, 1500);
  });
  return button;
}

function readonly(tag, value, name) {
  const el = make(tag, "cal-text");
  el.readOnly = true;
  el.value = value;
  el.setAttribute("aria-label", name);
  el.addEventListener("focus", () => el.select());
  return el;
}

export function renderResult(value, { out }) {
  if (!value) return false;
  const data = JSON.parse(value);
  out.replaceChildren(make("p", "cal-when", data.when));
  for (const { name, url } of data.links) {
    const row = make("div", "cal-row");
    const open = make("a", "cal-open", name);
    open.href = url;
    open.target = "_blank";
    open.rel = "noopener noreferrer";
    row.append(open, readonly("input", url, `${name} link`), copyButton("Copy", url, `${name} link`));
    out.append(row);
  }
  const all = data.links.map(({ name, url }) => `${name}: ${url}`).join("\n");
  const buttons = make("div", "cal-buttons");
  buttons.append(copyButton("Copy all links", all), copyButton("Copy HTML", data.html));
  out.append(buttons);
  const details = make("details", "cal-html");
  const html = readonly("textarea", data.html, "HTML for an email or web page");
  html.rows = 5;
  details.append(make("summary", "", "Show the HTML for an email or web page"), html);
  out.append(details);
  if (data.notes.length) {
    const list = make("ul", "cal-notes");
    list.append(...data.notes.map((note) => make("li", "", note)));
    out.append(list);
  }
  return true;
}
