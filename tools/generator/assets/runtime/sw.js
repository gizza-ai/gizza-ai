// /tools/sw.js — makes tools that have been opened once work offline.
//
// Scope is /tools/ only, so it never touches the chat app's own worker. The
// network always comes first and the saved copy is used only when it fails: a
// visitor online never sees an old version. Copies are saved by path alone,
// without the query, which can hold what someone typed.

const CACHE = 'gizza-tools-v1';
const CDN_CACHE = 'gizza-tools-cdn-v1';
const MAX_ENTRIES = 600;
// The video/audio engine: exact versions, so a saved copy never goes stale.
const CDN = /^https:\/\/cdn\.jsdelivr\.net\/npm\/@ffmpeg\/[a-z]+@\d+\.\d+\.\d+\//;

const keyFor = (url) => url.origin + url.pathname;
// Model files are large and cached by the model runtime itself.
const skip = (url) => url.pathname.startsWith('/tools/_model-runtime/') || url.pathname === '/tools/sw.js';

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const name of await caches.keys()) {
      if (name.startsWith('gizza-tools-') && name !== CACHE && name !== CDN_CACHE) await caches.delete(name);
    }
    await self.clients.claim();
  })());
});

async function save(name, key, response) {
  try {
    const cache = await caches.open(name);
    await cache.put(key, response);
    const keys = await cache.keys();
    for (const old of keys.slice(0, Math.max(0, keys.length - MAX_ENTRIES))) await cache.delete(old);
  } catch {
    // Out of space: the page still works, just not offline.
  }
}

const saveable = (r) => r.ok && r.status === 200 && r.type !== 'opaque' && !r.redirected;

async function offlinePage() {
  const cache = await caches.open(CACHE);
  const saved = (await cache.keys())
    .map((r) => /^\/tools\/([a-z0-9-]+)\/$/.exec(new URL(r.url).pathname))
    .filter(Boolean)
    .map((m) => m[1])
    .sort();
  const items = saved.map((s) => `<li><a href="/tools/${s}/">${s.replace(/-/g, ' ')}</a></li>`).join('');
  const body = `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>You're offline</title>
<style>body{max-width:560px;margin:12vh auto;padding:0 20px;font:17px/1.55 system-ui,sans-serif;background:#eeeded;color:#0a0a0a}a{color:#b33a0b}li{padding:6px 0}</style>
<h1>You're offline</h1><p>${items ? 'This page has not been opened on this device before. These have, and work without a connection:' : 'Tools you open while online will work here without a connection.'}</p><ul>${items}</ul></html>`;
  return new Response(body, { status: 503, headers: { 'Content-Type': 'text/html; charset=utf-8' } });
}

async function networkFirst(event, url) {
  try {
    const response = await fetch(event.request);
    if (saveable(response)) event.waitUntil(save(CACHE, keyFor(url), response.clone()));
    return response;
  } catch (error) {
    const hit = await caches.match(keyFor(url), { cacheName: CACHE, ignoreVary: true });
    if (hit) return hit;
    if (event.request.mode === 'navigate') return offlinePage();
    throw error;
  }
}

async function cdnFirstSaved(event) {
  const { url } = event.request;
  const hit = await caches.match(url, { cacheName: CDN_CACHE, ignoreVary: true });
  if (hit) return hit;
  const response = await fetch(event.request);
  if (saveable(response)) event.waitUntil(save(CDN_CACHE, url, response.clone()));
  return response;
}

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET' || request.headers.has('range')) return;
  const url = new URL(request.url);
  if (CDN.test(request.url)) event.respondWith(cdnFirstSaved(event));
  else if (url.origin === self.location.origin && url.pathname.startsWith('/tools/') && !skip(url)) {
    event.respondWith(networkFirst(event, url));
  }
});

// The first visit loads the page before this worker controls it; the page
// sends what it loaded so that very first tool works offline too.
self.addEventListener('message', (event) => {
  const { type, urls } = event.data || {};
  if (type !== 'save' || !Array.isArray(urls)) return;
  event.waitUntil(Promise.all(urls.slice(0, 80).map(async (u) => {
    const url = new URL(u, self.location.origin);
    const cdn = CDN.test(url.href);
    if (!cdn && (url.origin !== self.location.origin || !url.pathname.startsWith('/tools/') || skip(url))) return;
    const [name, key] = cdn ? [CDN_CACHE, url.href] : [CACHE, keyFor(url)];
    try {
      if (await caches.match(key, { cacheName: name })) return;
      const response = await fetch(key);
      if (saveable(response)) await save(name, key, response);
    } catch {
      // Offline again already.
    }
  })));
});
