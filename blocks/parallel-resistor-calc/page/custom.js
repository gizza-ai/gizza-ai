// parallel-resistor-calc page module: the first line, the answer, stands out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "prc-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
