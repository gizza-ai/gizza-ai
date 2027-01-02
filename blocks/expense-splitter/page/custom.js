// expense-splitter page module: the payments stand out above the table of balances.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n\n");
    const from = text.indexOf("\nBalance: ");
    if (end < 0 || from < end) return;
    const part = (className, content) =>
      Object.assign(document.createElement("span"), { className, textContent: content });
    out.replaceChildren(
      part("es-answer", text.slice(0, end)),
      "\n",
      part("es-table", text.slice(end + 1, from + 1)),
      text.slice(from + 1),
    );
  });
  return false;
}
