// cidr-merge page module: the list on its own, so that copying and saving it never includes
// the remarks. The core returns JSON; everything is put on the page as text.

function make(tag, className, text) {
  const el = document.createElement(tag);
  el.className = className;
  if (text) el.textContent = text;
  return el;
}

let fileUrl = null;
let drawn = null;

export function setup() {
  // It would copy the remarks and buttons too. The list has its own button.
  document.getElementById("tool-copy-output")?.remove();
}

function copyButton(text) {
  const button = make("button", "cm-button", "Copy list");
  button.type = "button";
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy list"; }, 1500);
  });
  return button;
}

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".cm-summary")) return true;
  drawn = value;
  const { summary, list, details } = JSON.parse(value);
  if (fileUrl) URL.revokeObjectURL(fileUrl);
  fileUrl = null;
  const parts = [make("p", "cm-summary", summary)];
  if (list) {
    fileUrl = URL.createObjectURL(new Blob([list + "\n"], { type: "text/plain" }));
    const box = make("pre", "cm-list", list);
    box.tabIndex = 0;
    box.setAttribute("role", "region");
    box.setAttribute("aria-label", "Merged list");
    const save = make("a", "cm-button", "Download list");
    save.href = fileUrl;
    save.download = "cidr-merge.txt";
    const buttons = make("div", "cm-buttons");
    buttons.append(copyButton(list), save);
    parts.push(box, buttons);
  }
  if (details) parts.push(make("div", "cm-details", details));
  out.replaceChildren(...parts);
  return true;
}
