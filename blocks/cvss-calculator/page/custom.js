// cvss-calculator page module: a list per metric, kept in sync with the "vector" text field,
// which stays the real input (deep links, examples and Reset work on it). The metrics and
// their values come from the wasm module; the result text is the shared driver's.

const element = (tag, props = {}, children = []) => {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
};

const BASE = 8;
const TEMPORAL = 3;

let field;
let hint;
let selects = []; // one per metric, base metrics first
let picking = false;

const showHint = () => {
  const open = selects.slice(0, BASE).filter((s) => !s.value).length;
  hint.textContent = open && open < BASE ? `Choose ${open} more base metric${open > 1 ? "s" : ""} to get a score.` : "";
};

// The text field gets a vector once every base metric has a value.
function publish() {
  const complete = selects.slice(0, BASE).every((s) => s.value);
  const metrics = selects.filter((s) => s.value).map((s) => `${s.name}:${s.value}`);
  field.value = complete ? `CVSS:3.1/${metrics.join("/")}` : "";
  showHint();
  picking = true;
  field.dispatchEvent(new Event("input", { bubbles: true }));
  picking = false;
}

function picker(line) {
  const [key, name, ...values] = line.split("\t");
  const select = element("select", { name: key });
  if (!values[0].startsWith("X|")) select.append(element("option", { value: "", textContent: "Choose" }));
  for (const value of values) {
    const [letter, meaning] = value.split("|");
    // Not Defined is the same as leaving the metric out.
    select.append(element("option", { value: letter === "X" ? "" : letter, textContent: meaning }));
  }
  select.addEventListener("change", publish);
  selects.push(select);
  return element("label", { className: "cvss-metric" }, [`${name} (${key})`, select]);
}

export function setup({ mod }) {
  field = document.getElementById("in-vector");
  if (!field) return;
  const metrics = mod.choices().split("\n").map(picker);
  const grid = (from, to) => element("div", { className: "cvss-grid" }, metrics.slice(from, to));
  const optional = (title, from, to) =>
    element("details", { className: "cvss-group" }, [element("summary", { textContent: title }), grid(from, to)]);
  hint = element("p", { className: "cvss-hint" });
  hint.setAttribute("role", "status");
  const all = element("div", { className: "cvss-picker" }, [
    element("fieldset", { className: "cvss-group" }, [element("legend", { textContent: "Or pick the base metrics" }), grid(0, BASE)]),
    optional("Temporal metrics (optional)", BASE, BASE + TEMPORAL),
    optional("Environmental metrics (optional)", BASE + TEMPORAL),
    hint,
  ]);
  field.after(all);
}

// Called with every result; false keeps the shared rendering.
export function renderResult(text) {
  if (!field || picking) return false;
  const vector = /^Vector: CVSS:3\.\d\/(.+)$/m.exec(text)?.[1];
  const letters = Object.fromEntries((vector || "").split("/").map((pair) => pair.split(":")));
  for (const select of selects) {
    select.value = letters[select.name] || "";
    const group = select.closest("details");
    if (group && select.value) group.open = true;
  }
  showHint();
  return false;
}
