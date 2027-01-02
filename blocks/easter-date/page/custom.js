// easter-date page module.

export function setup() {
  const years = document.getElementById("in-years");
  if (!years || document.getElementById("this-year")) return;
  // The calculation has no clock, so the page gives it the year of this device.
  const year = new Date().getFullYear();
  const button = Object.assign(document.createElement("button"), { id: "this-year", type: "button", className: "this-year", textContent: `Use this year (${year})` });
  button.addEventListener("click", () => {
    years.value = String(year);
    years.dispatchEvent(new Event("input", { bubbles: true }));
  });
  years.after(button);
}

// The first block is the answer, the last one the notes, and those between them are tables.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const blocks = out.textContent.split("\n\n");
    if (!blocks[0]) return;
    const span = (className, textContent) => Object.assign(document.createElement("span"), { className, textContent });
    const parts = blocks.flatMap((block, i) => {
      const last = i === blocks.length - 1;
      if (i === 0) return [span("easter-answer", block), last ? "" : "\n\n"];
      if (block.startsWith("Notes\n")) return [block];
      // The line break at the end of a block element takes no space.
      return last ? [span("easter-table", block)] : [span("easter-table", `${block}\n`), "\n"];
    });
    out.replaceChildren(...parts);
  });
  return false;
}
