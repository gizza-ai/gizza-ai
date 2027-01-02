// macro-calculator page module.

// The fields of each calculation, with their label and example. Other fields are hidden,
// and web/src/lib.rs does not use them.
const CALORIES = ["Calories per day (kcal, or write kJ)", "2000"];
const MEALS = ["Meals per day (1 to 12)", "3"];
const FIELDS = {
  percentages: {
    calories: CALORIES,
    carbs: ["Carbohydrate (% of calories)", "40%"],
    protein: ["Protein (% of calories)", "30%"],
    fat: ["Fat (% of calories)", "30%"],
    meals: MEALS,
  },
  "body-weight": {
    calories: CALORIES,
    weight: ["Body weight (80 kg or 176 lb)", "80 kg"],
    protein: ["Protein (2 g/kg or 0.9 g/lb)", "2 g/kg"],
    fat: ["Fat (% of calories)", "25%"],
    meals: MEALS,
  },
  grams: {
    carbs: ["Carbohydrate (g)", "200 g"],
    protein: ["Protein (g)", "150 g"],
    fat: ["Fat (g)", "70 g"],
    alcohol: ["Pure alcohol (g, optional)", "0"],
    meals: MEALS,
  },
};

function showFields() {
  const mode = document.getElementById("in-mode");
  const fields = mode && FIELDS[mode.value];
  if (!fields) return;
  for (const name of ["calories", "weight", "carbs", "protein", "fat", "alcohol", "meals"]) {
    const input = document.getElementById(`in-${name}`);
    const label = document.querySelector(`label[for="in-${name}"]`);
    if (!input || !label) continue;
    const used = fields[name];
    for (const el of [input, label]) el.classList.toggle("macro-hidden", !used);
    if (used) [label.textContent, input.placeholder] = used;
  }
}

export function setup() {
  // A number field reads "3 meals" as empty, and the value would be silently ignored.
  const meals = document.getElementById("in-meals");
  if (meals) {
    meals.type = "text";
    meals.inputMode = "numeric";
  }
  // The generated examples do not fit the fields of one calculation.
  const [cli, link] = document.querySelectorAll(".tool-cli-code code");
  if (cli && link) {
    cli.textContent = "gizza tool macro-calculator calories=2000 carbs=40% protein=30% fat=30%";
    link.textContent = `${link.textContent.split("?")[0]}?mode=percentages&calories=2000&carbs=40%25&protein=30%25&fat=30%25&meals=3`;
  }
  showFields();
}
document.addEventListener("change", showFields);

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  showFields();
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "macro-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}

export function renderError() {
  showFields();
  return false;
}
