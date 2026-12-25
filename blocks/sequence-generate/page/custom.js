// sequence-generate page module: shows only the fields the chosen sequence uses.

const USES = { first_term: ["arithmetic", "geometric"], difference: ["arithmetic"], ratio: ["geometric"] };
const input = (name) => document.getElementById(`in-${name}`);
const unused = () => Object.keys(USES).filter((name) => !USES[name].includes(input("type").value));

function showFields() {
  const hide = unused();
  for (const name of Object.keys(USES)) {
    const field = input(name);
    const label = document.querySelector(`label[for="in-${name}"]`);
    const hidden = hide.includes(name);
    for (const part of [field, label]) part.style.display = hidden ? "none" : "";
  }
}

export function setup(ctx) {
  // A link can fill in fields that its sequence does not use. They are emptied, and named.
  const dropped = unused().filter((name) => input(name).value);
  const note = Object.assign(document.createElement("p"), { id: "seq-dropped", hidden: !dropped.length });
  note.textContent = `Left out because this sequence does not use it: ${dropped.join(", ").replaceAll("_", " ")}.`;
  ctx.out.before(note);
  const empty = () => unused().forEach((name) => (input(name).value = ""));
  empty();
  input("type").addEventListener("change", () => {
    note.hidden = true;
    empty();
  });
  showFields();
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  showFields();
  return false;
}

export function renderError() {
  showFields();
  return false;
}
