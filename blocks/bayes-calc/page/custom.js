// bayes-calc page module: a list to choose between the three forms of the calculation. It
// shows only the fields of that form, and follows the fields that a link or an example fills.

const FORMS = {
  test: ["A test with sensitivity and specificity", ["prior", "sensitivity", "specificity", "false_positive_rate", "results"]],
  odds: ["A prior and a likelihood ratio", ["prior", "likelihood_ratio"]],
  hypotheses: ["Several hypotheses", ["hypotheses", "normalize"]],
};
const EXAMPLES = { likelihood_ratio: "8.3", hypotheses: "Machine A, 20%, 5%\nMachine B, 30%, 3%\nMachine C, 50%, 1%" };
const FIELDS = [...new Set(Object.values(FORMS).flatMap(([, fields]) => fields))];
const field = (name) => document.getElementById(`in-${name}`);
const isFilled = (name) => field(name).type !== "checkbox" && field(name).value.trim() !== "";
let picker;
// Values of hidden fields, for when the visitor comes back to them.
let kept = {};

function show(names) {
  for (const name of FIELDS) {
    const hidden = !names.includes(name);
    field(name).hidden = hidden;
    for (const label of document.querySelectorAll(`label[for="in-${name}"]`)) label.hidden = hidden;
  }
}

function follow() {
  // The prior belongs to two forms, so it does not decide.
  const forms = Object.keys(FORMS).filter((form) => FORMS[form][1].some((name) => name !== "prior" && isFilled(name)));
  if (forms.length === 1) picker.value = forms[0];
  const names = [...forms, picker.value].flatMap((form) => FORMS[form][1]);
  // A prior next to a list of hypotheses is an error; show it, so that it can be removed.
  if (isFilled("prior")) names.push("prior");
  show(names);
}

function choose(compute) {
  const names = FORMS[picker.value][1];
  for (const name of FIELDS) {
    if (field(name).type === "checkbox") continue;
    if (!names.includes(name)) {
      if (isFilled(name)) kept[name] = field(name).value;
      field(name).value = "";
    } else if (!isFilled(name) && kept[name]) {
      field(name).value = kept[name];
      delete kept[name];
    }
  }
  compute();
}

export function setup({ compute }) {
  for (const [name, example] of Object.entries(EXAMPLES)) {
    // The example link on this page has "none" for the unused fields.
    if (field(name).value.trim() === "none") field(name).value = "";
    field(name).placeholder = example;
  }
  field("hypotheses").rows = 5;
  picker = Object.assign(document.createElement("select"), { id: "bayes-form", className: "tool-input" });
  for (const [form, [text]] of Object.entries(FORMS)) picker.append(new Option(text, form));
  const label = Object.assign(document.createElement("label"), { className: "tool-field-label", htmlFor: "bayes-form", textContent: "What do you know?" });
  document.querySelector('label[for="in-prior"]').before(label, picker);
  picker.addEventListener("change", () => choose(compute));
  document.getElementById("tool-reset")?.addEventListener("click", () => { kept = {}; });
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  follow();
  return false;
}

export function renderError() {
  follow();
  return false;
}
