// lottery-odds-calculator page module: the kind of bonus must be chosen, and the two
// tables of the text result are shown as real tables.
export function setup() {
  const select = document.getElementById("in-bonus");
  const given = new URLSearchParams(location.search).has("bonus") || select.selectedIndex > 0;
  // Selected by default, so that Reset comes back to it.
  select.prepend(new Option("Choose…", "", true, !given));
  select.addEventListener("change", follow);
  document.getElementById("tool-reset")?.addEventListener("click", follow);
  follow();
}

// The placeholders in meta.toml also make the example link, so they fit "No bonus ball".
function follow() {
  const kind = document.getElementById("in-bonus").value;
  document.getElementById("in-extra").placeholder = { none: "none", same_pool: "1" }[kind] ?? "1 of 26";
  document.getElementById("in-paying").placeholder = kind === "none" ? "5, 4, 3" : "5+1, 5+0, 4+1";
}

export function renderError() {
  follow();
  return false;
}

function table(block) {
  const [caption, ...lines] = block.split("\n");
  const el = document.createElement("table");
  const pays = /  pays$/m.test(block) ? " (paying tiers in bold)" : "";
  const title = Object.assign(document.createElement("div"), { className: "lo-title", textContent: caption.replace(/:$/, pays) });
  const rows = lines.map((line) => line.trim().split(/\s{2,}/));
  const head = el.createTHead().insertRow();
  for (const text of rows[0]) head.append(Object.assign(document.createElement("th"), { scope: "col", textContent: text }));
  const body = el.createTBody();
  for (const cells of rows.slice(1)) {
    const row = body.insertRow();
    // A paying tier has "pays" after the last column. Bold takes less room.
    if (cells.length > rows[0].length) row.className = "lo-pays";
    for (const text of cells.slice(0, rows[0].length)) row.insertCell().textContent = text;
  }
  const scroll = Object.assign(document.createElement("div"), { className: "lo-scroll" });
  scroll.append(el);
  const whole = document.createElement("div");
  whole.append(title, scroll);
  return whole;
}

export function renderResult(text, { out }) {
  follow();
  const blocks = text.split("\n\n");
  if (blocks.length < 3) return false;
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    if (out.textContent !== text) return;
    out.replaceChildren(
      ...blocks.map((block, i) => {
        if (block.startsWith("Exactly ")) return table(block);
        return Object.assign(document.createElement("div"), { className: i ? "lo-text" : "lo-answer", textContent: block });
      }),
    );
  });
  return false;
}
