// tire-size-compare page module: puts the two tables of the result in a fixed-width font.
// The shared page code shows the text first. The text stays the same, so its Copy and
// Download buttons work as usual.

const isTable = (block) => /^( {20}|Speedometer, )/.test(block);

function markTables(out) {
  if (out.querySelector(".tire-table")) return;
  const parts = out.textContent.split("\n\n");
  if (!parts.some(isTable)) return;
  out.replaceChildren(
    ...parts.flatMap((block, i) => {
      const gap = i ? ["\n\n"] : [];
      if (!isTable(block)) return [...gap, block];
      const table = document.createElement("span");
      table.className = "tire-table";
      table.tabIndex = 0;
      table.textContent = block;
      return [...gap, table];
    }),
  );
}

export function setup({ out }) {
  new MutationObserver(() => markTables(out)).observe(out, { childList: true });
}
