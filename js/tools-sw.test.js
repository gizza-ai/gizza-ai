// The offline worker, run against an in-memory Cache and a fake network.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const SOURCE = readFileSync(new URL('../tools/generator/assets/runtime/sw.js', import.meta.url), 'utf8');
const ORIGIN = 'https://site.test';

function worker() {
  const stores = new Map();
  const keyOf = (k) => new URL(typeof k === 'string' ? k : k.url, ORIGIN).href;
  const open = async (name) => {
    if (!stores.has(name)) stores.set(name, new Map());
    const s = stores.get(name);
    return {
      put: async (k, r) => void s.set(keyOf(k), r),
      keys: async () => [...s.keys()].map((url) => ({ url })),
      delete: async (k) => s.delete(keyOf(k)),
    };
  };
  const caches = {
    open,
    keys: async () => [...stores.keys()],
    delete: async (n) => stores.delete(n),
    match: async (k, { cacheName }) => stores.get(cacheName)?.get(keyOf(k))?.clone(),
  };
  const on = {};
  const net = { online: true, seen: [] };
  const self = {
    location: new URL(`${ORIGIN}/tools/sw.js`),
    addEventListener: (t, f) => (on[t] = f), skipWaiting: async () => {}, clients: { claim: async () => {} },
  };
  const fetch = async (r) => {
    const url = keyOf(r);
    net.seen.push(url);
    if (!net.online) throw new TypeError('offline');
    const res = new Response(`net:${new URL(url).pathname}`);
    Object.defineProperty(res, 'type', { value: 'basic' });
    return res;
  };
  vm.runInNewContext(SOURCE, { self, caches, fetch, Response, URL, Promise, Array });
  return {
    net, stores,
    async get(path, { mode = 'cors', method = 'GET', headers = {} } = {}) {
      let answer;
      const waits = [];
      on.fetch({
        request: { url: new URL(path, ORIGIN).href, method, mode, headers: new Headers(headers) },
        respondWith: (p) => (answer = p), waitUntil: (p) => waits.push(p),
      });
      const r = answer && (await answer);
      await Promise.all(waits);
      return r;
    },
    async message(data) {
      const waits = [];
      on.message({ data, waitUntil: (p) => waits.push(p) });
      await Promise.all(waits);
    },
  };
}

test('an opened tool works offline, and its query is not saved', async () => {
  const w = worker();
  await w.get('/tools/calculator/?expr=secret', { mode: 'navigate' });
  w.net.online = false;
  const r = await w.get('/tools/calculator/?expr=other', { mode: 'navigate' });
  assert.equal(await r.text(), 'net:/tools/calculator/');
  assert.ok(![...w.stores.get('gizza-tools-v1').keys()].some((k) => k.includes('secret')));
});

test('online always asks the network', async () => {
  const w = worker();
  await w.get('/tools/a/');
  await w.get('/tools/a/');
  assert.equal(w.net.seen.length, 2);
});

test('a tool never opened gets a page listing the ones that were', async () => {
  const w = worker();
  await w.get('/tools/json-diff/', { mode: 'navigate' });
  w.net.online = false;
  const r = await w.get('/tools/other/', { mode: 'navigate' });
  assert.equal(r.status, 503);
  assert.match(await r.text(), /href="\/tools\/json-diff\/"/);
});

test('leaves other requests to the browser', async () => {
  const w = worker();
  assert.equal(await w.get('/chat', { mode: 'navigate' }), undefined);
  assert.equal(await w.get('/tools/_model-runtime/x.wasm'), undefined);
  assert.equal(await w.get('https://example.com/tools/x'), undefined);
  assert.equal(await w.get('/tools/a/', { method: 'POST' }), undefined);
  assert.equal(await w.get('/tools/a/', { headers: { range: 'bytes=0-1' } }), undefined);
});

test('the video engine is fetched once, by exact version only', async () => {
  const w = worker();
  const url = 'https://cdn.jsdelivr.net/npm/@ffmpeg/core@0.12.10/dist/esm/ffmpeg-core.wasm';
  await w.get(url);
  await w.get(url);
  assert.equal(w.net.seen.length, 1);
  assert.equal(await w.get('https://cdn.jsdelivr.net/npm/@ffmpeg/core/dist/x.js'), undefined);
});

test('saves what the first visit loaded, ignoring anything outside /tools/', async () => {
  const w = worker();
  await w.message({ type: 'save', urls: ['/tools/a/', `${ORIGIN}/tools/_runtime/tool.js`, `${ORIGIN}/chat`, 'https://evil.test/tools/x'] });
  assert.deepEqual(w.net.seen, [`${ORIGIN}/tools/a/`, `${ORIGIN}/tools/_runtime/tool.js`]);
});
