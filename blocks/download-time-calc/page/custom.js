// download-time-calc page module: the first line of the result is the answer and stands out.

export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "transfer-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
