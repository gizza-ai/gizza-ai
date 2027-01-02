// triangle-solver page module: draws every solution above the result text. The numbers come
// from that text, so the drawing and the text cannot differ.

const NS = "http://www.w3.org/2000/svg";
const [WIDTH, HEIGHT, MARGIN] = [320, 240, 44];
let box;

function make(tag, attributes, text) {
  const el = document.createElementNS(NS, tag);
  for (const [name, value] of Object.entries(attributes)) el.setAttribute(name, value);
  if (text) el.textContent = text;
  return el;
}

/** The sides as shown, and the corners: A at 0, 0 and B to the right of it. */
function read(block) {
  const side = (n) => block.match(new RegExp(`^Side ${n} = (.+)$`, "m"))[1];
  const angle = parseFloat(block.match(/^Angle A = .*?([\d.e-]+)°/m)[1]) * (Math.PI / 180);
  const b = parseFloat(side("b"));
  return {
    labels: { a: side("a"), b: side("b"), c: side("c") },
    corners: { A: [0, 0], B: [parseFloat(side("c")), 0], C: [b * Math.cos(angle), b * Math.sin(angle)] },
  };
}

function size({ corners }) {
  const xs = Object.values(corners).map(([x]) => x);
  return { left: Math.min(...xs), width: Math.max(...xs) - Math.min(...xs), height: corners.C[1] };
}

function draw(triangle, scale, title) {
  const { left, width, height } = size(triangle);
  const place = ([x, y]) => [(WIDTH - width * scale) / 2 + (x - left) * scale, (HEIGHT + height * scale) / 2 - y * scale];
  const at = Object.fromEntries(Object.entries(triangle.corners).map(([n, p]) => [n, place(p)]));
  const svg = make("svg", { viewBox: `0 0 ${WIDTH} ${HEIGHT}`, role: "img", "aria-label": title });
  svg.append(make("polygon", { points: Object.values(at).map((p) => p.join(",")).join(" ") }));
  const middle = [0, 1].map((i) => (at.A[i] + at.B[i] + at.C[i]) / 3);
  for (const [n, [x, y]] of Object.entries(at)) {
    const [dx, dy] = [x - middle[0], y - middle[1]];
    const length = Math.hypot(dx, dy) || 1;
    svg.append(make("text", { x: x + (dx / length) * 15, y: y + (dy / length) * 15 + 5, "text-anchor": "middle", class: "tri-corner" }, n));
  }
  for (const [n, p, q] of [["a", at.B, at.C], ["b", at.A, at.C], ["c", at.A, at.B]]) {
    // Away from the triangle: c is below it, a and b are on the side where the third corner is not.
    const other = { a: at.A, b: at.B, c: at.C }[n];
    const [ex, ey] = [q[0] - p[0], q[1] - p[1]];
    const length = Math.hypot(ex, ey) || 1;
    let [nx, ny] = [ey / length, -ex / length];
    if (nx * (other[0] - p[0]) + ny * (other[1] - p[1]) > 0) [nx, ny] = [-nx, -ny];
    const anchor = nx > 0.3 ? "start" : nx < -0.3 ? "end" : "middle";
    svg.append(make("text", { x: (p[0] + q[0]) / 2 + nx * 9, y: (p[1] + q[1]) / 2 + ny * 14 + 5, "text-anchor": anchor }, n));
  }
  return svg;
}

export function setup({ out }) {
  box = document.createElement("div");
  box.className = "tri-drawings";
  box.hidden = true;
  out.before(box);
}

// Every calculation ends in one of these; false keeps the normal display of the text.
export function renderResult(text) {
  const blocks = (text || "").split("\nSteps")[0].match(/Side a = [\s\S]*?\nArea = /g) ?? [];
  const triangles = blocks.map(read);
  // One scale for both, so that they can be compared.
  const scale = Math.min(...triangles.map(size).map((s) => Math.min((WIDTH - 2 * MARGIN) / s.width, (HEIGHT - 2 * MARGIN) / (s.height || s.width))));
  box.replaceChildren(
    ...triangles.map((t, i) => {
      const name = triangles.length > 1 ? `Triangle ${i + 1}` : "Triangle";
      const figure = document.createElement("figure");
      const caption = document.createElement("figcaption");
      caption.textContent = `${triangles.length > 1 ? `${name}: ` : ""}a = ${t.labels.a}, b = ${t.labels.b}, c = ${t.labels.c}`;
      figure.append(draw(t, scale, `${name} with corners A, B and C, to scale`), caption);
      return figure;
    }),
  );
  box.hidden = !triangles.length;
  return false;
}

export function renderError() {
  box.hidden = true;
  return false;
}
