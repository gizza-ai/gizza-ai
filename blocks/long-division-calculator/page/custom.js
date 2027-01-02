// long-division-calculator page module: the answer stands out, and the written work keeps its
// columns and scrolls sideways, while the steps wrap.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const start = text.indexOf("\nLong division\n\n");
    const end = text.indexOf("\n\nSteps\n", start);
    const first = text.indexOf("\n");
    if (first < 0 || start < 0 || end < 0) return;
    const part = (className, content) =>
      Object.assign(document.createElement("span"), { className, textContent: content });
    const from = start + "\nLong division\n\n".length;
    const work = part("ld-work", text.slice(from, end));
    work.tabIndex = 0; // so that the keyboard can scroll it
    work.setAttribute("role", "region");
    work.setAttribute("aria-label", "Long division layout");
    out.replaceChildren(
      part("ld-answer", text.slice(0, first)),
      part("ld-table", text.slice(first, start)),
      text.slice(start, from),
      work,
      text.slice(end),
    );
  });
  return false;
}
