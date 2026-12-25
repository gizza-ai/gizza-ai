// Generic standalone-tool driver. Reads window.GIZZA_TOOL (baked by the page
// generator), loads the tool's wasm-bindgen module, wires inputs to the
// exported function, and renders the result. Shared by every tool page (/tools/<slug>/).

import { queryPrefill } from "./query-prefill.js";
import { svgDataUrl } from "./tool-svg.js";
import { runTool } from "./tool-run.js";
import { createToolNext, setFiles, watchEarlyClicks } from "./tool-next.js";
import { takeHandoff } from "./tool-handoff.js";

const cfg = window.GIZZA_TOOL;
const replayClick = watchEarlyClicks();
const out = document.getElementById(cfg.output.elementId);

// Per-tool escape hatch (cfg.custom → ./custom.js, which the generator copies
// from blocks/<slug>/page/custom.js). Optional exports:
//   setup(ctx)                → one-time setup; return true to TAKE OVER wiring
//   renderResult(value, ctx)  → return true if the result was rendered
//   renderError(message, ctx) → return true if the error was rendered
// Prefer the declarative meta.toml controls (kind incl. slider/color/options/
// default/[[example]]/wide); custom.js is only for layouts/renderers those
// can't express. Do NOT add per-tool slug branches to this file.
let custom = {};
let customCtx = null;

// The last result as text, for "Copy result". Kept separately because the svg
// path leaves #tool-output empty (the <img> is the visible result) while the
// SVG source is still what belongs on the clipboard.
let lastResultText = "";

// Memory, handed-over content and "Send result to…" (tool-next.js); set by
// main() before anything runs.
let next = null;
const announceResult = (result) => next && next.setResult(result);

function showResult(value) {
  out.classList.remove("error");
  if (custom.renderResult && custom.renderResult(value, customCtx)) {
    // The page shows something other than `value` (a file, a table), so there
    // is nothing certain to send on.
    announceResult(null);
    return;
  }
  announceResult({ text: cfg.format === "number" ? formatNumber(value) : String(value) });
  lastResultText = cfg.format === "number" ? formatNumber(value) : String(value);
  if (cfg.format === "svg") {
    showSvgResult(lastResultText);
    return;
  }
  out.textContent = cfg.format === "number" ? formatNumber(value) : String(value);
  syncTextDownload();
}

// format="svg": render the markup as an <img> data URI and offer it as a .svg
// download. Never innerHTML — an SVG loaded as an image cannot execute script.
function showSvgResult(svg) {
  const media = document.getElementById("tool-output-media");
  const dl = document.getElementById("tool-output-download");
  const url = svgDataUrl(svg);
  if (!media || !url) {
    // Empty result, or a page rendered without the media element: fall back to
    // the text pane rather than leaving a blank widget.
    out.textContent = svg;
    return;
  }
  out.textContent = "";
  // A malformed SVG never paints and fires no error text of its own — show the
  // source so the user can see what came back instead of an empty box.
  media.onerror = () => {
    media.hidden = true;
    out.textContent = svg;
  };
  media.src = url;
  media.hidden = false;
  if (dl) {
    dl.href = url;
    dl.download = `${cfg.slug}.svg`;
    dl.hidden = false;
  }
}

function showError(message) {
  // Layout stability: never resize the widget on errors/keystrokes — nothing
  // may jump under the user's cursor. Wide layouts are the tool-widget--wide
  // class (meta.toml `wide = true`), not a JS width override.
  announceResult(null);
  if (custom.renderError && custom.renderError(message, customCtx)) {
    return;
  }
  lastResultText = "";
  // A stale image/download from a PREVIOUS successful result must not linger
  // next to the error text — otherwise it reads as still-current, and its
  // download link no longer matches what's on screen. Format-agnostic
  // (image/video/audio/svg all render through #tool-output-media): every
  // media format hides the same way on error, no format branch here.
  const media = document.getElementById("tool-output-media");
  const dl = document.getElementById("tool-output-download");
  if (media) media.hidden = true;
  if (dl) dl.hidden = true;
  out.classList.add("error");
  out.textContent = message;
  syncTextDownload();
}

// ---- Text-output download (generator renders the anchor for format="text") ----
// Keeps the "Download" link's blob URL in sync with the visible output: hidden
// while there is no result (or an error is showing), else a fresh text/plain
// blob of exactly what's on screen. data-text-download distinguishes it from
// the media download link, which the ffmpeg path manages itself.
let textDownloadUrl = null;
function syncTextDownload() {
  const a = document.querySelector("a[data-text-download]");
  if (!a) return;
  if (textDownloadUrl) {
    URL.revokeObjectURL(textDownloadUrl);
    textDownloadUrl = null;
  }
  const text = out.textContent;
  if (!text || out.classList.contains("error")) {
    a.hidden = true;
    return;
  }
  textDownloadUrl = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
  a.href = textDownloadUrl;
  a.hidden = false;
}


function formatNumber(v) {
  if (!Number.isFinite(v)) return String(v);
  // Trim float noise without forcing decimals on integers — but only when the
  // *1e12 scaling stays finite. For very large magnitudes (|v| > ~1.8e296) the
  // scaling would overflow to Infinity and misreport a valid finite result, so
  // fall back to the unrounded value there.
  const scaled = Math.round(v * 1e12) / 1e12;
  return Number.isFinite(scaled) ? String(scaled) : String(v);
}

