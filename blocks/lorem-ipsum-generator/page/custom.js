// lorem-ipsum-generator page module: the counts and notes under the text, outside of the
// result so that Copy and Download give the text alone, and a button for another seed.

let counts;
let notes;

export function setup({ out }) {
  counts = Object.assign(document.createElement("p"), { id: "lorem-counts", hidden: true });
  notes = Object.assign(document.createElement("ul"), { id: "lorem-notes", hidden: true });
  out.after(counts, notes);

  const seed = document.getElementById("in-seed");
  const button = Object.assign(document.createElement("button"), {
    id: "lorem-new",
    className: "tool-widget-btn",
    type: "button",
    textContent: "New random text",
  });
  button.addEventListener("click", () => {
    let next = seed.value;
    while (next === seed.value) next = String(1 + Math.floor(Math.random() * 999999));
    seed.value = next;
    seed.dispatchEvent(new Event("input", { bubbles: true }));
  });
  seed.after(button);
}

function show(lines) {
  if (!counts) return;
  const [first = "", ...rest] = lines;
  counts.textContent = first;
  counts.hidden = !first;
  notes.replaceChildren(...rest.map((text) => Object.assign(document.createElement("li"), { textContent: text })));
  notes.hidden = !rest.length;
}

// Every run ends in one of these two; false keeps the shared rendering.
export function renderResult(_text, { cfg, mod, helpers }) {
  const values = cfg.inputs.map((input) => helpers.readField(document.getElementById(input.elementId)));
  show(mod.about(...values).split("\n").filter(Boolean));
  return false;
}

export function renderError() {
  show([]);
  return false;
}
