// raid-calculator page module.

export function setup() {
  // A number field reads "2 groups" as empty, and the value would be silently ignored.
  const groups = document.getElementById("in-groups");
  groups.type = "text";
  groups.inputMode = "numeric";
}

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "raid-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