// Read a field element as the string the wasm export expects. A checkbox
// yields "true"/"false" (the wasm side parses booleans from strings); a
// <select>/<input>/<textarea> yields its value.
function readField(el) {
  if (!el) return "";
  if (el.type === "checkbox") return el.checked ? "true" : "false";
  return el.value;
}

// Apply a deep-link prefill value to a field element (checkbox vs value-bearing).
function applyField(el, value) {
  if (!el) return;
  if (el.type === "checkbox") {
    el.checked = ["true", "1", "yes", "on"].includes(String(value).toLowerCase());
  } else {
    el.value = value;
  }
}

// ---- Declarative widget behaviors (defaults / example chips / reset / copy) ----
// Driven by window.GIZZA_TOOL, which the generator bakes from page/meta.toml —
// every page gets these with ZERO per-tool JS. Do not add per-tool slug
// branches here; extend the meta/generator instead (or, as a last resort, the
// tool's page/custom.js) — workspace fix-at-root-cause rule.

// Resolve a meta `default` spec: "today"/"now" → the user's local date(-time),
// "local-timezone" → their IANA zone, anything else literal.
function resolveDefault(spec) {
  const pad = (n) => String(n).padStart(2, "0");
  const now = new Date();
  if (spec === "today") {
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
  }
  if (spec === "now") {
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}T${pad(now.getHours())}:${pad(now.getMinutes())}`;
  }
  if (spec === "local-timezone") {
    try {
      return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
    } catch (e) {
      return "UTC";
    }
  }
  return spec;
}

// Apply meta-declared defaults to empty fields. URL-prefilled or already-filled
// fields are left alone unless `force` (the Reset path).
function applyMetaDefaults(force = false) {
  const params = new URLSearchParams(location.search);
  for (const inp of cfg.inputs) {
    if (inp.source !== "field" || !inp.default) continue;
    const el = document.getElementById(inp.elementId);
    if (!el) continue;
    if (!force && (params.has(inp.name) || el.value)) continue;
    applyField(el, resolveDefault(inp.default));
  }
}

// Wire the example chips + Reset + Copy-result chrome the template renders.
// `rerun` recomputes after programmatic input changes (compute for pure tools;
// for ffmpeg tools it is the run fn, a no-op until a file is chosen).
function wireWidgetChrome(rerun) {
  for (const btn of document.querySelectorAll(".tool-example-chip")) {
    btn.addEventListener("click", () => {
      const ex = (cfg.examples || [])[Number(btn.dataset.example)];
      if (!ex) return;
      for (const [name, value] of Object.entries(ex.params || {})) {
        const inp = cfg.inputs.find((i) => i.name === name);
        if (inp) applyField(document.getElementById(inp.elementId), value);
      }
      refreshTagLists();
      refreshSliders();
      refreshColors();
      rerun();
    });
  }

  const reset = document.getElementById("tool-reset");
  if (reset) {
    reset.addEventListener("click", () => {
      for (const inp of cfg.inputs) {
        const el = document.getElementById(inp.elementId);
        if (!el) continue;
        if (inp.source === "file") {
          el.value = "";
          el.dispatchEvent(new Event("tool-file-reset"));
          continue;
        }
        if (inp.source !== "field") continue;
        // defaultValue/defaultChecked restore the server-rendered state (the
        // select's default option, the checkbox default, a number's default).
        if (el.type === "checkbox") {
          el.checked = el.defaultChecked;
        } else if (el.tagName === "SELECT") {
          for (const o of el.options) o.selected = o.defaultSelected;
        } else {
          el.value = el.defaultValue;
        }
      }
      applyMetaDefaults(true);
      refreshTagLists();
      refreshSliders();
      refreshColors();
      const media = document.getElementById("tool-output-media");
      const dl = document.getElementById("tool-output-download");
      const copyImg = document.getElementById("tool-copy-image");
      if (media) media.hidden = true;
      if (dl) dl.hidden = true;
      if (copyImg) copyImg.hidden = true;
      lastResultText = "";
      announceResult(null);
      // A previous run's error/result must not survive Reset (rerun()
      // early-returns without recomputing when e.g. no file is selected).
      out.classList.remove("error");
      out.textContent = "";
      history.replaceState({}, document.title, location.pathname);
      rerun();
    });
  }

  const copy = document.getElementById("tool-copy-output");
  if (copy) {
    copy.addEventListener("click", async () => {
      // lastResultText first: for format="svg" the visible result is the <img>
      // and #tool-output is empty, but the SVG source is what should be copied.
      const text = (lastResultText || out.textContent || "").trim();
      if (!text) return;
      try {
        await navigator.clipboard.writeText(text);
        copy.classList.add("copied");
        const prev = copy.textContent;
        copy.textContent = "Copied!";
        setTimeout(() => {
          copy.classList.remove("copied");
          copy.textContent = prev;
        }, 1500);
      } catch (e) {
        // Clipboard unavailable (e.g. non-secure context) — button is best-effort.
      }
    });
  }

  // Copy the current output IMAGE to the clipboard as PNG. Only image-output
  // Binary image tools render #tool-copy-image (the generator gates it on
  // format="image"); video/audio have no reliable ClipboardItem path. We draw
  // the visible <img> onto an offscreen canvas and write a PNG blob — PNG
  // regardless of the output's real jpg/webp/png, because ClipboardItem image
  // support is reliably PNG-only. Clipboard failures get visible feedback so
  // users know to use Download instead of wondering whether the click worked.
  const copyImage = document.getElementById("tool-copy-image");
  if (copyImage) {
    const defaultLabel = copyImage.textContent;
    const defaultTitle = copyImage.title;
    let feedbackTimer = null;
    const showCopyFeedback = (label, className, title) => {
      if (feedbackTimer) clearTimeout(feedbackTimer);
      copyImage.classList.remove("copied", "copy-failed");
      copyImage.classList.add(className);
      copyImage.textContent = label;
      copyImage.title = title;
      feedbackTimer = setTimeout(() => {
        copyImage.classList.remove("copied", "copy-failed");
        copyImage.textContent = defaultLabel;
        copyImage.title = defaultTitle;
        feedbackTimer = null;
      }, 1800);
    };

    copyImage.addEventListener("click", async () => {
      const img = document.getElementById("tool-output-media");
      const src = String((img && img.src) || "");
      if (!img || img.hidden || !(src.startsWith("data:image/") || src.startsWith("blob:"))) return;
      try {
        if (!(navigator.clipboard && window.ClipboardItem && navigator.clipboard.write)) {
          throw new Error("Image clipboard unavailable");
        }
        if (!img.complete || !img.naturalWidth) await img.decode();
        const canvas = document.createElement("canvas");
        canvas.width = img.naturalWidth;
        canvas.height = img.naturalHeight;
        const ctx = canvas.getContext("2d");
        if (!ctx || !canvas.width || !canvas.height) throw new Error("Image unavailable");
        ctx.drawImage(img, 0, 0);
        const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
        if (!blob) throw new Error("PNG conversion failed");
        await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
        showCopyFeedback("Copied!", "copied", "Image copied to the clipboard");
      } catch (error) {
        showCopyFeedback("Couldn't copy", "copy-failed", "Copy failed. Use Download instead.");
      }
    });
  }
}

// ---- Generic slider mirror (meta kind="slider") ----
// A range input (id "in-<name>-slider", data-for="in-<name>") mirrors the
// canonical number box two-way. Dragging updates the number live WITHOUT
// firing events; releasing dispatches ONE change on the number input — one
// run per drag, the same commit discipline as the waveform selection. Pure
// (non-ffmpeg) tools also recompute live during the drag, which is cheap.

// Where the thumb rests when its number box is empty: the rendered value
// attribute (the schema default) or the numeric midpoint (the range
// element's own no-value default).
function sliderRestValue(slider) {
  if (slider.defaultValue !== "") return slider.defaultValue;
  const min = Number(slider.min);
  const max = Number(slider.max);
  return String(min + (max - min) / 2);
}

// Re-sync every slider from its number box (after programmatic value writes:
// meta defaults, example chips, reset, deep-links).
function refreshSliders() {
  for (const s of document.querySelectorAll(".tool-slider")) {
    const el = document.getElementById(s.dataset.for);
    if (!el) continue;
    s.value = el.value !== "" ? el.value : sliderRestValue(s);
  }
}

// File-in → media-out runtimes: every run reprocesses the whole file, so
// sliders and color swatches commit on release (`change`) rather than
// re-running on every `input` tick of a drag.
function isMediaRuntime(runtime) {
  return runtime === "ffmpeg" || runtime === "wasm-image";
}

function wireSliders() {
  for (const s of document.querySelectorAll(".tool-slider")) {
    const el = document.getElementById(s.dataset.for);
    if (!el) continue;
    s.addEventListener("input", () => {
      el.value = s.value; // live mirror — programmatic writes fire no events
      if (!isMediaRuntime(cfg.runtime)) el.dispatchEvent(new Event("input"));
    });
    s.addEventListener("change", () => {
      el.value = s.value;
      el.dispatchEvent(new Event("change")); // exactly one run per drag-release
    });
    el.addEventListener("input", () => {
      if (el.value !== "") s.value = el.value;
    });
  }
  refreshSliders();
}

// ---- Generic color mirror (meta kind="color") ----
// A native color swatch (id "in-<name>-swatch", data-for="in-<name>") mirrors
// the canonical hex TEXT input two-way. The text stays the source of truth:
// empty (transparent / tool default), alpha hex (#RRGGBBAA) and comma lists
// are all valid there but inexpressible in a native picker. Same commit
// discipline as sliders: picking mirrors live without events; closing the
// picker dispatches ONE change on the text input.

// Normalize #RGB/#RGBA/#RRGGBB/#RRGGBBAA to the #rrggbb form the native
// picker accepts (alpha dropped), or null when not a single hex color.
function expandHex(v) {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(String(v).trim());
  if (!m) return null;
  let h = m[1];
  if (h.length <= 4) h = [...h].map((c) => c + c).join("");
  return "#" + h.slice(0, 6).toLowerCase();
}

// Re-sync every swatch from its text input (after programmatic value writes:
// example chips, reset, deep-links). An empty/non-hex text falls back to the
// rendered value attribute (the schema default) or the element's own black.
function refreshColors() {
  for (const s of document.querySelectorAll(".tool-color-swatch")) {
    const el = document.getElementById(s.dataset.for);
    if (!el) continue;
    s.value = expandHex(el.value) || expandHex(s.defaultValue) || "#000000";
  }
}

function wireColors() {
  for (const s of document.querySelectorAll(".tool-color-swatch")) {
    const el = document.getElementById(s.dataset.for);
    if (!el) continue;
    s.addEventListener("input", () => {
      el.value = s.value; // live mirror — programmatic writes fire no events
      if (!isMediaRuntime(cfg.runtime)) el.dispatchEvent(new Event("input"));
    });
    s.addEventListener("change", () => {
      el.value = s.value;
      el.dispatchEvent(new Event("change")); // exactly one run per pick
    });
    el.addEventListener("input", () => {
      const hex = expandHex(el.value);
      if (hex) s.value = hex;
    });
  }
  refreshColors();
}

// ---- Generic tag-list widget (meta kind="tag-list") ----
// Pills + a search box, backed by the HIDDEN comma-joined input the wasm
// actually reads (so gatherArgs/deep-links/CLI parity need no special-casing).

function tagValues(hidden) {
  return hidden.value.split(",").map((s) => s.trim()).filter(Boolean);
}

function renderTagList(container) {
  const hidden = document.getElementById(container.dataset.input);
  const list = container.querySelector(".tool-tags-list");
  if (!hidden || !list) return;
  list.innerHTML = "";
  const values = tagValues(hidden);
  if (!values.length) {
    const empty = document.createElement("span");
    empty.className = "tool-tags-empty";
    empty.textContent = "Nothing added yet.";
    list.appendChild(empty);
    return;
  }
  for (const v of values) {
    const pill = document.createElement("span");
    pill.className = "tool-tag-pill";
    pill.append(v + " ");
    const del = document.createElement("button");
    del.type = "button";
    del.className = "tool-tag-del";
    del.setAttribute("aria-label", `Remove ${v}`);
    del.innerHTML = "&times;";
    del.addEventListener("click", () => {
      hidden.value = tagValues(hidden).filter((t) => t !== v).join(", ");
      renderTagList(container);
      hidden.dispatchEvent(new Event("change"));
    });
    pill.appendChild(del);
    list.appendChild(pill);
  }
}

// Re-render every tag list from its hidden input (after programmatic value
// changes: meta defaults, example chips, reset, deep-links).
function refreshTagLists() {
  for (const c of document.querySelectorAll(".tool-tags")) renderTagList(c);
}

function wireTagLists() {
  for (const container of document.querySelectorAll(".tool-tags")) {
    const hidden = document.getElementById(container.dataset.input);
    const search = container.querySelector(".tool-tags-search");
    const addBtn = container.querySelector(".tool-tags-add-btn");
    if (!hidden || !search) continue;
    const listId = search.getAttribute("list");
    const allowed = listId
      ? Array.from(document.querySelectorAll(`#${listId} option`)).map((o) => o.value)
      : null;
    const add = () => {
      let v = search.value.trim();
      if (!v) return;
      if (allowed) {
        // Vocabulary-restricted: only known values, canonical casing.
        const match = allowed.find((a) => a.toLowerCase() === v.toLowerCase());
        if (!match) return;
        v = match;
      }
      const values = tagValues(hidden);
      if (!values.includes(v)) {
        values.push(v);
        hidden.value = values.join(", ");
        renderTagList(container);
        hidden.dispatchEvent(new Event("change"));
      }
      search.value = "";
    };
    if (addBtn) addBtn.addEventListener("click", add);
    search.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        add();
      }
    });
    // Picking a datalist entry fires `input` with the complete value — auto-add.
    search.addEventListener("input", () => {
      const v = search.value.trim();
      if (allowed && allowed.some((a) => a.toLowerCase() === v.toLowerCase())) add();
    });
    renderTagList(container);
  }
}

