// 555-timer-calc page module: shows the fields that belong to the chosen circuit.
// A field with a value in it stays visible, so that an error about it makes sense.

const ONLY = {
  r2: ["astable", "astable_diode"],
  frequency: ["astable", "astable_diode"],
  duty: ["astable", "astable_diode"],
  pulse_width: ["monostable"],
};
const isEmpty = (text) => ["", "none", "solve", "?"].includes(text.trim().toLowerCase());
const input = (name) => document.getElementById(`in-${name}`);

function showFields() {
  const mode = input("mode").value;
  for (const [name, modes] of Object.entries(ONLY)) {
    const hidden = !modes.includes(mode) && isEmpty(input(name).value);
    input(name).hidden = hidden;
    document.querySelector(`label[for="in-${name}"]`).hidden = hidden;
  }
}

export function setup() {
  input("mode").addEventListener("input", showFields);
  showFields();
}

// Every calculation ends in one of these; false keeps the normal display.
export function renderResult() {
  showFields();
  return false;
}

export function renderError() {
  showFields();
  return false;
}
