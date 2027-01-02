// The steps are a table that must not wrap on a small screen: it gets its own scroll area. The
// text of the result stays the same, so copy and download work as usual.
export function renderResult() {
  queueMicrotask(() => {
    const out = document.getElementById("tool-output");
    const text = out.textContent;
    const mark = "\nSteps\n";
    const at = text.indexOf(mark);
    if (at < 0 || out.classList.contains("error")) return;
    const start = at + mark.length;
    const end = text.indexOf("\n\n", start);
    const table = document.createElement("span");
    table.className = "root-steps";
    table.tabIndex = 0;
    table.setAttribute("role", "region");
    table.setAttribute("aria-label", "Steps");
    table.textContent = text.slice(start, end < 0 ? undefined : end);
    out.replaceChildren(text.slice(0, start), table, end < 0 ? "" : text.slice(end));
  });
  return false;
}
