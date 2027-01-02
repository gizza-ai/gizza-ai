// board-foot-calculator page module: the total stands out, and a wide table scrolls by itself.
const part = (className, text) => Object.assign(document.createElement("span"), { className, textContent: text });

export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const total = text.indexOf("\n");
    const table = text.indexOf("\nSize ") + 1;
    if (total < 0 || table < 1) return;
    const blank = text.indexOf("\n\n", table);
    const end = blank < 0 ? text.length : blank + 1;
    out.replaceChildren(part("board-total", text.slice(0, total)), text.slice(total, table), part("board-table", text.slice(table, end)), text.slice(end));
  });
  return false;
}
