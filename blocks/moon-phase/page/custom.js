// moon-phase page module: a drawing of the Moon above the text result. The text itself is
// shown, copied and saved by the shared page code.

const NS = "http://www.w3.org/2000/svg";
let figure = null;

function svg(tag, attributes) {
  const el = document.createElementNS(NS, tag);
  for (const [name, value] of Object.entries(attributes)) el.setAttribute(name, value);
  return el;
}

export function setup({ out }) {
  // The browser's date and time pickers drop text they cannot show, such as ?date=today or
  // ?time=10pm in a link. Show it in a plain field instead.
  const query = new URLSearchParams(location.search);
  for (const name of ["date", "time"]) {
    const field = document.getElementById(`in-${name}`);
    const text = query.get(name);
    if (field && text && !field.value) {
      field.type = "text";
      field.value = text;
    }
  }
  figure = document.createElement("figure");
  figure.className = "moon-figure";
  figure.hidden = true;
  out.before(figure);
}

// Seen from the north, a waxing Moon is lit on the right.
function draw(lit, waxing) {
  const picture = svg("svg", { viewBox: "0 0 100 100", role: "img" });
  picture.setAttribute("aria-label", `Drawing of the Moon, ${lit}% lit${waxing ? " on the right" : " on the left"}`);
  picture.append(svg("circle", { cx: 50, cy: 50, r: 48, class: "moon-dark" }));
  // Half a circle on the lit side, then half an ellipse back along the edge of the shadow.
  const width = Math.abs(1 - lit / 50) * 48;
  const path = svg("path", {
    d: `M50 2A48 48 0 0 1 50 98A${width} 48 0 0 ${lit < 50 ? 0 : 1} 50 2Z`,
    class: "moon-lit",
  });
  if (!waxing) path.setAttribute("transform", "matrix(-1 0 0 1 100 0)");
  picture.append(path);
  const caption = document.createElement("figcaption");
  caption.textContent = "As seen from the Northern Hemisphere. From the Southern Hemisphere it is upside down, so the other side is lit.";
  figure.replaceChildren(picture, caption);
  figure.hidden = false;
}

export function renderResult(value) {
  const lit = /, ([\d.]+)% illuminated/.exec(value);
  if (lit) draw(Number(lit[1]), value.includes("Trend: waxing"));
  else figure.hidden = true;
  return false; // the shared code shows the text
}

export function renderError() {
  figure.hidden = true;
  return false;
}
