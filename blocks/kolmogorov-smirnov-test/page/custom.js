// kolmogorov-smirnov-test page module: shows only the fields of the chosen comparison. A field
// with a value is never hidden, so nothing unseen reaches the test.

const FIELDS = {
  data2: ["sample"],
  mean: ["normal", "exponential"],
  sd: ["normal"],
  min: ["uniform"],
  max: ["uniform"],
  rate: ["exponential"],
};
const field = (name) => document.getElementById(`in-${name}`);
const isFilled = (name) => field(name).value.trim() !== "";
// What was entered for each comparison, to bring it back when the visitor returns to it.
let kept = {};
let current;

function arrange() {
  current = field("compare_to").value;
  for (const [name, targets] of Object.entries(FIELDS)) {
    const hidden = !targets.includes(current) && !isFilled(name);
    field(name).hidden = hidden;
    for (const label of document.querySelectorAll(`label[for="in-${name}"]`)) label.hidden = hidden;
  }
}

function switchComparison() {
  const names = Object.keys(FIELDS);
  kept[current] = Object.fromEntries(names.map((name) => [name, field(name).value]));
  const before = kept[field("compare_to").value] ?? {};
  for (const name of names) field(name).value = before[name] ?? "";
}

// A page starts with two samples. This runs before links and saved settings are filled in.
for (const option of field("compare_to").options) option.defaultSelected = option.value === "sample";

export function setup() {
  // A number field reads "1,5" as empty, which would hide the mistake.
  for (const name of ["mean", "sd", "min", "max", "rate", "alpha"]) {
    field(name).type = "text";
    field(name).inputMode = "text";
  }
  // "input" comes before "change", and the shared driver recomputes on both.
  field("compare_to").addEventListener("input", switchComparison);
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
