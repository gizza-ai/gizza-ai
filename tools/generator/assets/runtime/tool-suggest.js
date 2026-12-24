// tool-suggest.js — read what someone typed, pasted or dropped into the front
// page or the chat, and say which tools do that job and what to hand them.
// Pure (the tool index is passed in); runs on the device.

import { suggestTools } from './tools-index.js';
import { detectFile, detectText, isTextFile } from './tool-detect.js';
import { accepts } from './tool-next.js';

/** "format this json: {…}" → the request and the content it is about. */
export function splitRequest(text) {
  const s = String(text).trim();
  const bracket = s.search(/[{[]/);
  if (bracket > 2 && detectText(s.slice(bracket))) {
    return { ask: s.slice(0, bracket).replace(/[:\s]+$/, ''), content: s.slice(bracket) };
  }
  const m = /^([^\n]{3,80}?)(?:\s*\n|:\s+)([\s\S]+)$/.exec(s);
  if (m && (s.includes('\n') || detectText(m[2]))) return { ask: m[1].replace(/:$/, ''), content: m[2].trim() };
  return { ask: s, content: '' };
}

const pick = (list, slugs) => slugs.map((s) => list.find((t) => t.slug === s)).filter(Boolean);
const unique = (tools) => [...new Set(tools)];

/**
 * → { tools, best, what, carry }
 *   best   the first tool is clearly what was asked for
 *   what   name of recognised content ("JSON", "an image"), or ''
 *   carry  {text} or {files} to hand to whichever tool is opened
 */
export async function suggestFor(list, text, files = [], max = 4) {
  if (files.length) {
    const file = files[0];
    const asText = isTextFile(file);
    const kind = detectFile(file, asText ? await file.text() : undefined);
    const usable = list.filter((t) => (t.in === 'text' ? asText : accepts(t.in, file)));
    const named = suggestTools(usable, text, max);
    return {
      tools: unique([...named.tools, ...pick(usable, kind ? kind.tools : [])]).slice(0, max),
      // A file alone says what it is, not what to do with it.
      best: named.best,
      what: kind ? kind.label : '',
      carry: { files },
    };
  }
  const whole = detectText(text);
  if (whole) {
    // A bare link is as likely something to ask about as something to clean.
    return { tools: pick(list, whole.tools).slice(0, max), best: whole.label !== 'a link', what: whole.label, carry: { text: String(text).trim() } };
  }
  const { ask, content } = splitRequest(text);
  return { ...suggestTools(list, ask, max), what: '', carry: content ? { text: content } : {} };
}
