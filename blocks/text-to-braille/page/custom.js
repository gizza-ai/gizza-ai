// text-to-braille page module: notes and the meaning of the extra signs, below the result.
// The result itself is the shared driver's, so that Copy and Download contain only the braille.

const FIELDS = ["text", "format", "capitals", "cells_per_line"];
let mod;
let details;

function value(name) {
  const el = document.getElementById(`in-${name}`);
  return el.type === "checkbox" ? String(el.checked) : el.value;
}

export function setup(ctx) {
  mod = ctx.mod;
  details = Object.assign(document.createElement("div"), { className: "braille-details", hidden: true });
  details.setAttribute("aria-live", "polite");
  ctx.out.after(details);
}

function list(title, items) {
  if (!items.length) return [];
  const ul = document.createElement("ul");
  ul.append(...items.map((text) => Object.assign(document.createElement("li"), { textContent: text })));
  return [Object.assign(document.createElement("p"), { textContent: title }), ul];
}

// Every recompute ends in one of these two; false keeps the shared rendering.
export function renderResult(text, { out }) {
  out.classList.toggle("braille-ascii", value("format") !== "unicode");
  details.hidden = !text;
  if (text) {
    const [notes, signs] = JSON.parse(mod.details(...FIELDS.map(value)));
    details.replaceChildren(...list("Notes", notes), ...list("Signs that are not in your text", signs));
  }
  return false;
}

export function renderError() {
  details.hidden = true;
  return false;
}
