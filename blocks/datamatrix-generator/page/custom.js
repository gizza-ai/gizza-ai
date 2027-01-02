// run() returns the file name, a data URL of the image and the report, each from a new
// line. Show the image (as <img>, so an SVG cannot run scripts) with the report below it.
const byId = (id) => document.getElementById(id);

function showImage(url, name) {
  const img = byId("tool-output-media");
  const link = byId("tool-output-download");
  img.hidden = link.hidden = !url;
  if (!url) return;
  img.src = url;
  link.href = url;
  link.download = name;
  link.textContent = name.endsWith(".png") ? "Download PNG" : "Download SVG";
}

export function renderResult(value, { out }) {
  const [name, url, ...report] = String(value || "").split("\n");
  showImage(url, name);
  out.textContent = report.join("\n");
  return true;
}

export function renderError(message, { out }) {
  showImage("");
  out.classList.add("error");
  out.textContent = message;
  return true;
}
