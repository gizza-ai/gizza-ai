// projectile-motion page module: the path as a picture above the result text.
// The picture comes from the wasm module; the text is the shared driver's.

const FIELDS = ["speed", "angle", "height", "landing_height", "distance", "gravity", "units"];
const value = (name) => document.getElementById(`in-${name}`)?.value ?? "";
let mod;
let picture;

export function setup(ctx) {
  mod = ctx.mod;
  const save = Object.assign(document.createElement("a"), { textContent: "Download picture (SVG)", download: "projectile-motion.svg" });
  picture = Object.assign(document.createElement("div"), { className: "pm-picture", hidden: true });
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
