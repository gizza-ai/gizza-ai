// bakers-percentage page module: the table keeps its columns and scrolls on a phone, and the hydration
// stands out. The text stays the same, so that Copy and Download keep working.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text.
  queueMicrotask(() => {
    const nodes = out.textContent.split("\n\n").flatMap((block, i) => {
      const element = document.createElement("span");
      if (block.startsWith("Ingredient  ")) {
        element.className = "dough-table";
        element.tabIndex = 0;
        element.textContent = block;
      } else if (/^(True hydration|Hydration)/.test(block)) {
        const [first, ...rest] = block.split("\n");
        const strong = document.createElement("strong");
        strong.textContent = first;
        element.append(strong, rest.map((line) => `\n${line}`).join(""));
      } else {
        element.textContent = block;
      }
      return i === 0 ? [element] : ["\n\n", element];
    });
    out.replaceChildren(...nodes);
  });
  return false;
}
