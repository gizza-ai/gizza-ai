// dice-probability-calculator page module: puts the table at the end of the
// result in its own scrolling element, so its columns stay aligned on a phone.

export function renderResult(_text, { out }) {
  // After the shared driver has set the text.
  queueMicrotask(() => {
    const text = out.textContent;
    const start = text.search(/^ *Total /m);
    if (start < 0) return;
    const table = Object.assign(document.createElement("span"), { className: "dice-table", textContent: text.slice(start), tabIndex: 0 });
    out.replaceChildren(text.slice(0, start), table);
  });
  return false;
}
