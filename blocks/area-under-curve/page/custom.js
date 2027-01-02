// area-under-curve page module: the plot above the result text. The picture comes from the wasm
// module, which keeps the one of the last run; the text is the shared driver's.
let mod;
let box;

export function setup(ctx) {
  mod = ctx.mod;
  const save = Object.assign(document.createElement("a"), { textContent: "Download plot (SVG)", download: "area-under-curve.svg" });
  box = Object.assign(document.createElement("div"), { className: "auc-plot", hidden: true });
  box.append(document.createElement("img"), save);
  ctx.out.before(box);
  // The generated examples fill in every field, but a function and data exclude each other.
  const [cli, link] = document.querySelectorAll(".tool-cli-code code");
  if (cli && link) {
    cli.textContent = "gizza tool area-under-curve 'function=x^3 - x' from=-1 to=2";
    link.textContent = `${link.textContent.split("?")[0]}?function=x%5E3%20-%20x&from=-1&to=2`;
  }
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  const svg = text ? mod.picture() : "";
  box.hidden = !svg;
  if (svg) {
    const [image, save] = box.children;
    const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
    image.src = url;
    image.alt = `Plot of ${new DOMParser().parseFromString(svg, "image/svg+xml").querySelector("title")?.textContent} with the area shaded. The text below has the numbers.`;
    save.href = url;
  }
  return false;
}

export function renderError() {
  box.hidden = true;
  return false;
}
