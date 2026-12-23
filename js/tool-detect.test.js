import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { detectFile, detectText } from '../tools/generator/assets/runtime/tool-detect.js';

const first = (s) => detectText(s)?.tools[0] ?? null;
const JWT = 'eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.abc';

for (const [what, input, tool] of [
  ['object', '{"a":1}', 'json-beautify'],
  ['array over lines', '[\n 1,\n 2\n]', 'json-beautify'],
  ['broken JSON', "{'a': 1,}", 'json-repair'],
  ['JSON lines', '{"a":1}\n{"a":2}', 'ndjson-viewer'],
  ['JWT', JWT, 'jwt-decode'],
  ['bearer JWT', `Bearer ${JWT}`, 'jwt-decode'],
  ['seconds', '1766534400', 'unix-timestamp-converter'],
  ['milliseconds', '1766534400000', 'unix-timestamp-converter'],
  ['hex colour', '#f54e00', 'css-color-converter'],
  ['rgb colour', 'rgb(1, 2, 3)', 'css-color-converter'],
  ['link', 'https://example.com/?utm_source=x', 'url-cleaner'],
  ['encoded text', 'a%20b', 'url-encode'],
  ['cron', '*/5 9-17 * * 1-5', 'cron-next-runs'],
  ['cron alias', '@daily', 'cron-next-runs'],
  ['sha-1', 'da39a3ee5e6b4b0d3255bfef95601890afd80709', 'hash-identifier'],
  ['base64', 'SGVsbG8sIHdvcmxkISBIb3cgYXJlPw==', 'extract-decode-base64'],
  ['CSV', 'name,age\n"Doe, J",5\nAda,6', 'csv-to-table'],
  ['TSV', 'a\tb\n1\t2', 'csv-to-table'],
  ['XML', '<a><b>1</b></a>', 'xml-to-json'],
  ['HTML', '<p>Hi</p>', 'html-to-markdown'],
  ['curl', 'curl https://example.com', 'curl-command-parser'],
]) test(`detects ${what}`, () => assert.equal(first(input), tool));

for (const plain of ['', 'compress my video', '5 + 5', 'What is JSON?', 'Hello, world', 'one, two\nthree, four, five', '12345', 'e.g. this.that.other', '1 2 3 4']) {
  test(`leaves ${JSON.stringify(plain)} alone`, () => assert.equal(detectText(plain), null));
}

test('files are recognised by type, name and content', () => {
  const f = (name, type, size = 10) => ({ name, type, size });
  assert.equal(detectFile(f('a.png', 'image/png')).tools[0], 'image-compress');
  assert.equal(detectFile(f('a.mp4', 'video/mp4')).tools[0], 'video-compress');
  assert.equal(detectFile(f('a.csv', ''), 'a,b\n1,2').tools[0], 'csv-to-table');
  assert.equal(detectFile(f('a.txt', 'text/plain'), 'hello').tools[0], 'word-count');
  assert.equal(detectFile(f('a.exe', 'application/octet-stream')), null);
  assert.equal(detectFile(f('big.csv', 'text/csv', 1e9)), null);
});

test('every suggested tool has a page', () => {
  const src = readFileSync(new URL('../tools/generator/assets/runtime/tool-detect.js', import.meta.url), 'utf8');
  const lists = src.match(/\[('[a-z0-9-]+'(, )?)+\]/g).join(' ');
  const slugs = [...lists.matchAll(/'([a-z0-9-]+)'/g)].map((m) => m[1]);
  assert.ok(slugs.length > 30);
  for (const s of slugs) assert.ok(existsSync(new URL(`../blocks/${s}/page/meta.toml`, import.meta.url)), s);
});
