// concrete-calculator page module: the size field names the measurements the chosen shape needs.

const SIZES = {
  slab: ["Length x width x thickness, with units", "10 ft x 12 ft x 4 in"],
  footing: ["Length x width x depth, with units", "40 ft x 16 in x 8 in"],
  column: ["Side x side x height, with units", "12 in x 12 in x 8 ft"],
  round_column: ["Diameter x height, with units", "12 in x 4 ft"],
  round_slab: ["Diameter x thickness, with units", "10 ft x 4 in"],
};
const input = (name) => document.getElementById(`in-${name}`);

function describeSize() {
  const [label, example] = SIZES[input("shape").value] || SIZES.slab;
  const element = document.querySelector('label[for="in-size"]');
  if (element) element.textContent = label;
  input("size").placeholder = example;
}

export function setup() {
  // A number field reads "1,000" as empty, which would silently mean the default.
  for (const name of ["quantity", "waste_percent"]) {
    input(name).type = "text";
    input(name).inputMode = "decimal";
  }
  input("shape").addEventListener("change", describeSize);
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
