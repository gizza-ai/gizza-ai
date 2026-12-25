// note-frequency-converter page module: puts the table of a list in a fixed-width font. The shared
// page code shows the text first; the text stays the same, so Copy and Download work as usual.

function markTable(out) {
  if (out.querySelector(".notes-table")) return;
  const [summary, block, ...rest] = out.textContent.split("\n\n");
  if (!block || !/^Input .* MIDI\n/.test(block)) return;
  const table = document.createElement("span");
  table.className = "notes-table";
  table.tabIndex = 0;
  table.setAttribute("role", "region");
  table.setAttribute("aria-label", "Converted notes");
  table.textContent = block;
  out.replaceChildren(`${summary}\n\n`, table, rest.length ? `\n\n${rest.join("\n\n")}` : "");
}

export function setup({ out }) {
  new MutationObserver(() => markTable(out)).observe(out, { childList: true });
}
