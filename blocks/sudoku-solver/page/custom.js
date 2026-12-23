// sudoku-solver page module: a 9x9 grid for typing the puzzle, kept in sync
// with the text field, which stays the real input (deep links, examples and
// Reset work on it). The text is read by the wasm `cells` export, so there is
// no second parser here. The result is the shared driver's plain text.

let inputs = [];
let sync = () => {};

export function setup(ctx) {
  const text = document.getElementById("in-puzzle");
  if (!text) return;

  const grid = document.createElement("div");
  grid.className = "sdk-grid";
  grid.setAttribute("role", "group");
  grid.setAttribute("aria-label", "Sudoku grid");
  inputs = Array.from({ length: 81 }, (_, i) => {
    const el = document.createElement("input");
    el.className = "sdk-cell";
    el.type = "text";
    el.inputMode = "numeric";
    el.autocomplete = "off";
    el.setAttribute("aria-label", `Row ${Math.floor(i / 9) + 1}, column ${(i % 9) + 1}`);
    grid.appendChild(el);
    return el;
  });

  const help = document.createElement("p");
  help.className = "sdk-help";
  help.textContent =
    "Type each row straight through: 1 to 9 for a clue, 0 or space for an empty cell. Arrow keys move, and you can paste a whole puzzle into any cell.";

  const anchor = document.querySelector('label[for="in-puzzle"]') || text;
  anchor.before(grid, help);

  sync = () => {
    let cells = "0".repeat(81);
    let readable = true;
    if (text.value.trim()) {
      try {
        cells = ctx.mod.cells(text.value);
      } catch (e) {
        readable = false;
      }
    }
    inputs.forEach((el, i) => {
      const value = cells[i] === "0" ? "" : cells[i];
      if (el.value !== value) el.value = value;
      // Typing here would replace text that only needs a small correction.
      el.disabled = !readable;
    });
  };

  const publish = () => {
    const cells = inputs.map((el) => el.value || ".").join("");
    text.value = /[1-9]/.test(cells) ? cells.match(/.{9}/g).join("\n") : "";
    text.dispatchEvent(new Event("input", { bubbles: true }));
  };
  const focus = (i) => inputs[Math.max(0, Math.min(80, i))].focus();

  inputs.forEach((el, i) => {
    el.addEventListener("focus", () => el.select());
    el.addEventListener("input", () => {
      const typed = el.value.slice(-1);
      el.value = /[1-9]/.test(typed) ? typed : "";
      publish();
      if (/[0-9. ]/.test(typed)) focus(i + 1);
    });
    el.addEventListener("keydown", (e) => {
      const move = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -9, ArrowDown: 9 }[e.key];
      if (move) {
        e.preventDefault();
        if (i + move >= 0 && i + move < 81) focus(i + move);
      } else if (e.key === "Backspace" && !el.value) {
        e.preventDefault();
        focus(i - 1);
      }
    });
    el.addEventListener("paste", (e) => {
      const pasted = e.clipboardData ? e.clipboardData.getData("text") : "";
      if (pasted.trim().length < 2) return;
      e.preventDefault();
      text.value = pasted;
      text.dispatchEvent(new Event("input", { bubbles: true }));
    });
  });
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult() {
  sync();
  return false;
}

export function renderError() {
  sync();
  return false;
}
