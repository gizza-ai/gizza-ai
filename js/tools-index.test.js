import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterTools, suggestTools } from '../tools/generator/assets/runtime/tools-index.js';

const LIST = [
  { slug: 'calculator', title: 'Free Online Calculator', description: 'Evaluate math expressions', tags: ['arithmetic'] },
  { slug: 'clock', title: 'Current UTC Time', description: 'Live timestamp', tags: [] },
];

test('empty query returns the full list', () => {
  assert.deepEqual(filterTools(LIST, ''), LIST);
  assert.deepEqual(filterTools(LIST, '   '), LIST);
});

test('matches on title, case-insensitive', () => {
  const r = filterTools(LIST, 'CALC');
  assert.equal(r.length, 1);
  assert.equal(r[0].slug, 'calculator');
});

test('matches on description', () => {
  const r = filterTools(LIST, 'timestamp');
  assert.equal(r.length, 1);
  assert.equal(r[0].slug, 'clock');
});

test('matches on slug even when title/description do not', () => {
  // clock's title is "Current UTC Time" — only the slug contains "clock".
  const r = filterTools(LIST, 'clock');
  assert.equal(r.length, 1);
  assert.equal(r[0].slug, 'clock');
});

test('matches on a tag not present in title/description/slug', () => {
  // "arithmetic" appears only in the calculator's tags.
  const r = filterTools(LIST, 'arithmetic');
  assert.equal(r.length, 1);
  assert.equal(r[0].slug, 'calculator');
});

test('tolerates a tool with no tags field', () => {
  const noTags = [{ slug: 'a', title: 'Alpha', description: 'desc' }];
  assert.deepEqual(filterTools(noTags, 'alpha'), noTags);
  assert.deepEqual(filterTools(noTags, 'zzz'), []);
});

test('no match returns empty array', () => {
  assert.deepEqual(filterTools(LIST, 'zzznope'), []);
});

// ── Ranking ─────────────────────────────────────────────────────────────────

const TOOLS = [
  { slug: 'image-compress-for-email', name: 'Compress an Image for Email', title: 'x', description: 'Compress a photo.', tags: ['image compress'] },
  { slug: 'image-compress', name: 'Compress an Image', title: 'x', description: 'Make it smaller.', tags: ['image compress'] },
  { slug: 'video-compress', name: 'Compress a Video', title: 'x', description: 'Make it smaller.', tags: ['video'] },
  { slug: 'json-beautify', name: 'JSON Beautifier', title: 'x', description: 'Pretty-print JSON.', tags: ['format json'] },
  { slug: 'word-count', name: 'Word Counter', title: 'x', description: 'Count words in an image caption.', tags: ['text'] },
];
const slugs = (r) => r.map((t) => t.slug);

test('a match in the name beats one in the description', () => {
  assert.equal(filterTools(TOOLS, 'image')[0].slug, 'image-compress');
  assert.equal(filterTools(TOOLS, 'image').at(-1).slug, 'word-count');
});

test('of equal matches the plainer tool comes first', () => {
  assert.deepEqual(slugs(filterTools(TOOLS, 'compress image')).slice(0, 2), ['image-compress', 'image-compress-for-email']);
});

test('everyday words find the tool', () => {
  assert.equal(filterTools(TOOLS, 'shrink my photo')[0].slug, 'image-compress');
  assert.equal(filterTools(TOOLS, 'format json')[0].slug, 'json-beautify');
});

test('suggestions open a tool for a job but not for a question', () => {
  const job = suggestTools(TOOLS, 'compress my video');
  assert.equal(job.tools[0].slug, 'video-compress');
  assert.equal(job.best, true);
  assert.equal(suggestTools(TOOLS, 'how do I compress a video?').best, false);
  assert.deepEqual(suggestTools(TOOLS, 'what is a good name for a cat').tools, []);
  assert.deepEqual(suggestTools(TOOLS, '').tools, []);
});