// Model image pages replace the cramped native file control with a large,
// keyboard-accessible drop target. The real <input type="file"> remains over
// the whole surface, so native browse behavior and assistive technology keep
// working; this helper adds drag/drop state and selected-file feedback.
function wireFileDropzones() {
  for (const zone of document.querySelectorAll(".tool-file-dropzone")) {
    const input = document.getElementById(zone.dataset.fileFor || "");
    const title = zone.querySelector(".tool-file-dropzone-title");
    const meta = zone.querySelector(".tool-file-dropzone-meta");
    if (!input || !title || !meta) continue;
    const emptyTitle = title.textContent;
    const emptyMeta = meta.textContent;
    const formatBytes = (bytes) => {
      if (bytes < 1024 * 1024) return Math.max(1, Math.round(bytes / 1024)) + " KB";
      return (bytes / 1024 / 1024).toFixed(1) + " MB";
    };
    const refresh = () => {
      const file = input.files && input.files[0];
      zone.classList.toggle("has-file", Boolean(file));
      title.textContent = file ? file.name : emptyTitle;
      const fileType = file && file.type
        ? file.type.split("/").pop().replace("jpeg", "jpg").toUpperCase()
        : "IMAGE";
      meta.textContent = file
        ? fileType + " · " + formatBytes(file.size) + " · choose another image"
        : emptyMeta;
    };
    input.addEventListener("change", refresh);
    input.addEventListener("tool-file-reset", refresh);
    zone.addEventListener("dragenter", () => zone.classList.add("is-dragover"));
    zone.addEventListener("dragover", (event) => {
      event.preventDefault();
      zone.classList.add("is-dragover");
    });
    zone.addEventListener("dragleave", () => zone.classList.remove("is-dragover"));
    zone.addEventListener("drop", (event) => {
      event.preventDefault();
      zone.classList.remove("is-dragover");
      const file = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
      if (!file) return;
      const transfer = new DataTransfer();
      transfer.items.add(file);
      input.files = transfer.files;
      input.dispatchEvent(new Event("change", { bubbles: true }));
    });
    refresh();
  }
}

