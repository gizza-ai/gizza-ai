// tool-handoff.js — pass text, files and settings from one page to another
// without them leaving the device.
//
// A query string is sent to the web host, so user content never goes in one.
// The content is put in IndexedDB and only a random id travels, in the URL
// fragment (`#in=<id>`), which browsers do not send. The receiving page takes
// the record out, so it is read once; anything never collected is dropped
// by the next page opened after an hour.
//
// Record: { text?, files?: File[], settings?: {name: value}, message?,
//           trail?: [{slug, settings}], recipe?: {name, steps, step} }

const DB = 'gizza-handoff';
const STORE = 'items';
const MAX_AGE_MS = 60 * 60 * 1000;

function open() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => req.result.createObjectStore(STORE, { keyPath: 'id' });
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
    req.onblocked = () => reject(new Error('storage blocked'));
  });
}

async function withStore(work) {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, 'readwrite');
      let result;
      work(tx.objectStore(STORE), (v) => { result = v; });
      tx.oncomplete = () => resolve(result);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error || new Error('storage full'));
    });
  } finally {
    db.close();
  }
}

function dropOld(store) {
  const cursor = store.openCursor();
  cursor.onsuccess = () => {
    const c = cursor.result;
    if (!c) return;
    if (!(Date.now() - c.value.at < MAX_AGE_MS)) c.delete();
    c.continue();
  };
}

/** Drop records nobody collected. Every page does this when it opens. */
export const sweepHandoffs = () => withStore(dropOld).catch(() => {});

/** Store a record; resolves to its id. */
export async function putHandoff(record) {
  const id = [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join('');
  await withStore((store) => {
    dropOld(store);
    store.put({ ...record, id, at: Date.now() });
  });
  return id;
}

export const handoffId = (hash) => (/^#in=([0-9a-f]{24})$/.exec(hash || '') || [])[1] || null;

/**
 * Take the record this page was opened with, or null. Also removes the
 * fragment, so a reload or a shared link does not look for a used record.
 */
export async function takeHandoff() {
  const id = handoffId(location.hash);
  if (!id) {
    sweepHandoffs();
    return null;
  }
  history.replaceState(history.state, '', location.pathname + location.search);
  try {
    const rec = await withStore((store, done) => {
      const get = store.get(id);
      get.onsuccess = () => {
        done(get.result || null);
        store.delete(id);
      };
    });
    return rec && Date.now() - rec.at < MAX_AGE_MS ? rec : null;
  } catch {
    return null;
  }
}

/** Go to `path` carrying `record`. */
export async function goWith(path, record) {
  const id = await putHandoff(record);
  location.assign(`${path}#in=${id}`);
}

export const toolPath = (slug) => `/tools/${encodeURIComponent(slug)}/`;
