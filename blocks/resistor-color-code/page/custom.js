// resistor-color-code page module: a color picker per band, kept in sync with
// the "bands" text field, which stays the real input (deep links, examples and
// Reset work on it), and a picture above the result. Colors, their meanings and
// the picture all come from the wasm module. The result text is the shared
// driver's.

const FOR_VALUE = ["band_count", "tolerance", "tempco"];
const field = (name) => document.getElementById(`in-${name}`);
const element = (tag, props = {}, children = []) => {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
};

let mod;
let row;
let radios = [];
let picks = []; // one { job, select, swatch } per band
let picture;

function paint({ select, swatch }) {
  const shade = select.selectedOptions[0]?.dataset.shade || "";
  swatch.style.background = shade;
  swatch.classList.toggle("is-empty", !shade);
}

// Draw the selects for this many bands, with these colors already chosen.
function build(count, colors = []) {
  let digits = 0;
  picks = mod.choices(count).split("\n").map((line, i) => {
    const [job, ...options] = line.split("\t");
    const title = job === "digit" ? `Digit ${(digits += 1)}` : job[0].toUpperCase() + job.slice(1);
    const select = element("select", {}, [element("option", { value: "", textContent: "Choose" })]);
    for (const option of options) {
      const [name, shade, meaning] = option.split("|");
      const el = element("option", { value: name, textContent: `${name} ${meaning}` });
      el.dataset.shade = shade;
      select.append(el);
    }
    select.setAttribute("aria-label", `Band ${i + 1}: ${job}`);
    select.value = colors[i] || "";
    const pick = { job, select, swatch: element("span", { className: "rcc-swatch" }) };
    select.addEventListener("change", () => {
      paint(pick);
      publish();
    });
    paint(pick);
    return pick;
  });
  row.replaceChildren(
    ...picks.map(({ select, swatch, job }, i) =>
      element("label", { className: "rcc-band" }, [swatch, element("span", { textContent: `${i + 1}. ${job === "temperature coefficient" ? "temp. coeff." : job}` }), select]),
    ),
  );
  for (const radio of radios) radio.checked = Number(radio.value) === count;
}

// The text field gets the colors once every band has one.
function publish() {
  const colors = picks.map(({ select }) => select.value);
  field("bands").value = colors.every(Boolean) ? colors.join(" ") : "";
  field("value").value = "";
  for (const name of FOR_VALUE) field(name).value = "auto";
  field("bands").dispatchEvent(new Event("input", { bubbles: true }));
}

function changeCount(count) {
  const digits = picks.filter((p) => p.job === "digit").map((p) => p.select.value);
  const other = Object.fromEntries(picks.filter((p) => p.job !== "digit").map((p) => [p.job, p.select.value]));
  build(count);
  for (const pick of picks) {
    pick.select.value = pick.job === "digit" ? digits.shift() || "" : other[pick.job] || "";
    paint(pick);
  }
  publish();
}

export function setup(ctx) {
  mod = ctx.mod;
  const bands = field("bands");
  if (!bands) return;

  radios = [3, 4, 5, 6].map((n) => {
    const radio = element("input", { type: "radio", name: "rcc-count", value: String(n) });
    radio.addEventListener("change", () => changeCount(n));
    return radio;
  });
  row = element("div", { className: "rcc-bands" });
  const counts = element("fieldset", { className: "rcc-counts" }, [
    element("legend", { textContent: "Pick the colors, from left to right" }),
    ...radios.map((radio) => element("label", {}, [radio, `${radio.value} bands`])),
  ]);
  const picker = element("div", { className: "rcc-picker" }, [counts, row]);
  (document.querySelector('label[for="in-bands"]') || bands).before(picker);
  build(4);

  // The newest entry wins, so that nobody has to clear the other field first.
  bands.addEventListener("input", () => {
    if (!bands.value.trim()) return;
    field("value").value = "";
    for (const name of FOR_VALUE) field(name).value = "auto";
  });
  const useValue = () => {
    if (field("value").value.trim()) bands.value = "";
  };
  field("value").addEventListener("input", useValue);

  const image = element("img", {});
  const save = element("a", { textContent: "Download picture (SVG)", download: "resistor.svg" });
  picture = element("div", { className: "rcc-picture", hidden: true }, [image, save]);
  ctx.out.before(picture);
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text) {
  const colors = /^Bands \(\d\): (.+)$/m.exec(text)?.[1].split(", ") || [];
  picture.hidden = !colors.length;
  if (colors.length) {
    const [image, save] = picture.children;
    const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(mod.picture(colors.join(" ")))}`;
    image.src = url;
    image.alt = `Resistor with the bands ${colors.join(", ")}`;
    save.href = url;
  }
  const shown = picks.map(({ select }) => select.value);
  if (colors.length >= 3) {
    if (shown.join() !== colors.join()) build(colors.length, colors);
  } else if (colors.length || shown.every(Boolean)) {
    // A zero-ohm link, or everything was cleared.
    build(4);
  }
  return false;
}

export function renderError() {
  picture.hidden = true;
  return false;
}
