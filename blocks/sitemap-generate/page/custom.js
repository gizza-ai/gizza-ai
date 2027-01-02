// sitemap-generate page module: shows one file at a time, with copy, download and a ZIP of
// all files, and takes long lists and files. The core returns JSON; everything is put on the
// page as text.

// A long file would make the page slow. Copy and download always take all of it.
const PREVIEW = 50_000;

// Browsers need seconds to minutes to lay out a text field with tens of thousands of lines.
// Longer lists are kept beside the field, which then shows only their beginning.
const LONG_LIST = 3000;
const SHOWN_LINES = 100;
// The limit of the core, checked before a file is read.
const MAX_BYTES = 5_000_000;

let drawn = null;
let urls = [];

function make(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text) el.textContent = text;
  return el;
}

const number = (n) => n.toLocaleString("en-US");
const amount = (n, one, many) => `${number(n)} ${n === 1 ? one : many}`;

export function setup() {
  // It would copy the notes and buttons too. The file has its own button.
  document.getElementById("tool-copy-output")?.remove();
  const field = document.getElementById("in-url_list");
  if (field) acceptLongLists(field);
}

function countLines(text) {
  let lines = 1;
  for (let at = text.indexOf("\n"); at >= 0; at = text.indexOf("\n", at + 1)) lines++;
  return lines;
}

function acceptLongLists(field) {
  const native = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value");
  let held = null;

  const status = make("p", "smap-status");
  status.setAttribute("role", "status");
  const remove = make("button", "smap-button", "Remove list");
  remove.type = "button";
  remove.hidden = true;
  const chooser = make("input");
  chooser.type = "file";
  chooser.accept = ".txt,.csv,.tsv,text/plain,text/csv";
  chooser.hidden = true;
  chooser.id = "smap-chooser";
  const open = make("button", "smap-button", "Open a text or CSV file");
  open.type = "button";
  const row = make("div", "smap-buttons smap-list-buttons");
  row.append(open, remove, chooser);
  field.after(row, status);

  // The shared page code reads and writes field.value, so it always gets the whole list.
  Object.defineProperty(field, "value", {
    configurable: true,
    get: () => held ?? native.get.call(field),
    set(value) {
      const text = String(value);
      const lines = countLines(text);
      const long = lines > LONG_LIST;
      held = long ? text : null;
      native.set.call(field, long ? `${text.split("\n", SHOWN_LINES).join("\n")}\n…` : text);
      field.readOnly = long;
      remove.hidden = !long;
      status.textContent = long ? `${number(lines)} lines loaded and used. Only the first ${SHOWN_LINES} are shown, and the list cannot be edited here.` : "";
    },
  });

  const load = (text) => {
    field.value = text;
    field.dispatchEvent(new Event("input", { bubbles: true }));
  };
  field.addEventListener("paste", (event) => {
    const pasted = event.clipboardData?.getData("text/plain").replaceAll("\r\n", "\n");
    if (!pasted || held !== null) return;
    const all = field.value.slice(0, field.selectionStart) + pasted + field.value.slice(field.selectionEnd);
    if (countLines(all) <= LONG_LIST) return;
    event.preventDefault();
    load(all);
  });
  remove.addEventListener("click", () => {
    load("");
    field.focus();
  });
  open.addEventListener("click", () => chooser.click());
  chooser.addEventListener("change", async () => {
    const file = chooser.files[0];
    if (!file) return;
    if (file.size > MAX_BYTES) {
      status.textContent = `${file.name} is too large: at most ${number(MAX_BYTES)} bytes. Split the list and make one sitemap per part.`;
    } else {
      const bytes = new Uint8Array(await file.arrayBuffer());
      // Excel's "Unicode text" is UTF-16 with a byte order mark.
      const wide = bytes[0] === 0xff && bytes[1] === 0xfe;
      try {
        load(new TextDecoder(wide ? "utf-16le" : "utf-8", { fatal: true }).decode(bytes).replaceAll("\r\n", "\n"));
      } catch {
        status.textContent = `${file.name} is not UTF-8 text. Save it again as "CSV UTF-8" or as plain text in UTF-8.`;
      }
    }
    chooser.value = "";
  });
}

function crc32(bytes) {
  let crc = -1;
  for (const b of bytes) {
    crc ^= b;
    for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
  }
  return ~crc >>> 0;
}

