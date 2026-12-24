import { test } from 'node:test';
import assert from 'node:assert/strict';
import { splitRequest, suggestFor } from '../tools/generator/assets/runtime/tool-suggest.js';

const LIST = [
  { slug: 'json-beautify', name: 'JSON Beautifier', tags: ['format json'], in: 'text' },
  { slug: 'word-count', name: 'Word Counter', tags: ['count words'], in: 'text' },
  { slug: 'image-compress', name: 'Compress an Image', tags: ['image'], in: 'image/*' },
  { slug: 'image-resize', name: 'Resize an Image', tags: ['image'], in: 'image/*' },
  { slug: 'url-cleaner', name: 'URL Cleaner', tags: ['link'], in: 'text' },
].map((t) => ({ description: '', title: t.name, ...t }));
const slugs = (r) => r.tools.map((t) => t.slug);
const file = (name, type, body = '') => Object.assign(new Blob([body], { type }), { name });

test('splits a request from its content', () => {
  assert.deepEqual(splitRequest('format this json: {"a":1}'), { ask: 'format this json', content: '{"a":1}' });
  assert.deepEqual(splitRequest('format json {"a":1}'), { ask: 'format json', content: '{"a":1}' });
  assert.deepEqual(splitRequest('count words:\none two\nthree'), { ask: 'count words', content: 'one two\nthree' });
  assert.deepEqual(splitRequest('remind me: buy milk'), { ask: 'remind me: buy milk', content: '' });
});

test('a request with content names the tool and carries only the content', async () => {
  const r = await suggestFor(LIST, 'format json: {"a":1}');
  assert.equal(slugs(r)[0], 'json-beautify');
  assert.equal(r.best, true);
  assert.deepEqual(r.carry, { text: '{"a":1}' });
});

test('pasted content alone is enough', async () => {
  const r = await suggestFor(LIST, '{"a":1}');
  assert.deepEqual([slugs(r)[0], r.best, r.what], ['json-beautify', true, 'JSON']);
});

test('a bare link suggests a tool but does not assume it', async () => {
  const r = await suggestFor(LIST, 'https://example.com/a');
  assert.deepEqual([slugs(r)[0], r.best], ['url-cleaner', false]);
});

test('questions and chat are left for the AI', async () => {
  for (const q of ['how do I format json?', 'write a haiku about rain', 'hello']) {
    assert.equal((await suggestFor(LIST, q)).best, false, q);
  }
});

test('a file lists only tools that take it; the words choose among them', async () => {
  const photo = file('a.png', 'image/png');
  assert.deepEqual(slugs(await suggestFor(LIST, '', [photo])), ['image-compress', 'image-resize']);
  assert.equal((await suggestFor(LIST, '', [photo])).best, false);
  const r = await suggestFor(LIST, 'resize', [photo]);
  assert.deepEqual([slugs(r)[0], r.best], ['image-resize', true]);
  assert.deepEqual(slugs(await suggestFor(LIST, 'format json', [photo])), ['image-compress', 'image-resize']);
  assert.equal(slugs(await suggestFor(LIST, '', [file('a.json', '', '{"a":1}')]))[0], 'json-beautify');
});
