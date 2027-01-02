// paper-size-lookup page module.

export function setup() {
  // A number field reads "300 dpi" as empty, and the value would be silently ignored.
  const dpi = document.getElementById("in-dpi");
  dpi.type = "text";
  dpi.inputMode = "decimal";
}

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "paper-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
