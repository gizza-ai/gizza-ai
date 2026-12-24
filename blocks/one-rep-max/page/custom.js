// one-rep-max page module: puts the tables at the end of the result in their own
// scrolling element, so their columns stay aligned on a phone.

export function renderResult(_text, { out }) {
  // After the shared driver has set the text.
  queueMicrotask(() => {
    const text = out.textContent;
    const start = text.search(/^% of max /m);
    if (start < 0) return;
    const table = Object.assign(document.createElement("span"), { className: "orm-table", textContent: text.slice(start), tabIndex: 0 });
    out.replaceChildren(text.slice(0, start), table);
  });
  return false;
}