/** An uncompressed ZIP (PKWARE APPNOTE 4.3): local headers with data, directory, end. */
function zip(files) {
  const encoder = new TextEncoder();
  const now = new Date();
  const time = (now.getHours() << 11) | (now.getMinutes() << 5) | (now.getSeconds() >> 1);
  const date = ((now.getFullYear() - 1980) << 9) | ((now.getMonth() + 1) << 5) | now.getDate();
  const record = (...fields) => {
    const view = new DataView(new ArrayBuffer(fields.reduce((sum, [size]) => sum + size, 0)));
    let at = 0;
    for (const [size, value] of fields) {
      if (size === 2) view.setUint16(at, value, true);
      else view.setUint32(at, value, true);
      at += size;
    }
    return new Uint8Array(view.buffer);
  };
  const body = [];
  const directory = [];
  let offset = 0;
  for (const file of files) {
    const name = encoder.encode(file.name);
    const data = encoder.encode(file.xml);
    const common = [[2, 20], [2, 0], [2, 0], [2, time], [2, date], [4, crc32(data)], [4, data.length], [4, data.length], [2, name.length], [2, 0]];
    const local = record([4, 0x04034b50], ...common);
    body.push(local, name, data);
    directory.push(record([4, 0x02014b50], [2, 20], ...common, [2, 0], [2, 0], [2, 0], [4, 0], [4, offset]), name);
    offset += local.length + name.length + data.length;
  }
  const size = directory.reduce((sum, part) => sum + part.length, 0);
  const end = record([4, 0x06054b50], [2, 0], [2, 0], [2, files.length], [2, files.length], [4, size], [4, offset], [2, 0]);
  return new Blob([...body, ...directory, end], { type: "application/zip" });
}

function download(label, name, blob) {
  const link = make("a", "smap-button", label);
  const url = URL.createObjectURL(blob);
  urls.push(url);
  link.href = url;
  link.download = name;
  return link;
}

function copyButton(text) {
  const button = make("button", "smap-button", "Copy file");
  button.type = "button";
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      done = "Could not copy";
    }
    button.textContent = done;
    setTimeout(() => { button.textContent = "Copy file"; }, 1500);
  });
  return button;
}

function preview(file) {
  const box = make("div");
  // The end of a line, so that no tag and no surrogate pair is cut.
  const end = file.xml.length > PREVIEW ? file.xml.lastIndexOf("\n", PREVIEW) + 1 : file.xml.length;
  const text = make("pre", "smap-file", file.xml.slice(0, end));
  text.tabIndex = 0;
  text.setAttribute("role", "region");
  text.setAttribute("aria-label", file.name);
  box.append(text);
  if (end < file.xml.length) box.append(make("p", "smap-cut", "Only the beginning is shown here. Copy and download give the whole file."));
  const buttons = make("div", "smap-buttons");
  buttons.append(copyButton(file.xml), download(`Download ${file.name}`, file.name, new Blob([file.xml], { type: "application/xml" })));
  box.append(buttons);
  return box;
}

const describe = (file) => `${file.name}: ${file.kind === "index" ? `index of ${amount(file.entries, "sitemap", "sitemaps")}` : amount(file.entries, "address", "addresses")}`;

export function renderResult(value, { out }) {
  if (!value) return false;
  // Clicking a button leaves the last field, which runs the tool again. Drawing the same
  // result anew would replace the button under the pointer and lose the click.
  if (value === drawn && out.querySelector(".smap-file")) return true;
  drawn = value;
  urls.forEach((url) => URL.revokeObjectURL(url));
  urls = [];
  const { files, notes } = JSON.parse(value);
  let shown = preview(files[0]);
  const parts = [];
  if (files.length === 1) {
    parts.push(make("p", "smap-summary", `${describe(files[0])}, ${amount(files[0].bytes, "byte", "bytes")}`), shown);
  } else {
    const pick = make("select", "smap-pick");
    pick.setAttribute("aria-label", "File to show");
    pick.append(...files.map((file) => make("option", "", describe(file))));
    pick.addEventListener("change", () => {
      const next = preview(files[pick.selectedIndex]);
      shown.replaceWith(next);
      shown = next;
    });
    // Built on the first click: it takes a moment for a long list.
    const all = make("button", "smap-button", `Download all ${files.length} files (ZIP)`);
    all.type = "button";
    all.addEventListener("click", () => {
      const link = download("", "sitemaps.zip", zip(files));
      link.click();
    });
    const row = make("div", "smap-buttons");
    row.append(all);
    parts.push(pick, shown, row);
  }
  out.replaceChildren(...parts);
  if (notes.length) {
    const list = make("ul", "smap-notes");
    list.append(...notes.map((note) => make("li", "", note)));
    out.append(list);
  }
  return true;
}
