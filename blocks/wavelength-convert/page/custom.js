// wavelength-convert page module: shows only the fields for the chosen type of wave.
// A field that is filled in is never hidden, so nothing unseen reaches the calculation.

const FIELDS = { refractive_index: "light", wavelength_in: "light", sound_speed: "sound", air_temperature: "sound" };
const TYPED = ["value", "refractive_index", "sound_speed", "air_temperature"];
const field = (name) => document.getElementById(`in-${name}`);
// What was typed for light and for sound, to bring it back when the visitor returns to it.
let kept = {};
let current;

function arrange() {
  current = field("wave").value;
  for (const [name, wave] of Object.entries(FIELDS)) {
    const choice = name === "wavelength_in";
    // Where the wavelength is measured only matters in a medium.
    const needed = wave === current && (!choice || field("refractive_index").value.trim() !== "");
    const filled = choice ? current === "light" && field(name).value === "medium" : field(name).value !== "";
    field(name).hidden = !needed && !filled;
    document.querySelector(`label[for="in-${name}"]`).hidden = !needed && !filled;
  }
}

// 500 nm of light is not 500 nm of sound, so the fields do not carry over.
function switchWave() {
  kept[current] = Object.fromEntries(TYPED.map((name) => [name, field(name).value]));
  for (const name of TYPED) field(name).value = kept[field("wave").value]?.[name] ?? "";
  field("value").placeholder = field("wave").value === "sound" ? "440 Hz" : "500 nm";
}

export function setup() {
  // "input" comes before "change", and the shared driver recomputes on both.
  field("wave").addEventListener("input", switchWave);
  document.getElementById("tool-reset")?.addEventListener("click", () => (kept = {}));
  arrange();
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  arrange();
  return false;
}

export function renderError() {
  arrange();
  return false;
}
