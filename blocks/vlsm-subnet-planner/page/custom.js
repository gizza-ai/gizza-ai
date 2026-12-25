// vlsm-subnet-planner page module: puts the table of the plan in a fixed-width font. The shared
// page code shows the text first; the text stays the same, so Copy and Download work as usual.

function markTable(out) {
  if (out.querySelector(".vlsm-table")) return;
  const [summary, block, ...rest] = out.textContent.split("\n\n");
  if (!block || !/^Name .* Broadcast /.test(block)) return;
  const table = document.createElement("span");
  table.className = "vlsm-table";
  table.tabIndex = 0;
  table.setAttribute("role", "region");
  table.setAttribute("aria-label", "Subnets");
  table.textContent = block;
  out.replaceChildren(`${summary}\n\n`, table, rest.length ? `\n\n${rest.join("\n\n")}` : "");
}

export function setup({ out }) {
  new MutationObserver(() => markTable(out)).observe(out, { childList: true });
}
