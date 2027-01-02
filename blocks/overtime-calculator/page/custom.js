// overtime-calculator page module: shows the custom limits only for custom rules.
// A field that is filled in is never hidden, so nothing unseen reaches the calculation.

const CUSTOM = ["daily_overtime_after", "daily_double_time_after", "weekly_overtime_after", "overtime_rate", "double_time_rate"];
const field = (name) => document.getElementById(`in-${name}`);

function arrange() {
  for (const name of CUSTOM) {
    const hidden = field("rules").value !== "custom" && field(name).value.trim() === "";
    field(name).hidden = hidden;
    document.querySelector(`label[for="in-${name}"]`).hidden = hidden;
  }
}

export function setup() {
  field("rules").addEventListener("input", arrange);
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
