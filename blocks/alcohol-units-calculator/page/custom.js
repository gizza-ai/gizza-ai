// alcohol-units-calculator page module: the units stand out, and the tables keep their columns.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const blocks = out.textContent.split("\n\n");
    if (!blocks[0]) return;
    const nodes = blocks.flatMap((block, i) => {
      const lines = block.split("\n");
      const isAnswer = lines[1]?.includes(" UK units, ");
      const name = isAnswer ? "units-answer" : block.startsWith("Drink  ") ? "units-table" : "";
      const element = document.createElement("span");
      element.className = name;
      if (isAnswer) {
        const strong = document.createElement("strong");
        strong.textContent = lines[1];
        element.append(`${lines[0]}\n`, strong, `\n${lines.slice(2).join("\n")}`);
      } else {
        element.textContent = block;
      }
      return i === 0 ? [element] : ["\n\n", element];
    });
    out.replaceChildren(...nodes);
  });
  return false;
}
