// bowling-score-calculator page module: the scores stand out above the tables.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n\n");
    if (end < 0) return;
    const part = (className, content) =>
      Object.assign(document.createElement("span"), { className, textContent: content });
    const notes = text.indexOf("\n\nNotes\n");
    const from = notes < 0 ? text.length : notes;
    out.replaceChildren(
      part("bs-answer", text.slice(0, end)),
      part("bs-table", text.slice(end, from)),
      text.slice(from),
    );
  });
  return false;
}
