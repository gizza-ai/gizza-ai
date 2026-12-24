// beam-deflection-calculator page module: the diagrams above the result text.
// The picture comes from the wasm module; the text is the shared driver's.

const FIELDS = ["span", "loads", "support", "overhang", "elastic_modulus", "section", "units"];
const value = (name) => document.getElementById(`in-${name}`)?.value ?? "";
let mod;
let picture;

export function setup(ctx) {
  mod = ctx.mod;
  const save = Object.assign(document.createElement("a"), { textContent: "Download diagrams (SVG)", download: "beam-diagrams.svg" });
  picture = Object.assign(document.createElement("div"), { className: "bd-picture", hidden: true });
  picture.append(document.createElement("img"), save);
  ctx.out.before(picture);
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  picture.hidden = !text;
  if (text) {
    const [image, save] = picture.children;
    const svg = mod.picture(...FIELDS.map(value));
    const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
    image.src = url;
    image.alt = `${/<title>([^<]*)/.exec(svg)?.[1]}. The text below has the numbers.`;
    save.href = url;
  }
  return false;
}

export function renderError() {
  picture.hidden = true;
  return false;
}
