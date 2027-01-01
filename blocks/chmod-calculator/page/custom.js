// chmod-calculator page module: tick boxes for the twelve permission bits, kept in sync with the
// "mode" text field, which stays the real input (deep links, examples and Reset work on it).
// Reading and writing modes is done by the wasm module; the result text is the shared driver's.

const element = (tag, props = {}, children = []) => {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
};

const ROWS = [["Owner", 0o100], ["Group", 0o10], ["Others", 0o1]];
const RIGHTS = [["Read", 4], ["Write", 2], ["Execute", 1]];
const SPECIAL = [["Setuid", 0o4000], ["Setgid", 0o2000], ["Sticky", 0o1000]];

let field;
let umask;
let wasm;
const boxes = [];

function sync() {
  const bits = Math.max(0, wasm.bits_of(field.value, umask ? umask.value : ""));
  for (const { box, bit } of boxes) box.checked = (bits & bit) !== 0;
}

function publish() {
  const bits = boxes.reduce((sum, { box, bit }) => (box.checked ? sum + bit : sum), 0);
  field.value = wasm.mode_with(field.value, bits);
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

function tick(group, name, bit, value) {
  const box = element("input", { type: "checkbox" });
  box.setAttribute("aria-label", `${group} ${name}`.trim());
  box.addEventListener("change", publish);
  boxes.push({ box, bit });
  return element("label", { className: "chmod-box" }, [box, ` ${name} (${value})`]);
}

export function setup({ mod }) {
  field = document.getElementById("in-mode");
  if (!field) return;
  wasm = mod;
  umask = document.getElementById("in-umask");
  const rows = ROWS.map(([who, unit]) =>
    element("div", { className: "chmod-row" }, [
      element("span", { className: "chmod-who", textContent: who }),
      ...RIGHTS.map(([name, value]) => tick(who, name, value * unit, value)),
    ]));
  const special = element("div", { className: "chmod-row" }, [
    element("span", { className: "chmod-who", textContent: "Special" }),
    ...SPECIAL.map(([name, bit]) => tick("", name, bit, bit.toString(8))),
  ]);
  field.after(element("fieldset", { className: "chmod-grid" }, [element("legend", { textContent: "Or tick the permissions" }), ...rows, special]));
  field.addEventListener("input", sync);
  sync();
}

// Both are called after every run, also after examples, links and Reset. The shared page code
// still shows the text.
export function renderResult() {
  if (wasm) sync();
  return false;
}

export function renderError() {
  if (wasm) sync();
  return false;
}
