// encoded-polyline-decoder page module: the points or the polyline on their own, so that
// copying and saving never includes the summary. Everything is put on the page as text.

const FILES = {
  lines: ["points.txt", "text/plain"],
  csv: ["points.csv", "text/csv"],
  geojson: ["route.geojson", "application/geo+json"],
  gpx: ["route.gpx", "application/gpx+xml"],
  polyline: ["polyline.txt", "text/plain"],
};
// A long list makes the page slow. Copy and Download always have all of it.
const SHOWN = 100000;

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

let fileUrl = null;
let drawn = null;

export function setup() {
  // It would copy the summary and buttons too. The result has its own button.
  document.getElementById("tool-copy-output")?.remove();
}

function copyButton(label, text) {
  const button = make("button", "poly-button", label);
  button.type = "button";
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = label; }, 1500);
  });
  return button;
}

export function renderResult(value, { out }) {
  if (!value) {
    drawn = null;
    return false;
  }
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".poly-output")) return true;
  drawn = value;
  const r = JSON.parse(value);
  const [name, type] = FILES[r.format];
  if (fileUrl) URL.revokeObjectURL(fileUrl);
  fileUrl = URL.createObjectURL(new Blob([r.output], { type }));

  const cut = r.output.length > SHOWN;
  const box = make("pre", `poly-output${["polyline", "geojson"].includes(r.format) ? " poly-wrap" : ""}`, cut ? `${r.output.slice(0, SHOWN)}…` : r.output);
  box.tabIndex = 0;
  box.setAttribute("role", "region");
  box.setAttribute("aria-label", r.action === "encode" ? "Encoded polyline" : "Decoded points");
  const save = make("a", "poly-button", `Download ${name}`);
  save.href = fileUrl;
  save.download = name;
  const buttons = make("div", "poly-buttons");
  buttons.append(copyButton(r.action === "encode" ? "Copy polyline" : "Copy points", r.output));
  if (r.escaped_output) buttons.append(copyButton("Copy for source code (\\\\)", r.escaped_output));
  buttons.append(save);

  const b = r.bounding_box;
  const facts = make("p", "poly-box", `Bounding box: south ${b.south}, west ${b.west}, north ${b.north}, east ${b.east}`);
  out.replaceChildren(make("p", "poly-text", r.text), box, buttons, facts);
  const notes = cut ? [`Only the first ${SHOWN.toLocaleString("en")} characters are shown. Copy and Download have all of it.`, ...r.notes] : r.notes;
  if (notes.length) {
    const list = make("ul", "poly-notes");
    list.append(...notes.map((note) => make("li", "", note)));
    out.append(list);
  }
  return true;
}
