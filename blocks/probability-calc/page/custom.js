// probability-calc page module: hides the fields that the chosen distribution and
// question do not use, and shows the distribution as a picture above the result.
// Which fields are in use and the picture come from the wasm module.

const FIELDS = ["distribution", "find", "x", "x2", "probability", "mean", "sd", "n", "p", "df", "df2"];
const field = (name) => document.getElementById(`in-${name}`);
const value = (name) => field(name)?.value ?? "";
let mod;
let picture;

function showUsedFields() {
  const used = mod.fields(value("distribution"), value("find")).split(" ");
  for (const name of FIELDS.slice(2)) {
    const hidden = !used.includes(name);
    field(name).hidden = hidden;
    document.querySelector(`label[for="in-${name}"]`).hidden = hidden;
  }
}

export function setup(ctx) {
  mod = ctx.mod;
  const save = Object.assign(document.createElement("a"), { textContent: "Download picture (SVG)", download: "probability.svg" });
  picture = Object.assign(document.createElement("div"), { className: "pc-picture", hidden: true });
  picture.append(document.createElement("img"), save);
  ctx.out.before(picture);
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  showUsedFields();
  const svg = text ? mod.picture(...FIELDS.map(value)) : "";
  picture.hidden = !svg;
  if (svg) {
    const [image, save] = picture.children;
    const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
    image.src = url;
    image.alt = `Graph of the ${/<title>([^<]*)/.exec(svg)?.[1]}. The text below has the numbers.`;
    save.href = url;
  }
  return false;
}

export function renderError() {
  showUsedFields();
  picture.hidden = true;
  return false;
}
