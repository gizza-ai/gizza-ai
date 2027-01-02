// crosswind-calculator page module: the first lines, the answer, stand out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "cw-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