// Collect call args in declared order. "field" → input value; "clock" → now (s).
function gatherArgs() {
  return cfg.inputs.map((inp) => {
    if (inp.source === "clock") return Math.floor(Date.now() / 1000);
    return readField(document.getElementById(inp.elementId));
  });
}

// Prompt-only model tools (text-to-image): Generate runs once per click and
// becomes Cancel while the model works; field edits never auto-run.
async function setupPromptModel() {
  const { progressLabel } = await import("./tool-model.js");
  const media = document.getElementById("tool-output-media");
  const dl = document.getElementById("tool-output-download");
  const copyImage = document.getElementById("tool-copy-image");
  const button = document.getElementById("tool-generate");
  const fieldInputs = cfg.inputs.filter((i) => i.source === "field");
  if (!media || !dl || !button || cfg.format !== "image" || !fieldInputs.some((i) => i.name === "prompt")) {
    showError("tool misconfigured: text-to-image needs a prompt field, a Generate button, and image output");
    return;
  }
  const idleLabel = button.textContent;
  let outputUrl = null;
  let controller = null;

  const setRunning = (running) => {
    button.textContent = running ? "Cancel" : idleLabel;
    button.classList.toggle("is-running", running);
  };

  // Abort reason for a generation Reset cleared: Reset has already blanked
  // the output, so the cancellation is not reported.
  const RESET = Symbol("reset");

  async function generate() {
    if (controller) {
      // The worker answers at once while the model downloads, and at the
      // next image token while generating; the catch below restores the UI.
      controller.abort();
      out.textContent = "Cancelling…";
      return;
    }
    controller = new AbortController();
    const { signal } = controller;
    setRunning(true);
    announceResult(null);
    // The previous image must not sit beside a new run's progress (or
    // outlive it if this one fails or is cancelled).
    media.hidden = true;
    dl.hidden = true;
    if (copyImage) copyImage.hidden = true;
    if (outputUrl) URL.revokeObjectURL(outputUrl);
    outputUrl = null;
    out.classList.remove("error");
    out.textContent = "Loading AI model…";
    try {
      const values = Object.fromEntries(
        fieldInputs.map((i) => [i.name, readField(document.getElementById(i.elementId))]),
      );
      const result = await runTool(cfg, null, null, values, {
        signal,
        onProgress: (progress) => {
          if (!signal.aborted) out.textContent = progressLabel(progress);
        },
      });
      if (outputUrl) URL.revokeObjectURL(outputUrl);
      outputUrl = URL.createObjectURL(result.blob);
      media.src = outputUrl;
      media.hidden = false;
      dl.href = outputUrl;
      dl.download = result.outName;
      dl.hidden = false;
      if (copyImage) copyImage.hidden = false;
      announceResult({ file: new File([result.blob], result.outName, { type: result.mime }) });
      out.textContent = `Finished locally with ${result.backend}.`;
    } catch (error) {
      if (error && error.name === "AbortError") {
        out.classList.remove("error");
        out.textContent = signal.reason === RESET ? "" : "Cancelled.";
      } else {
        showError((error && error.message) || "Image generation failed.");
      }
    } finally {
      controller = null;
      setRunning(false);
    }
  }

  for (const field of queryPrefill(cfg.inputs, location.search).fields) {
    applyField(document.getElementById(field.elementId), field.value);
  }
  applyMetaDefaults();
  next.prefill();
  next.watch();
  wireTagLists();
  wireSliders();
  wireColors();
  // Example chips and Reset only fill fields here; Generate is explicit.
  wireWidgetChrome(() => {});
  // Reset also stops an in-flight generation so its image never reappears
  // over the cleared page.
  const reset = document.getElementById("tool-reset");
  if (reset) {
    reset.addEventListener("click", () => {
      if (controller) controller.abort(RESET);
    });
  }
  button.addEventListener("click", generate);
  // Ctrl/Cmd+Enter in the prompt generates, as in a chat box.
  const prompt = document.getElementById(fieldInputs.find((i) => i.name === "prompt").elementId);
  prompt.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      if (!controller) generate();
    }
  });
  replayClick();
}

