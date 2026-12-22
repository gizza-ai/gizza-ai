// punnett-square page module: the square as a picture above the result text.
// The picture comes from the wasm module; the text is the shared driver's.

const value = (name) => document.getElementById(`in-${name}`)?.value ?? "";
let mod;
let picture;

export function setup(ctx) {
  mod = ctx.mod;
  const save = Object.assign(document.createElement("a"), { textContent: "Download picture (SVG)", download: "punnett-square.svg" });
  picture = Object.assign(document.createElement("div"), { className: "ps-picture", hidden: true });
  picture.append(document.createElement("img"), save);
  ctx.out.before(picture);
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  picture.hidden = !text;
  if (text) {
    const [image, save] = picture.children;
    const svg = mod.picture(value("parent1"), value("parent2"), value("traits"), value("dominance"));
    const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
    image.src = url;
    // Keep the letters readable in large squares; the box around it scrolls.
    const width = Number(/ width="(\d+)"/.exec(svg)?.[1]);
    image.style.minWidth = width > 600 ? `${Math.round(width * 0.85)}px` : "";
    image.alt = `Punnett square for ${value("parent1").trim()} and ${value("parent2").trim()}. The table below has the same content.`;
    save.href = url;
  }
  return false;
}

export function renderError() {
  picture.hidden = true;
  return false;
}
