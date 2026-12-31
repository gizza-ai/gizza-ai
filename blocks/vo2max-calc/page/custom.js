// vo2max-calc page module: the test comes first, and only its own fields are shown.
// A field with a value is never hidden, so nothing unseen reaches the calculation.

const FIELDS = {
  distance: ["cooper"],
  time: ["run_1_5_mile", "rockport"],
  heart_rate: ["rockport"],
  weight: ["rockport"],
};
const field = (name) => document.getElementById(`in-${name}`);
const label = (name) => document.querySelector(`label[for="in-${name}"]`);
// What was typed for each test, to bring it back when the visitor returns to it.
let kept = {};
let current;

function arrange() {
  current = field("test").value;
  for (const [name, tests] of Object.entries(FIELDS)) {
    const hidden = !tests.includes(current) && field(name).value === "";
    field(name).hidden = hidden;
    label(name).hidden = hidden;
  }
}

// A time for 1.5 miles is not a time for one mile, so the fields do not carry over.
function switchTest() {
  kept[current] = Object.fromEntries(Object.keys(FIELDS).map((name) => [name, field(name).value]));
  for (const name of Object.keys(FIELDS)) field(name).value = kept[field("test").value]?.[name] ?? "";
}

export function setup(ctx) {
  field("distance").parentElement.prepend(label("test"), field("test"));
  // "input" comes before "change", and the shared driver recomputes on both.
  field("test").addEventListener("input", switchTest);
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
