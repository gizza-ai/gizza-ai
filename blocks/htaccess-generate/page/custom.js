// htaccess-generate page module: the file on its own, so that copying and saving it never
// includes the notes. The core returns JSON; everything is put on the page as text.

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

let fileUrl = null;
let drawn = null;

export function setup() {
  // It would copy the notes and buttons too. The file has its own button.
  document.getElementById("tool-copy-output")?.remove();
}

function copyButton(text) {
  const button = make("button", "hta-button", "Copy file");
  button.type = "button";
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Select it and copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy file"; }, 1500);
  });
  return button;
}

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".hta-file")) return true;
  drawn = value;
  const { htaccess: text, notes } = JSON.parse(value);
  if (fileUrl) URL.revokeObjectURL(fileUrl);
  fileUrl = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
  const file = make("pre", "hta-file", text);
  file.tabIndex = 0;
  file.setAttribute("role", "region");
  file.setAttribute("aria-label", ".htaccess");
  const save = make("a", "hta-button", "Download htaccess.txt");
  save.href = fileUrl;
  // Browsers and systems change or hide a name that starts with a dot.
  save.download = "htaccess.txt";
  const buttons = make("div", "hta-buttons");
  buttons.append(copyButton(text), save);
  out.replaceChildren(file, buttons);
  if (notes.length) {
    const list = make("ul", "hta-notes");
    list.append(...notes.map((note) => make("li", "", note)));
    out.append(list);
  }
  return true;
}
