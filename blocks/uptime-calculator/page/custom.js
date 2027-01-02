// uptime-calculator page module.

const FIELD = {
  "availability-to-downtime": ["Availability, such as 99.9% or three nines", "99.9%"],
  "downtime-to-availability": ["Downtime, such as 43m12s, 4h or 90 min", "4h"],
  series: ["Availability of each service, such as 99.9%; 99.95%", "99.9%; 99.95%"],
  parallel: ["Availability of each service, such as 2 x 99%", "2 x 99%"],
};

export function setup() {
  // A number field reads "30 days" and "30,4375" as empty, and the value would be silently ignored.
  for (const id of ["in-month_days", "in-year_days"]) {
    const field = document.getElementById(id);
    field.type = "text";
    field.inputMode = "decimal";
  }
}

// The value field is named after what the chosen calculation expects.
function nameField() {
  const mode = document.getElementById("in-mode");
  const value = document.getElementById("in-value");
  const label = document.querySelector('label[for="in-value"]');
  if (!mode || !value || !FIELD[mode.value]) return;
  const [text, example] = FIELD[mode.value];
  if (label) label.textContent = text;
  value.placeholder = example;
}
document.addEventListener("change", nameField);

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  nameField();
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "uptime-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}

export function renderError() {
  nameField();
  return false;
}
