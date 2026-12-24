// tools-index.js — pure search core shared by every tool search: the header
// menu, the launcher, the chat's tools modal and the front page.
// Importable under node:test (no DOM access).

/** Everyday words → the words tools are named with. */
const SYNONYMS = {
  photo: 'image', picture: 'image', pic: 'image', jpg: 'image', png: 'image',
  movie: 'video', clip: 'video', film: 'video',
  song: 'audio', music: 'audio', sound: 'audio', mp3: 'audio',
  shrink: 'compress', smaller: 'compress', reduce: 'compress',
  cut: 'trim', shorten: 'trim', join: 'merge', combine: 'merge',
  pretty: 'beautify', prettify: 'beautify', format: 'beautify', tidy: 'beautify',
  compare: 'diff', difference: 'diff', epoch: 'timestamp',
  guid: 'uuid', passcode: 'password', transform: 'convert', change: 'convert',
};

/** Words that say nothing about which tool is wanted. */
const STOP = new Set(
  ('a an the my our your this that these those to of for from with into in on at by and or it its me i ' +
    'we you please can could would how do does is are be get make want need help some any file files').split(' '),
);

const words = (s) => String(s || '').toLowerCase().match(/[\p{L}\p{N}]+/gu) || [];
const singular = (w) => (w.length > 3 && w.endsWith('s') && !w.endsWith('ss') ? w.slice(0, -1) : w);

/** What a list row is called: the page's own heading, else its title. */
export function toolName(t) {
  return String(t.name || t.title || t.slug || '').replace(/^free online /i, '');
}

function wordScore(word, list, exact, prefix) {
  let best = 0;
  for (const w of list) {
    if (w === word || singular(w) === singular(word)) return exact;
    if (word.length > 1 && w.startsWith(word)) best = prefix;
  }
  return best;
}

const cache = new WeakMap();
function indexed(t) {
  let e = cache.get(t);
  if (!e) {
    e = {
      name: words(toolName(t)),
      slug: words(t.slug),
      tags: words((t.tags || []).join(' ')),
      phrases: new Set((t.tags || []).map((g) => words(g).join(' '))),
      title: words(t.title),
      text: `${t.title || ''} ${t.description || ''} ${t.slug || ''} ${(t.tags || []).join(' ')}`.toLowerCase(),
    };
    cache.set(t, e);
  }
  return e;
}

/** Score of one query word against one tool; 0 = no match. `text` lets a word
 * that appears only inside the description still count. */
function scoreWord(word, e, text) {
  const direct = Math.max(
    wordScore(word, e.name, 10, 6),
    wordScore(word, e.slug, 9, 5),
    wordScore(word, e.tags, 5, 3),
    wordScore(word, e.title, 4, 2),
  );
  const syn = SYNONYMS[singular(word)] || SYNONYMS[word];
  const viaSyn = syn
    ? Math.max(wordScore(syn, e.name, 8, 0), wordScore(syn, e.slug, 8, 0), wordScore(syn, e.tags, 4, 0))
    : 0;
  return Math.max(direct, viaSyn, text && e.text.includes(word) ? 1 : 0);
}

/**
 * Rank tools for a query, best first, as `[{tool, score, matched, total}]`.
 * Every word must match, unless nothing matches them all (`loose`), when tools
 * matching at least half of the words are returned.
 */
export function rankTools(list, query, { text = true, loose = false } = {}) {
  const all = words(query);
  const useful = all.filter((w) => !STOP.has(w));
  const q = useful.length ? useful : all;
  if (!q.length) return [];
  const phrase = q.join(' ');
  const scored = [];
  list.forEach((tool, i) => {
    const e = indexed(tool);
    let score = 0;
    let matched = 0;
    for (const w of q) {
      const s = scoreWord(w, e, text);
      if (s) matched += 1;
      score += s;
    }
    if (!matched) return;
    const name = e.name.join(' ');
    if (name === phrase || e.slug.join(' ') === phrase) score += 20;
    else if (q.length > 1 && e.phrases.has(phrase)) score += 8;
    else if (name.startsWith(phrase)) score += 3;
    // Of two tools that match equally well, the one with the plainer name is
    // the more general tool: "image compress" over "image compress for email".
    score -= Math.min(e.slug.length, 8) * 0.3;
    if (tool.checked) score += 2;
    scored.push({ tool, score, matched, total: q.length, i });
  });
  const order = (a, b) => b.matched - a.matched || b.score - a.score || a.i - b.i;
  const strict = scored.filter((s) => s.matched === q.length);
  if (strict.length || !loose) return strict.sort(order);
  return scored.filter((s) => s.matched * 2 >= q.length).sort(order);
}

/** Pure: the tools matching `query`, best match first; the whole list, in its
 * own order, for an empty query. */
export function filterTools(list, query) {
  if (!query.trim()) return list;
  const ranked = rankTools(list, query).map((r) => r.tool);
  if (ranked.length) return ranked;
  // Punctuation-only or partial-word queries ("c++", "ase6"): plain substring.
  const q = query.trim().toLowerCase();
  return list.filter((t) => indexed(t).text.includes(q));
}

/** Does this read as a question for a person, not the name of a job? */
export function looksLikeQuestion(text) {
  const t = String(text).trim().toLowerCase();
  if (/[?？]\s*$/.test(t)) return true;
  if (/^(what|why|who|when|where|which|how|is|are|do|does|did|should|tell|explain|write|give|suggest|hi|hello|hey|thanks)\b/.test(t)) return true;
  return words(t).length > 8;
}

/**
 * Suggestions for a free-text box where the user may name a job or ask a
 * question. `best` says whether Enter should open the first tool.
 */
export function suggestTools(list, text, max = 5) {
  const ranked = rankTools(list, text, { text: false, loose: true }).filter(
    (r) => r.score / r.total >= 3,
  );
  const top = ranked[0];
  const best = Boolean(top && top.matched === top.total && !looksLikeQuestion(text));
  return { tools: ranked.slice(0, max).map((r) => r.tool), best };
}
