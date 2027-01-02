// correlation-calculator page module: shows the scatter plot above the text. The wasm module
// keeps the plot of the last run.
let wasm;
let figure;

export function setup(ctx) {
  wasm = ctx.mod;
  figure = document.createElement("figure");
  figure.className = "correlation-plot";
  figure.hidden = true;
  figure.style.margin = "0 0 1rem";
  figure.innerHTML = '<img style="max-width:100%;height:auto"><figcaption><a download="correlation-scatter-plot.svg">Download plot (SVG)</a></figcaption>';
  ctx.out.before(figure);
  // The generated examples fill in every field, but data excludes x and y.
  const [cli, link] = document.querySelectorAll(".tool-cli-code code");
  if (cli && link) {
    cli.textContent = "gizza tool correlation-calculator 'x=1 2 3 4' 'y=2 1 4 3'";
    link.textContent = `${link.textContent.split("?")[0]}?x=1%202%203%204&y=2%201%204%203`;
  }
}

// Each run ends in one of these two; false leaves the text to the shared page code.
export function renderResult(text) {
  const svg = text ? wasm.scatter_plot() : "";
  figure.hidden = !svg;
  if (svg) {
    const source = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
    const title = new DOMParser().parseFromString(svg, "image/svg+xml").querySelector("title");
    const image = figure.querySelector("img");
    image.src = source;
    image.alt = `Scatter plot of ${title ? title.textContent : "the pairs"}. The numbers are in the text below.`;
    figure.querySelector("a").href = source;
  }
  return false;
}

export function renderError() {
  figure.hidden = true;
  return false;
}
