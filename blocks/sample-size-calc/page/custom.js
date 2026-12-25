// sample-size-calc page module: shows only the fields that the chosen study uses, with an
// example in each. A field that is filled in stays visible, because an error mentions it.
const EXAMPLES = {
  survey_percentage: { expected_percentage: "50%", margin_of_error: "5%", population: "20,000" },
  survey_average: { standard_deviation: "15", margin_of_error: "2.5", population: "20,000" },
  compare_percentages: { expected_percentage: "10%", difference: "2 points", difference_type: "", power: "80%", sides: "" },
  compare_averages: { standard_deviation: "15", difference: "7.5", power: "80%", sides: "" },
};
const NAMES = [...new Set(Object.values(EXAMPLES).flatMap(Object.keys))];
// The same field has another role in a survey than in an A/B test.
const LABELS = {
  expected_percentage: ["Expected percentage (empty is 50%)", "Current percentage"],
  sample_size: ["Or: number of people you have", "Or: number of people you have per group"],
};
const field = (name) => document.getElementById(`in-${name}`);

function update() {
  const examples = EXAMPLES[field("study")?.value] ?? {};
  for (const [name, texts] of Object.entries(LABELS)) {
    const label = document.querySelector(`label[for="in-${name}"]`);
    if (label) label.textContent = texts[field("study")?.value.startsWith("compare") ? 1 : 0];
  }
  for (const name of NAMES) {
    const input = field(name);
    if (!input) continue;
    const isList = input.tagName === "SELECT";
    const isEmpty = isList ? input.selectedIndex === 0 : !input.value.trim();
    // Not while someone types in it: that would move the focus.
    const isShown = name in examples || !isEmpty || input === document.activeElement;
    for (const element of [input, document.querySelector(`label[for="in-${name}"]`)]) {
      if (element) element.style.display = isShown ? "" : "none";
    }
    if (!isList && name in examples) input.placeholder = examples[name];
  }
}

export function setup() {
  // The printed example link has "none" in the fields it does not use.
  for (const name of [...NAMES, "sample_size"]) {
    const input = field(name);
    if (input?.value === "none") input.value = "";
  }
  if (field("sample_size")) field("sample_size").placeholder = "leave empty to calculate it";
  // After the focus has moved on.
  document.addEventListener("focusout", () => setTimeout(update));
  update();
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  update();
  return false;
}

export function renderError() {
  update();
  return false;
}
