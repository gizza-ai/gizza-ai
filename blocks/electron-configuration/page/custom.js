// electron-configuration page module: draws the shells named in the result text
// as rings above it. The numbers come from the wasm module's report.
const NS = "http://www.w3.org/2000/svg";
let picture;

function node(tag, attributes, text) {
  const el = document.createElementNS(NS, tag);
  for (const [name, value] of Object.entries(attributes)) el.setAttribute(name, value);
  if (text) el.textContent = text;
  return el;
}

function draw(ion, protons, shells) {
  const nucleus = 30;
  const gap = 23;
  const half = nucleus + gap * shells.length + 12;
  const svg = node("svg", { xmlns: NS, viewBox: `${-half} ${-half} ${2 * half} ${2 * half}`, width: 2 * half, height: 2 * half });
  const label = `Shell diagram of ${ion}: ${shells.join(", ")} electrons`;
  svg.append(
    node("title", {}, label),
    node("rect", { x: -half, y: -half, width: 2 * half, height: 2 * half, fill: "#ffffff" }),
  );
  shells.forEach((count, i) => {
    const r = nucleus + gap * (i + 1);
    svg.append(node("circle", { r, fill: "none", stroke: "#94a3b8" }));
    for (let k = 0; k < count; k += 1) {
      const angle = (2 * Math.PI * k) / count - Math.PI / 2;
      svg.append(node("circle", {
        class: "electron",
        cx: (r * Math.cos(angle)).toFixed(2),
        cy: (r * Math.sin(angle)).toFixed(2),
        r: 4.5,
        fill: "#1d4ed8",
      }));
    }
  });
  const text = { "text-anchor": "middle", "font-family": "system-ui, sans-serif", fill: "#0f172a" };
  svg.append(
    node("circle", { r: nucleus, fill: "#fde68a", stroke: "#b45309" }),
    node("text", { ...text, y: 3, "font-size": 18, "font-weight": 700 }, ion),
    node("text", { ...text, y: 18, "font-size": 11 }, `${protons} p⁺`),
  );
  return { label, source: new XMLSerializer().serializeToString(svg) };
}

export function setup(ctx) {
  const image = document.createElement("img");
  const save = document.createElement("a");
  save.textContent = "Download diagram (SVG)";
  picture = document.createElement("div");
  picture.className = "ec-picture";
  picture.hidden = true;
  picture.append(image, save);
  ctx.out.before(picture);
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  const ion = /^.+ (?:atom|ion) \((.+)\)$/m.exec(text)?.[1];
  const protons = /^Atomic number (\d+)/m.exec(text)?.[1];
  const shells = /^Shells: ([\d, ]+)$/m.exec(text)?.[1].split(", ").map(Number);
  picture.hidden = !(ion && protons && shells);
  if (!picture.hidden) {
    const { label, source } = draw(ion, protons, shells);
    const [image, save] = picture.children;
    image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(source)}`;
    image.alt = label;
    save.href = image.src;
    save.download = `${/^[A-Za-z]+/.exec(ion)[0]}-shells.svg`;
  }
  return false;
}

export function renderError() {
  picture.hidden = true;
  return false;
}
