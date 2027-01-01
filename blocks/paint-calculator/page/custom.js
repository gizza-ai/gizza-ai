// paint-calculator page module: the size field names the measurements the chosen surface needs.

const SIZES = {
  room: ["Length x width x height, with units", "12 ft x 15 ft x 8 ft"],
  walls: ["Length x height of each wall, with units", "12 ft x 8 ft; 10 ft x 8 ft"],
};
const input = (name) => document.getElementById(`in-${name}`);

function describeSize() {
  const [label, example] = SIZES[input("surface").value] || SIZES.room;
  const element = document.querySelector('label[for="in-size"]');
  if (element) element.textContent = label;
  input("size").placeholder = example;
}

export function setup() {
  // A number field reads "1,000" as empty, which would silently mean the default.
  for (const name of ["coats", "extra_percent"]) {
    input(name).type = "text";
    input(name).inputMode = "decimal";
  }
  input("surface").addEventListener("change", describeSize);
  describeSize();
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  describeSize();
  return false;
}

export function renderError() {
  describeSize();
  return false;
}