async function main() {
  next = createToolNext({ cfg, incoming: await takeHandoff(), applyField, resolveDefault, replayClick });
  next.mount();
  wireFileDropzones();
  if (cfg.runtime === "model" && cfg.model && cfg.model.task === "text-to-image") {
    await setupPromptModel();
    return;
  }

  if (cfg.runtime === "model") {
    const { progressLabel } = await import("./tool-model.js");
    const media = document.getElementById("tool-output-media");
    const dl = document.getElementById("tool-output-download");
    const copyImage = document.getElementById("tool-copy-image");
    const fileMeta = cfg.inputs.find((i) => i.source === "file");
    const fileInput = fileMeta ? document.getElementById(fileMeta.elementId) : null;
    const fieldInputs = cfg.inputs.filter((i) => i.source === "field");
    if (!cfg.model || !media || !dl || !fileInput || cfg.format !== "image") {
      showError("tool misconfigured: model runtime needs a model, one file input, and image output");
      return;
    }

    // Each run owns an AbortController; starting a new run (including the
    // no-file run Reset triggers) aborts the previous one, so a superseded run
    // never starts inference (runTool checks the signal after validation) and
    // never touches the DOM. An aborted run's rejection is ignored.
    let runController = null;
    let outputUrl = null;
    const clearOutputUrl = () => {
      if (outputUrl) URL.revokeObjectURL(outputUrl);
      outputUrl = null;
    };

    async function run() {
      if (runController) runController.abort();
      const controller = new AbortController();
      runController = controller;
      const { signal } = controller;
      const file = fileInput.files && fileInput.files[0];
      clearOutputUrl();
      announceResult(null);
      if (!file) return;
      media.hidden = true;
      dl.hidden = true;
      if (copyImage) copyImage.hidden = true;
      out.classList.remove("error");
      out.textContent = "Checking image…";
      try {
        const values = Object.fromEntries(fieldInputs.map((input) => {
          const el = document.getElementById(input.elementId);
          return [input.name, el ? readField(el) : ""];
        }));
        const result = await runTool(cfg, null, file, values, {
          signal,
          onProgress: (progress) => {
            if (!signal.aborted) out.textContent = progressLabel(progress);
          },
        });
        if (signal.aborted) return;
        outputUrl = URL.createObjectURL(result.blob);
        out.textContent = `Finished locally with ${result.backend}.`;
        media.src = outputUrl;
        media.hidden = false;
        dl.href = outputUrl;
        dl.download = result.outName;
        dl.hidden = false;
        if (copyImage) copyImage.hidden = false;
        announceResult({ file: new File([result.blob], result.outName, { type: result.mime }) });
      } catch (error) {
        if (signal.aborted) return; // superseded (AbortError) — the newer run owns the DOM
        const message = typeof error === "string" ? error : error && error.message;
        showError(message || "AI inference failed.");
      }
    }

    applyMetaDefaults();
    wireTagLists();
    wireSliders();
    wireColors();
    wireWidgetChrome(run);
    fileInput.addEventListener("change", run);
    for (const input of fieldInputs) {
      const el = document.getElementById(input.elementId);
      if (el) {
        el.addEventListener("input", run);
        el.addEventListener("change", run);
      }
    }
    document.addEventListener("paste", (event) => {
      const files = Array.from((event.clipboardData && event.clipboardData.files) || []);
      const image = files.find((file) => String(file.type || "").startsWith("image/"));
      if (!image) return;
      event.preventDefault();
      const transfer = new DataTransfer();
      transfer.items.add(image);
      fileInput.files = transfer.files;
      fileInput.dispatchEvent(new Event("change"));
    });

    const { fields: qpFields, url: qpUrl } = queryPrefill(cfg.inputs, location.search);
    for (const field of qpFields) applyField(document.getElementById(field.elementId), field.value);
    next.prefill();
    next.watch();
    refreshSliders();
    refreshColors();
    await next.deliver();
    if (qpUrl) {
      try {
        out.textContent = "Fetching image…";
        const response = await fetch(qpUrl);
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        const blob = await response.blob();
        const name = (qpUrl.split("/").pop() || "input").split("?")[0] || "input";
        const transfer = new DataTransfer();
        transfer.items.add(new File([blob], name, { type: blob.type }));
        fileInput.files = transfer.files;
        fileInput.dispatchEvent(new Event("change"));
      } catch (error) {
        showError("Couldn't fetch that image. Download it and choose the file instead.");
      }
    }
    return;
  }

  // wasm-image tools run their module inside wasm-image-worker.js; every
  // other runtime calls it on the page.
  let mod = null;
  if (cfg.runtime !== "wasm-image") {
    try {
      mod = await import(new URL(cfg.module, document.baseURI).href);
      await mod.default(); // wasm-pack --target web init
    } catch (e) {
      showError("Failed to load tool.");
      return;
    }
  }
  if (cfg.custom) {
    try {
      custom = await import(new URL("./custom.js", document.baseURI).href);
    } catch (e) {
      custom = {}; // a broken custom module must not take the whole page down
    }
  }
  customCtx = {
    cfg,
    mod,
    out,
    helpers: {
      applyField,
      readField,
      gatherArgs,
      showResult,
      showError,
      resolveDefault,
      applyMetaDefaults,
      refreshTagLists,
      formatNumber,
    },
  };
  // File in → media out: ffmpeg tools (argv planned by the web module, run by
  // ffmpeg.wasm) and wasm-image tools (bytes → bytes in a worker) share this UI.
  if (isMediaRuntime(cfg.runtime)) {
    const execBytes =
      cfg.runtime === "ffmpeg" ? (await import("./ffmpeg.js")).ffmpegExecBytes : undefined;
    const media = document.getElementById("tool-output-media");
    const dl = document.getElementById("tool-output-download");
    // Image-output pages only (the generator gates #tool-copy-image on
    // format="image"); null for video/audio, where it stays absent.
    const copyImage = document.getElementById("tool-copy-image");
    if (!media || !dl) {
      // ffmpeg runtime requires a media output (format "image"/"video"/"audio");
      // a misconfigured tool (e.g. runtime=ffmpeg + format=text) has no place to
      // render the result. Fail loudly instead of throwing on a null element.
      showError("tool misconfigured: ffmpeg runtime needs an image/video/audio output");
      return;
    }
    const fileMeta = cfg.inputs.find((i) => i.source === "file");
    const fileInput = fileMeta ? document.getElementById("in-" + fileMeta.name) : null;
    const fieldInputs = cfg.inputs.filter((i) => i.source === "field");

    // ---- Shared audio waveform (tool-audio.js) ----------------------------
    // Auto-enabled for audio-input tools (accept="audio/*") unless meta says
    // `waveform = false`. Declarative binding (cfg.waveform = {start,end})
    // two-way syncs the selection with those fields; commit runs ffmpeg once.
    // Enhancement only: every failure path leaves the normal flow working.
    let inputWf = null;
    let outputWf = null;
    const wfBinding =
      cfg.waveform && typeof cfg.waveform === "object" ? cfg.waveform : null;
    const wantWaveform =
      cfg.waveform !== false &&
      fileInput &&
      ((fileMeta && fileMeta.accept) || "").startsWith("audio/");

    async function wireWaveforms() {
      if (!wantWaveform) return;
      try {
        const { createWaveform } = await import("./tool-audio.js");
        const startEl = wfBinding ? document.getElementById("in-" + wfBinding.start) : null;
        const endEl = wfBinding ? document.getElementById("in-" + wfBinding.end) : null;
        // Round a dragged [s, e] outward to 0.1 s field granularity, keeping
        // end at least one step above start.
        const roundBounds = (s, e) => {
          const fs = Math.max(0, Math.floor(s * 10) / 10);
          const fe = Math.max(Math.ceil(e * 10) / 10, fs + 0.1);
          return [fs.toFixed(1), fe.toFixed(1)];
        };
        const selection =
          startEl && endEl
            ? {
                // Raw field values; interpretation (0/empty/invalid end =
                // unbounded) is normalizeSel's job in tool-audio.js.
                getBounds: () => ({
                  start: parseFloat(startEl.value) || 0,
                  end: endEl.value === "" ? null : parseFloat(endEl.value),
                }),
                // Field mirror rounds OUTWARD to the fields' 0.1 s granularity
                // and keeps end a step above start, so a micro-drag can never
                // commit start==end (or 0/0, the whole-file sentinel).
                onDrag: (s, e) => {
                  // live mirror — programmatic writes fire no events
                  const [fs, fe] = roundBounds(s, e);
                  startEl.value = fs;
                  endEl.value = fe;
                },
                onCommit: (s, e) => {
                  const [fs, fe] = roundBounds(s, e);
                  startEl.value = fs;
                  endEl.value = fe;
                  // exactly one change event → exactly one ffmpeg run
                  endEl.dispatchEvent(new Event("change"));
                },
              }
            : null;
        const inWrap = document.createElement("div");
        inWrap.hidden = true;
        fileInput.after(inWrap);
        inputWf = createWaveform(inWrap, { selection });
        if (selection) {
          for (const el of [startEl, endEl]) {
            el.addEventListener("input", () => {
              const b = selection.getBounds();
              inputWf.setSelection(b.start, b.end);
            });
          }
        }
        const outWrap = document.createElement("div");
        outWrap.hidden = true;
        media.before(outWrap);
        outputWf = createWaveform(outWrap, { interactive: false });

        fileInput.addEventListener("change", () => {
          const f = fileInput.files && fileInput.files[0];
          if (f) inputWf.load(f);
          else inputWf.clear();
        });
        const reset = document.getElementById("tool-reset");
        if (reset) {
          reset.addEventListener("click", () => {
            inputWf.clear();
            outputWf.clear();
          });
        }
      } catch (e) {
        inputWf = null;
        outputWf = null; // component failed to load — tool works as before
      }
    }

    // Overlapping runs race: ffmpeg run times vary, so a stale slow run can
    // resolve after a newer one and overwrite its media.src and output
    // waveform — or repaint output that Reset just cleared. Every run() call
    // takes a ticket (including the no-file early return, so Reset's rerun
    // invalidates an in-flight run); only the newest ticket may touch the DOM.
    let runSeq = 0;
    // The current result's object URL — revoked when a run starts with no
    // file (Reset/clear), when a run fails, or when a newer result replaces
    // it, so repeated runs don't pin old outputs.
    let outputUrl = null;
    const clearOutputUrl = () => {
      if (outputUrl) URL.revokeObjectURL(outputUrl);
      outputUrl = null;
    };
    // Cancels the previous run's queued wasm-image job (its AbortError is
    // dropped below like any superseded result).
    let runAbort = null;

    // Several files at once, on tools whose page has no wiring of its own.
    let batch = null;
    if (fileInput && !cfg.custom) {
      const { createBatch } = await import("./tool-batch.js");
      batch = createBatch({
        slug: cfg.slug,
        runOne: (file) => runTool(cfg, mod, file, fieldValues(), { execBytes }),
      });
      fileInput.multiple = true;
      out.after(batch.root);
      fileInput.addEventListener("change", () => batch.setFiles([...fileInput.files]));
    }
    const fieldValues = () =>
      Object.fromEntries(
        fieldInputs.map((i) => [i.name, readField(document.getElementById(i.elementId))]),
      );

    async function run() {
      const seq = ++runSeq;
      if (runAbort) runAbort.abort();
      runAbort = new AbortController();
      announceResult(null);
      if (batch && fileInput.files.length > 1) {
        // Each file takes a while, so a batch starts from its own button.
        clearOutputUrl();
        media.hidden = true;
        dl.hidden = true;
        if (copyImage) copyImage.hidden = true;
        if (outputWf) outputWf.clear();
        out.classList.remove("error");
        out.textContent = "";
        batch.settingsChanged();
        return;
      }
      if (batch) batch.setFiles([]);
      const file = fileInput && fileInput.files && fileInput.files[0];
      if (!file) {
        clearOutputUrl();
        return;
      }
      out.textContent = "Processing…";
      out.classList.remove("error");
      media.hidden = true;
      dl.hidden = true;
      if (copyImage) copyImage.hidden = true;
      if (outputWf) outputWf.clear();
      const values = fieldValues();
      let r;
      try {
        r = await runTool(cfg, mod, file, values, { execBytes, signal: runAbort.signal });
      } catch (e) {
        if (seq !== runSeq) return;
        clearOutputUrl();
        showError((typeof e === "string" ? e : e && e.message) || "Processing failed.");
        return;
      }
      if (seq !== runSeq) return; // superseded while ffmpeg ran — drop the result
      out.textContent = "";
      clearOutputUrl();
      outputUrl = URL.createObjectURL(r.blob);
      media.src = outputUrl;
      media.hidden = false;
      dl.href = outputUrl;
      dl.download = r.outName;
      dl.hidden = false;
      announceResult({ file: new File([r.blob], r.outName, { type: r.mime }) });
      // Reveal "Copy image" only for image results — guard on the MIME so a
      // misconfigured non-image never exposes it (video/audio never render
      // the button at all).
      if (copyImage) copyImage.hidden = !r.mime.startsWith("image/");
      // Visual result: decode the output into the read-only waveform. The
      // native <audio controls> stays visible (accessible transport +
      // decode-failure fallback); the waveform adds the before/after view.
      if (outputWf && r.mime.startsWith("audio/")) {
        try {
          await outputWf.load(r.blob);
        } catch (e) {
          if (seq === runSeq) outputWf.clear(); // fallback: native player alone, as today
        }
      }
    }

    // Deep-link: prefill scalar fields; if ?url= is present, fetch the remote
    // media into the file input and auto-run. Param names == input names.
    const { fields: qpFields, url: qpUrl } = queryPrefill(cfg.inputs, location.search);
    for (const f of qpFields) {
      applyField(document.getElementById(f.elementId), f.value);
    }
    applyMetaDefaults();
    next.prefill();
    next.watch();
    wireTagLists();
    wireSliders();
    wireColors();
    wireWidgetChrome(run);
    if (custom.setup && custom.setup({ ...customCtx, run, fileInput, fieldInputs }) === true) {
      await next.deliver(run);
      return; // custom module owns all wiring for this tool
    }
    await wireWaveforms();
    async function loadUrlIntoFile(url) {
      try {
        const resp = await fetch(url);
        if (!resp.ok) throw new Error("HTTP " + resp.status);
        const blob = await resp.blob();
        const name = (url.split("/").pop() || "input").split("?")[0] || "input";
        const dt = new DataTransfer();
        dt.items.add(new File([blob], name, { type: blob.type }));
        fileInput.files = dt.files;
        return true;
      } catch (e) {
        showError(
          "Couldn't fetch " + url + " — the host may block cross-origin access. " +
            "Download it and choose the file instead."
        );
        return false;
      }
    }

    if (fileInput) {
      fileInput.addEventListener("change", run);
      // Paste-to-upload: Ctrl/Cmd+V a copied media file anywhere on the page
      // selects it and runs. Only a pasted FILE matching the input's accept
      // class is claimed — pasting text (e.g. a hex color into a field) keeps
      // the browser default.
      document.addEventListener("paste", (e) => {
        const files = Array.from((e.clipboardData && e.clipboardData.files) || []);
        const kind = (((fileMeta && fileMeta.accept) || "").split("/")[0] || "");
        const matches = files.filter((f) => !kind || (f.type || "").startsWith(kind + "/"));
        if (!matches.length) return;
        e.preventDefault();
        setFiles(fileInput, matches);
      });
    }
    for (const i of fieldInputs) {
      const el = document.getElementById(i.elementId);
      if (el) {
        el.addEventListener("input", run);
        el.addEventListener("change", run); // <select>/checkbox fire change, not input
      }
    }
    await next.deliver(run);
    if (qpUrl && fileInput) {
      loadUrlIntoFile(qpUrl).then((ok) => {
        if (ok) fileInput.dispatchEvent(new Event("change"));
      });
    }
    return;
  }

  const fn = mod[cfg.export];

  function compute() {
    try {
      const result = fn(...gatherArgs());
      showResult(result);
    } catch (e) {
      const msg = typeof e === "string" ? e : e && e.message ? e.message : "error";
      // Don't shout at the user for an empty field.
      const hasField = cfg.inputs.some((i) => i.source === "field");
      const empty = hasField && gatherArgs().every((a) => a === "" || a == null);
      if (empty) {
        announceResult(null);
        out.classList.remove("error");
        out.textContent = "";
        lastResultText = "";
        syncTextDownload();
      } else {
        showError(msg);
      }
    }
  }

  // Deep-link: prefill fields from the URL query, then the initial compute()
  // below auto-runs with those values. Param names == input names.
  for (const f of queryPrefill(cfg.inputs, location.search).fields) {
    applyField(document.getElementById(f.elementId), f.value);
  }
  applyMetaDefaults();
  next.prefill();
  next.watch();
  wireTagLists();
  wireSliders();
  wireColors();
  wireWidgetChrome(compute);
  if (custom.setup && custom.setup({ ...customCtx, compute }) === true) {
    await next.deliver(compute);
    return; // custom module owns all wiring for this tool
  }

  // Wire field inputs to live recompute.
  for (const inp of cfg.inputs) {
    if (inp.source === "field") {
      const el = document.getElementById(inp.elementId);
      if (el) {
        el.addEventListener("input", compute);
        el.addEventListener("change", compute); // <select>/checkbox fire change, not input
      }
    }
  }

  if (cfg.live) {
    compute();
    setInterval(compute, cfg.intervalMs || 1000);
  } else {
    compute(); // initial (e.g. prefilled / empty state)
  }
  await next.deliver(compute);
}

main();
