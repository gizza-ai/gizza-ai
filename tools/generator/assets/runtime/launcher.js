// launcher.js — the "find a tool" dialog. header.js opens it with Ctrl/Cmd+K
// on every page; the tool pages also use it to choose where a result goes.
// Loaded on first use.

import { filterTools, toolName } from './tools-index.js';
import { pinnedTools, recentTools, recipes } from './tool-memory.js';
import { goWith, toolPath } from './tool-handoff.js';

const INDEX_URL = '/tools/_index.json';
const MAX_ROWS = 40;

let indexPromise = null;
/** The tool index, fetched once; a failed fetch is retried next time. */
export function loadIndex() {
  if (!indexPromise) {
    indexPromise = fetch(INDEX_URL)
      .then((r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        return r.json();
      })
      .catch((e) => {
        indexPromise = null;
        throw e;
      });
  }
  return indexPromise;
}

/** Everyday tools checked against independent answers, in their set order. */
export const checkedTools = (list) =>
  list.filter((t) => t.checked).sort((a, b) => a.checked - b.checked);

export const bySlugs = (list, slugs) => {
  const map = new Map(list.map((t) => [t.slug, t]));
  return slugs.map((s) => map.get(s)).filter(Boolean);
};

/** Open a saved recipe at its first step. */
export const startRecipe = (r) =>
  goWith(toolPath(r.steps[0].slug), {
    settings: r.steps[0].settings,
    recipe: { id: r.id, name: r.name, steps: r.steps, step: 0 },
  });

function el(tag, props = {}, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}

function loadStyles() {
  const href = new URL('./launcher.css', import.meta.url).href;
  if (document.querySelector(`link[href="${href}"]`)) return null;
  const link = el('link', { rel: 'stylesheet', href });
  const ready = new Promise((resolve) => {
    link.onload = resolve;
    link.onerror = resolve;
  });
  document.head.append(link);
  return ready;
}

/**
 * Show the dialog. Options:
 *   title    heading, also its accessible name
 *   filter   (tool) => boolean, limits what can be found
 *   suggest  slugs listed first while the search is empty
 *   onPick   (tool) => void; without it, picking a tool opens its page
 */
export async function openLauncher({ title = 'Find a tool', filter = null, suggest = [], onPick = null } = {}) {
  if (document.querySelector('dialog.launcher[open]')) return;
  const input = el('input', {
    type: 'search', id: 'launcher-search', className: 'launcher-input',
    placeholder: 'What do you need done?', autocomplete: 'off', spellcheck: false,
  });
  input.setAttribute('role', 'combobox');
  input.setAttribute('aria-expanded', 'true');
  input.setAttribute('aria-controls', 'launcher-list');
  input.setAttribute('aria-label', title);
  const list = el('div', { id: 'launcher-list', className: 'launcher-list' });
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', 'Tools');
  const status = el('p', { className: 'launcher-status' });
  status.setAttribute('aria-live', 'polite');
  const close = el('button', { type: 'button', className: 'launcher-close', textContent: 'Close' });
  const dialog = el('dialog', { className: 'launcher' },
    el('div', { className: 'launcher-head' }, el('h2', { textContent: title }), close), input, status, list);
  dialog.setAttribute('aria-label', title);

  let rows = [];
  let active = 0;
  let tools = [];

  const setActive = (i) => {
    if (!rows.length) {
      input.removeAttribute('aria-activedescendant');
      return;
    }
    active = (i + rows.length) % rows.length;
    rows.forEach((r, n) => r.node.setAttribute('aria-selected', String(n === active)));
    input.setAttribute('aria-activedescendant', rows[active].node.id);
    rows[active].node.scrollIntoView({ block: 'nearest' });
  };

  const addRow = (name, desc, href, go) => {
    const node = el(href ? 'a' : 'button', { id: `launcher-row-${rows.length}`, className: 'launcher-row', tabIndex: -1 },
      el('span', { className: 'launcher-name', textContent: name }),
      el('span', { className: 'launcher-desc', textContent: desc }));
    if (href) node.href = href;
    else node.type = 'button';
    node.setAttribute('role', 'option');
    if (go) {
      node.addEventListener('click', (e) => {
        e.preventDefault();
        dialog.close();
        go();
      });
    }
    rows.push({ node });
    list.append(node);
  };
  const addTool = (t) => addRow(toolName(t), t.description, onPick ? null : toolPath(t.slug), onPick && (() => onPick(t)));
  const section = (label, items, add) => {
    if (!items.length) return;
    list.append(el('div', { className: 'launcher-section', textContent: label }));
    items.forEach(add);
  };

  function render() {
    rows = [];
    list.replaceChildren();
    status.textContent = '';
    if (input.value.trim()) {
      const found = filterTools(tools, input.value);
      found.slice(0, MAX_ROWS).forEach(addTool);
      if (!found.length) status.textContent = 'No tools match. Try a simpler word, such as "video".';
    } else {
      const seen = new Set();
      const fresh = (slugs) => bySlugs(tools, slugs).filter((t) => !seen.has(t.slug) && seen.add(t.slug));
      section('Suggested', fresh(suggest), addTool);
      section('Pinned', fresh(pinnedTools()), addTool);
      section('Recent', fresh(recentTools()).slice(0, 6), addTool);
      if (!onPick) {
        section('Recipes', recipes(), (r) => addRow(r.name, `${r.steps.length} steps`, null, () => startRecipe(r)));
      }
      section('Everyday tools', fresh(checkedTools(tools).map((t) => t.slug)), addTool);
      if (!rows.length) tools.slice(0, MAX_ROWS).forEach(addTool);
    }
    setActive(0);
  }

  input.addEventListener('input', render);
  dialog.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'ArrowDown') setActive(active + 1);
    else if (e.key === 'ArrowUp') setActive(active - 1);
    else if (e.key === 'Enter' && e.target === input && rows[active]) rows[active].node.click();
    else if (e.key === 'Escape') dialog.close(); // a search box would only clear itself
    else return;
    e.preventDefault();
  });
  close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', (e) => {
    if (e.target === dialog) dialog.close(); // backdrop
  });
  dialog.addEventListener('close', () => dialog.remove());

  await loadStyles();
  document.body.append(dialog);
  dialog.showModal();
  input.focus();
  status.textContent = 'Loading tools…';
  try {
    const all = await loadIndex();
    tools = filter ? all.filter(filter) : all;
    render();
  } catch {
    status.textContent = "Couldn't load the tools. Check your connection, then close this and try again.";
  }
}
