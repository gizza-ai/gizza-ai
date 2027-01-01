// asset-depreciation-calculator page module: shows only the fields of the chosen method.
// A field that is filled in is never hidden, so nothing unseen reaches the calculation.

const LIFE = ["useful_life", "first_year_months"];
const USES = {
  straight_line: LIFE,
  declining_balance: [...LIFE, "factor", "switch_to_straight_line"],
  sum_of_years_digits: LIFE,
  units_of_production: ["total_units", "units_per_year"],
  macrs: ["recovery_period"],
  excel_db: LIFE,
};
const FIELDS = [...new Set(Object.values(USES).flat())];
const field = (name) => document.getElementById(`in-${name}`);
const isFilled = (el) => (el.type === "checkbox" ? el.checked : el.value.trim() !== "");

function arrange() {
  const used = USES[field("method").value] ?? FIELDS;
  for (const name of FIELDS) {
    const hidden = !used.includes(name) && !isFilled(field(name));
    field(name).hidden = hidden;
    document.querySelector(`label[for="in-${name}"]`).hidden = hidden;
  }
}

export function setup() {
  field("method").addEventListener("input", arrange);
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
