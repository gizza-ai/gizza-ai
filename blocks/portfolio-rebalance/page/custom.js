// portfolio-rebalance page module: puts the table of the result in a monospace block that scrolls
// sideways. The text stays the same, so copy and download are not affected.

export function renderResult(value, ctx) {
  queueMicrotask(() => {
    const text = ctx.out.textContent;
    const start = text.indexOf("\nHolding ") + 1;
    if (!start || text !== value) return;
    const blank = text.indexOf("\n\n", start);
    const end = blank < 0 ? text.length : blank;
    const table = Object.assign(document.createElement("span"), { className: "pr-table", tabIndex: 0 });
    table.textContent = text.slice(start, end);
    ctx.out.replaceChildren(text.slice(0, start), table, text.slice(end));
  });
  return false;
}
