// color-mixer page module: draws the mix, the colors (each a color picker that writes to the
// colors field) and the steps above the text result.

let panel;
let field;
let drawn = "";

const el = (tag, props = {}, ...children) => {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
};

export function setup({ out }) {
  field = document.getElementById("in-colors");
  panel = el("div", { id: "mixer-panel", hidden: true });
  out.before(panel);
}

function write(colors) {
  field.value = colors.map(([, text, share]) => (share ? `${text} ${share}` : text)).join("\n");
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

// Two layers: the checkerboard of the element shows through a transparent color.
function swatch(tag, hex, props) {
  const node = el(tag, props);
  node.style.setProperty("--mixer-color", hex);
  return node;
}

function picker(colors, i) {
  const [hex, text] = colors[i];
  const input = el("input", { type: "color", value: hex.slice(0, 7), ariaLabel: `Color ${i + 1}: ${text}` });
  // "change" and not "input": this redraws the panel, which would close the picker.
  input.addEventListener("change", () => {
    write(colors.map((c, j) => (j === i ? [c[0], input.value + hex.slice(7), c[2]] : c)));
  });
  return input;
}

function copyButton(hex, percent) {
  const label = `${percent}%: copy ${hex}`;
  const button = swatch("button", hex, { type: "button", className: "mixer-swatch", title: label, ariaLabel: label });
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(hex);
      status.textContent = `Copied ${hex}`;
    } catch {
      status.textContent = hex;
    }
  });
  return button;
}

const status = el("p", { id: "mixer-status", role: "status" });

function draw(text) {
  // Leaving a field runs the tool again. Without a change the panel must stay, or the button
  // that is being clicked is replaced before the click ends.
  if (!panel || text === drawn) return;
  drawn = text;
  panel.hidden = !text;
  if (!text) return;
  const rows = text.split("\n").map((row) => row.split("\t"));
  const of = (kind) => rows.filter((r) => r[0] === kind).map((r) => r.slice(1));
  const [[mix]] = of("mix");
  const colors = of("color");
  const steps = of("step");
  const add = el("button", { id: "mixer-add", type: "button", className: "tool-widget-btn", textContent: "Add a color", hidden: colors.length >= 16 });
  // A list of parts needs a number for every color.
  const parts = colors.every((c) => c[2] && !c[2].endsWith("%"));
  add.addEventListener("click", () => write([...colors, ["", "#ffffff", parts ? "1" : ""]]));
  status.textContent = steps.length ? "Select a step to copy its hex code." : "";
  panel.replaceChildren(
    swatch("div", mix, { id: "mixer-mix", className: "mixer-swatch", role: "img", ariaLabel: `Mixed color ${mix}` }),
    el("div", { id: "mixer-colors" }, ...colors.map((_, i) => picker(colors, i)), add),
    el("div", { id: "mixer-steps", hidden: !steps.length }, ...steps.map(([hex, percent]) => copyButton(hex, percent))),
    status,
  );
}

// Every run ends in one of these two; false keeps the shared rendering.
export function renderResult(_text, { cfg, mod, helpers }) {
  const values = cfg.inputs.map((input) => helpers.readField(document.getElementById(input.elementId)));
  draw(mod.swatches(...values));
  return false;
}

export function renderError() {
  draw("");
  return false;
}
