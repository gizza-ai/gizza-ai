// cooking-convert page module: puts the table of several amounts in a fixed-width font. The shared
// page code shows the text first; the text stays the same, so Copy and Download work as usual.

function markTable(out) {
  if (out.querySelector(".amounts-table")) return;
  const [summary, block, ...rest] = out.textContent.split("\n\n");
  if (!block || !/^Input +Result +g per US cup\n/.test(block)) return;
  const table = document.createElement("span");
  table.className = "amounts-table";
  table.tabIndex = 0;
  table.setAttribute("role", "region");
  table.setAttribute("aria-label", "Converted amounts");
  table.textContent = block;
  out.replaceChildren(`${summary}\n\n`, table, rest.length ? `\n\n${rest.join("\n\n")}` : "");
}

export function setup({ out }) {
  new MutationObserver(() => markTable(out)).observe(out, { childList: true });
}
