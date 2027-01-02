// plate-calculator page module: draws one side of the bar for every "Each side:" line of the
// result. The text stays as it is, so that Copy and Download keep working.
const COLORS = {
  kg: { 25: "red", 20: "blue", 15: "yellow", 10: "green", 5: "white", 2.5: "red", 2: "blue", 1.5: "yellow", 1: "green", 0.5: "white" },
  lb: { 55: "red", 45: "blue", 35: "yellow", 25: "green", 10: "white" },
};
const MOST_PLATES = 8;

function bar(line, caption) {
  const found = /^Each side: ([\d. +]+) (kg|lb)$/.exec(line);
  const plates = found ? found[1].split(" + ") : [];
  if (!plates.length || plates.length > MOST_PLATES) return null;
  const unit = found[2];
  const figure = document.createElement("div");
  figure.className = "plates-bar";
  const title = document.createElement("span");
  title.className = "plates-caption";
  title.textContent = `One side for ${caption}`;
  const sleeve = document.createElement("div");
  sleeve.className = "plates-sleeve";
  for (const text of plates) {
    const plate = document.createElement("span");
    plate.className = `plates-plate plates-${COLORS[unit][Number(text)] || "grey"}`;
    const kg = Number(text) * (unit === "kg" ? 1 : 0.4536);
    plate.style.height = `${Math.round(36 + 64 * Math.min(1, Math.sqrt(kg / 20)))}px`;
    plate.textContent = text;
    sleeve.append(plate);
  }
  figure.append(title, sleeve);
  return figure;
}

export function setup({ out }) {
  const box = document.createElement("div");
  box.id = "plates-drawing";
  // The text says the same.
  box.setAttribute("aria-hidden", "true");
  out.before(box);
  new MutationObserver(() => {
    const lines = out.classList.contains("error") ? [] : out.textContent.split("\n");
    const bars = lines.flatMap((line, i) => {
      if (!line.startsWith("Each side: ")) return [];
      // "Total: 100 kg (..." is behind it, "Nearest below: 100 kg (..." in front.
      const total = [lines[i + 1], lines[i - 1]].map((l) => /^(?:Total|Nearest below|Nearest above): ([\d.]+ (?:kg|lb))/.exec(l || "")).find(Boolean);
      return bar(line, total ? total[1] : "this weight") || [];
    });
    box.replaceChildren(...bars);
  }).observe(out, { childList: true, characterData: true, subtree: true, attributes: true, attributeFilter: ["class"] });
  return false;
}
