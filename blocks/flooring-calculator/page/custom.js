// flooring-calculator page module.

export function setup() {
  // A number field reads "10%" or "8 tiles" as empty, and the value would be silently ignored.
  for (const name of ["waste_percent", "pieces_per_box"]) {
    const input = document.getElementById(`in-${name}`);
    input.type = "text";
    input.inputMode = "decimal";
  }
}

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "flooring-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
