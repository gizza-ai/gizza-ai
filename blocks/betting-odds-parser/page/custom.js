// betting-odds-parser page module: every part of the text result in its own block, so that
// wide tables scroll sideways while notes wrap. The text itself stays as the core wrote it.

export function renderResult(value, { out }) {
  if (!value) return false;
  const parts = value.split("\n\n");
  out.replaceChildren();
  parts.forEach((part, i) => {
    const block = document.createElement("div");
    const isTable = /^(Odds|Outcome) {2,}/m.test(part);
    block.className = isTable ? "odds-block odds-table" : "odds-block";
    if (isTable) {
      block.tabIndex = 0;
      block.setAttribute("role", "region");
      block.setAttribute("aria-label", "Table of odds");
    }
    block.textContent = part;
    out.append(block);
    if (i === parts.length - 1) return;
    // Not shown, but the download takes the text of the whole output.
    const gap = document.createElement("span");
    gap.hidden = true;
    gap.textContent = "\n\n";
    out.append(gap);
  });
  return true;
}
