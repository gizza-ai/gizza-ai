// unit-price-compare page module.

// The first block is the answer, tables begin with "Rank", and the notes come last.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const [answer, ...blocks] = out.textContent.split("\n\n");
    if (!answer) return;
    const box = (name, text) => {
      const element = document.createElement("span");
      element.className = name;
      element.textContent = text;
      return element;
    };
    const parts = [box("price-answer", answer)];
    for (const block of blocks) {
      parts.push("\n\n", block.startsWith("Rank ") ? box("price-table", block) : block);
    }
    out.replaceChildren(...parts);
  });
  return false;
}
