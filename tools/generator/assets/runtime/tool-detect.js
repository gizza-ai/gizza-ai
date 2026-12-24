// tool-detect.js — recognise what was pasted or dropped, and say which tools
// take it. Pure and synchronous, on the device; importable under node:test.

const result = (label, tools) => ({ label, tools });

function isJson(s) {
  try {
    const v = JSON.parse(s);
    return v !== null && typeof v === 'object';
  } catch {
    return false;
  }
}

const b64url = (s) => {
  try {
    return atob(s.replace(/-/g, '+').replace(/_/g, '/'));
  } catch {
    return '';
  }
};

const CRON = /^(@(yearly|annually|monthly|weekly|daily|hourly)|[\d*/,\-]+(\s+[\d*/,\-?LW#A-Za-z]+){4})$/;
const COLOR = /^(#([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})|(rgb|hsl)a?\([^)]{3,60}\))$/i;

/** Columns if every line splits into the same number (≥2) of cells. */
function delimited(lines) {
  if (lines.length < 2) return false;
  for (const d of [',', '\t', ';', '|']) {
    const count = (l) => l.replace(/"([^"]|"")*"/g, '').split(d).length;
    const n = count(lines[0]);
    if (n > 1 && lines.slice(0, 20).every((l) => count(l) === n)) return true;
  }
  return false;
}

/** `{label, tools: [slug…]}` for recognised text, else null. */
export function detectText(raw) {
  const s = String(raw || '').trim();
  if (!s || s.length > 5_000_000) return null;
  const oneLine = !/\n/.test(s);

  const jwt = /^(?:Bearer\s+)?([\w-]+)\.([\w-]+)\.([\w-]*)$/.exec(s);
  if (jwt && isJson(b64url(jwt[1]))) return result('a JWT', ['jwt-decode', 'jwt-verify', 'jwt-weakness-checker']);

  if (/^[[{]/.test(s)) {
    if (isJson(s)) return result('JSON', ['json-beautify', 'json-yaml-convert', 'json-to-typescript', 'csv-json-convert']);
    const lines = s.split(/\n+/).filter((l) => l.trim());
    if (lines.length > 1 && lines.slice(0, 20).every((l) => isJson(l))) {
      return result('JSON lines', ['ndjson-viewer', 'jsonl-stats']);
    }
    if (/["':]/.test(s) && /[\]}]\s*$/.test(s)) return result('JSON with mistakes', ['json-repair', 'json-error-locator']);
  }
  if (oneLine) {
    if (/^\d{10}$|^\d{13}$/.test(s)) return result('a Unix timestamp', ['unix-timestamp-converter']);
    if (COLOR.test(s)) return result('a colour', ['css-color-converter', 'color-shades-generator']);
    if (/^https?:\/\/\S+$/i.test(s)) return result('a link', ['url-cleaner', 'url-encode', 'url-safety-inspect']);
    if (/%[0-9a-f]{2}/i.test(s) && !/\s/.test(s)) return result('URL-encoded text', ['url-encode']);
    if (CRON.test(s)) return result('a cron schedule', ['cron-next-runs']);
    if (/^[0-9a-f]+$/i.test(s) && [32, 40, 56, 64, 96, 128].includes(s.length)) return result('a hash', ['hash-identifier']);
  }
  if (/^curl\s/.test(s)) return result('a curl command', ['curl-command-parser']);
  if (/^data:[\w/+.-]*;base64,/.test(s) ||
      (!/\s/.test(s) && s.length >= 24 && s.length % 4 === 0 && /^[A-Za-z0-9+/]+={0,2}$/.test(s) &&
       /[A-Z]/.test(s) && /[a-z]/.test(s) && /[0-9+/=]/.test(s))) {
    return result('Base64', ['extract-decode-base64', 'base64-validator']);
  }
  if (/^<\?xml|^<([a-z][\w:-]*)[\s>][\s\S]*<\/\1>\s*$/i.test(s)) {
    return /^<(!doctype html|html|div|p|body|table|span|ul|a\s+href)\b/i.test(s)
      ? result('HTML', ['html-to-markdown'])
      : result('XML', ['xml-to-json', 'xml-to-csv']);
  }
  const lines = s.split(/\r?\n/).filter((l) => l.trim());
  if (/^diff --git |^@@ -\d/m.test(s)) return result('a diff', ['diff-viewer']);
  if (delimited(lines)) return result('table data', ['csv-to-table', 'csv-cleaner', 'csv-json-convert', 'csv-stats']);
  return null;
}

const BY_KIND = {
  image: result('an image', ['image-compress', 'image-resize', 'image-convert', 'image-crop', 'image-background-remove-ai']),
  video: result('a video', ['video-compress', 'video-trim', 'video-to-gif', 'extract-audio-from-video']),
  audio: result('audio', ['audio-convert', 'audio-compress', 'audio-normalize']),
};
const TEXT_EXT = /\.(txt|csv|tsv|json|jsonl|ndjson|md|xml|yaml|yml|log|html?|ini|toml|sql|srt|vtt|ics|vcf)$/i;
export const MAX_TEXT_FILE = 5 * 1024 * 1024;

/** A file whose contents a text tool can take. */
export const isTextFile = (f) =>
  f.size <= MAX_TEXT_FILE && (TEXT_EXT.test(f.name || '') || /^text\/|^application\/(json|xml|x-ndjson)/.test(f.type || ''));

/** The same for a dropped file; text files are recognised by `text`, their
 * content, when the caller has read it. */
export function detectFile(file, text) {
  const kind = String(file.type || '').split('/')[0];
  if (kind === 'image' && file.type === 'image/svg+xml') return result('an SVG', ['svg-recolor']);
  if (BY_KIND[kind]) return BY_KIND[kind];
  if (isTextFile(file)) return (text && detectText(text)) || result('a text file', ['word-count', 'text-diff', 'sort-lines']);
  return null;
}
