// header.js — mega-menu open/close behavior + Tools search for the shared
// site chrome.
//
// DOM contract (ids come from the site's header partial, supplied via the
// generator's `--site-config` `header_html` fragment — see
// tools/generator/src/site.rs). The default `GENERIC_HEADER` used when no
// site config (or an empty `header_html`) is set does not contain these
// elements, so this module simply finds nothing and no-ops:
//   #explore-trigger  — <button> that opens/closes the mega-menu
//   #explore-panel    — the <div class="mega-menu"> panel
//   #explore-search   — <input type="search"> inside the mega-menu
//   #explore-results  — <ul> to fill with filtered tool rows (≤8)
//
// Fetch contract:
//   GET /tools/_index.json → [{slug, title, description, tags}, ...]
//   Fetched once (lazy, on first open); filtered client-side via filterTools.

import { filterTools } from './tools-index.js';

const INDEX_URL = '/tools/_index.json';
const MAX_RESULTS = 8;

function rowHtml(t) {
  const esc = (s) =>
    String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  return (
    `<li><a class="mega-menu__result-link" href="/tools/${encodeURIComponent(t.slug)}/">` +
    `<span class="mega-menu__result-title">${esc(t.title)}</span>` +
    `<span class="mega-menu__result-desc">${esc(t.description)}</span>` +
    `</a></li>`
  );
}

// ── Launcher (Ctrl/Cmd+K, or anything marked data-open-launcher) ────────────

function openLauncher() {
  // Absolute: the site also serves this file from its root.
  import('/tools/_runtime/launcher.js')
    .then((m) => m.openLauncher())
    .catch((e) => console.error('[tools] launcher failed to load:', e));
}

function initLauncher() {
  document.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      openLauncher();
    }
  });
  document.addEventListener('click', (e) => {
    if (e.target.closest && e.target.closest('[data-open-launcher]')) openLauncher();
  });
}

// ── Offline copies of opened tools (/tools/sw.js) ───────────────────────────

async function initOffline() {
  if (!location.pathname.startsWith('/tools/') || !('serviceWorker' in navigator)) return;
  try {
    // The chat's worker may be in control here too; it keeps no tool pages.
    const { controller } = navigator.serviceWorker;
    const first = !controller || !controller.scriptURL.endsWith('/tools/sw.js');
    await navigator.serviceWorker.register('/tools/sw.js', { scope: '/tools/' });
    if (!first) return;
    const { active } = await navigator.serviceWorker.ready;
    const save = (urls) => active.postMessage({ type: 'save', urls });
    save([location.pathname]);
    // A file is listed once it has arrived, and the tool's own engine often
    // arrives after this point, so keep listening.
    new PerformanceObserver((list) => save(list.getEntries().map((r) => r.name)))
      .observe({ type: 'resource', buffered: true });
  } catch {
    // Unsupported or blocked: the tools work, just not offline.
  }
}

function initHeader() {
  initLauncher();
  if (document.readyState === 'complete') initOffline();
  else window.addEventListener('load', initOffline, { once: true });

  const trigger = document.getElementById('explore-trigger');
  const panel = document.getElementById('explore-panel');

  if (!trigger || !panel) {
    // Generic header without the mega-menu contract — nothing to wire.
  } else {
    const searchInput = document.getElementById('explore-search');
    const resultsList = document.getElementById('explore-results');

    let allTools = null; // cached after first fetch

    // ── Render filtered results ────────────────────────────────────────────

    function render() {
      if (!allTools) return;
      const matches = filterTools(allTools, searchInput.value).slice(0, MAX_RESULTS);
      resultsList.innerHTML = matches.map(rowHtml).join('');
    }

    // ── Load index (once) ──────────────────────────────────────────────────

    async function loadOnce() {
      if (allTools) {
        render();
        return;
      }
      resultsList.innerHTML = '';
      try {
        const res = await fetch(INDEX_URL);
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        allTools = await res.json();
        render();
      } catch (e) {
        console.error('[tools] header tools index load failed:', e);
        // Leave resultsList empty; the user can re-open to retry.
      }
    }

    // ── Toggle open/close ──────────────────────────────────────────────────

    function open() {
      panel.removeAttribute('hidden');
      trigger.setAttribute('aria-expanded', 'true');
      searchInput.focus();
      loadOnce();
    }

    function close() {
      panel.setAttribute('hidden', '');
      trigger.setAttribute('aria-expanded', 'false');
    }

    function isOpen() {
      return !panel.hasAttribute('hidden');
    }

    trigger.addEventListener('click', () => {
      if (isOpen()) {
        close();
      } else {
        open();
      }
    });

    // Close on Escape key
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && isOpen()) {
        close();
        trigger.focus();
      }
    });

    // Close when clicking outside the mega-menu wrapper
    document.addEventListener('click', (e) => {
      if (!isOpen()) return;
      const wrapper = trigger.closest('.mega-menu-wrapper');
      if (wrapper && !wrapper.contains(e.target)) {
        close();
      }
    });

    // Live filter on input
    searchInput.addEventListener('input', render);
  }
}

// Only wire DOM in a browser — keeps module importable under node:test.
if (typeof document !== 'undefined') {
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initHeader);
  } else {
    initHeader();
  }
}
