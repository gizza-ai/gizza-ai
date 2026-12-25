// tool-next.js — what a tool page remembers and where its result can go:
// recent + pinned tools, the last settings, content handed over from another
// page, "Send result to…", and recipes (a saved chain of tools).

import { deleteRecipe, isPinned, noteTool, saveRecipe, saveToolSettings, togglePin, toolSettings } from './tool-memory.js';
import { goWith, toolPath } from './tool-handoff.js';
import { detectFile, detectText, isTextFile } from './tool-detect.js';

const byId = (id) => document.getElementById(id);
const fieldsOf = (cfg) => cfg.inputs.filter((i) => i.source === 'field');
const hasFile = (cfg) => cfg.inputs.some((i) => i.source === 'file');
/** Fields that may hold a secret: never kept in a recipe or a link. */
const SECRET = /pass(word|phrase|code)|secret|token|(^|_)(key|pin|salt|seed|mnemonic)($|_)/i;

/** The field content goes into: the first big text box, else the first
 * plain text field. Null for tools that take only a file or only choices. */
export function primaryField(cfg, el = byId) {
  const fields = fieldsOf(cfg).map((i) => ({ i, e: el(i.elementId) })).filter((f) => f.e);
  const area = fields.find((f) => f.e.tagName === 'TEXTAREA');
  if (area) return area.i;
  if (hasFile(cfg)) return null;
  const text = fields.find((f) => f.e.tagName === 'INPUT' && ['text', 'search', 'url', ''].includes(f.e.type));
  return text ? text.i : null;
}

/** Is this field a choice about HOW to work, rather than the user's content?
 * Numbers count only beside a file or a text box: in a calculator the numbers
 * ARE the content. */
export function isSetting(cfg, input, e, el = byId) {
  if (!e || SECRET.test(input.name)) return false;
  if (e.tagName === 'SELECT' || e.type === 'checkbox') return true;
  if (e.type === 'number') return hasFile(cfg) || (primaryField(cfg, el) && el(primaryField(cfg, el).elementId).tagName === 'TEXTAREA');
  return false;
}

/** Numbers that describe one particular file, such as where to cut it. */
const PER_FILE = /^(start|end|from|to|x|y|left|top|right|bottom|width|height|page|frame|duration|length|offset|at|time)(_|$)|_(start|end|time|at|x|y|width|height|page|frame|duration|offset)$/i;

/** Is this setting worth keeping for next time? A number is only when the
 * tool has a usual value for it (quality 80) and it isn't about one file. */
export function isRemembered(cfg, input, e, fallback, el = byId) {
  return isSetting(cfg, input, e, el) && (e.type !== 'number' || (Boolean(fallback) && !PER_FILE.test(input.name)));
}

/** The value the page was served with, whatever a link or the browser's own
 * form memory has put in the field since. */
export function servedValue(e) {
  if (e.type === 'checkbox') return String(e.defaultChecked);
  if (e.tagName === 'SELECT') {
    const o = [...e.options];
    return (o.find((x) => x.defaultSelected) || o[0] || { value: '' }).value;
  }
  return e.defaultValue || (e.type === 'color' || e.type === 'range' ? e.value : '');
}

const valueOf = (e) => (e.type === 'checkbox' ? String(e.checked) : e.value);

/** {name: value} of the fields `keep` accepts whose value isn't the default. */
export function changedFields(cfg, defaults, keep, el = byId) {
  const out = {};
  for (const i of fieldsOf(cfg)) {
    const e = el(i.elementId);
    if (e && keep(i, e) && valueOf(e) !== defaults[i.name]) out[i.name] = valueOf(e);
  }
  return out;
}

/** Does a file of this type fit an `accept` list? */
export function accepts(accept, file) {
  return String(accept || '').split(',').map((a) => a.trim().toLowerCase()).filter(Boolean).some((a) => {
    if (a.startsWith('.')) return file.name.toLowerCase().endsWith(a);
    return a.endsWith('/*') ? file.type.startsWith(a.slice(0, -1)) : file.type === a;
  });
}

export function setFiles(input, files) {
  const dt = new DataTransfer();
  for (const f of input.multiple ? files : files.slice(0, 1)) dt.items.add(f);
  input.files = dt.files;
  input.dispatchEvent(new Event('change', { bubbles: true }));
}

const humanize = (slug) => {
  const s = slug.replace(/-/g, ' ');
  return s[0].toUpperCase() + s.slice(1);
};

/** Example and Reset buttons are on the page before anything answers them.
 * Remembers the last one clicked; the returned function stops watching and
 * clicks it again. Anything the person changes after the click wins over it. */
export function watchEarlyClicks(doc = document) {
  let clicked = null;
  const onClick = (e) => {
    const b = e.target.closest('.tool-example-chip, #tool-reset');
    if (b) clicked = b;
  };
  const onEdit = (e) => {
    if (!clicked || !e.target.closest('.tool-widget')) return;
    // An example sets options, so it goes together with a file chosen later.
    if (e.target.type !== 'file' || clicked.id === 'tool-reset') clicked = null;
  };
  const events = [['click', onClick], ['input', onEdit], ['change', onEdit]];
  for (const [name, fn] of events) doc.addEventListener(name, fn, true);
  return () => {
    for (const [name, fn] of events) doc.removeEventListener(name, fn, true);
    const b = clicked;
    clicked = null;
    if (b && b.isConnected) b.click();
  };
}

/**
 * @param cfg        window.GIZZA_TOOL
 * @param incoming   the record from tool-handoff.js, or null
 * @param applyField (element, value) => void
 * @param resolveDefault (spec) => the value of a page's own `default`
 * @param replayClick from watchEarlyClicks()
 */
export function createToolNext({ cfg, incoming, applyField, resolveDefault = String, replayClick = () => {} }) {
  const defaults = {};
  for (const i of fieldsOf(cfg)) {
    const e = byId(i.elementId);
    if (e) defaults[i.name] = servedValue(e) || (i.default ? String(resolveDefault(i.default)) : '');
  }
  let result = null; // {text} | {file}
  const trail = (incoming && Array.isArray(incoming.trail) && incoming.trail) || [];
  const recipe = (incoming && incoming.recipe) || null;
  const settingOnly = (i, e) => isSetting(cfg, i, e);
  const remembered = (i, e) => isRemembered(cfg, i, e, defaults[i.name]);

  const bar = document.createElement('div');
  bar.className = 'tool-next';
  const note = document.createElement('p');
  note.className = 'tool-next-note';
  note.setAttribute('aria-live', 'polite');
  const button = (label, title, onClick) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'tool-widget-btn';
    b.textContent = label;
    b.title = title;
    b.addEventListener('click', onClick);
    return b;
  };
  const fail = () => {
    note.textContent = "Couldn't pass this on: your browser is blocking storage or is out of space.";
  };

  // Only choices and numbers. A typed text can be a password or a key under any
  // name, so it is never kept.
  const stepSettings = () => changedFields(cfg, defaults, settingOnly);
  const payload = () => (result.file ? { files: [result.file] } : { text: result.text });

  const send = button('Send result to…', 'Open another tool with this result already filled in', async () => {
    if (!result) return;
    const current = result;
    const { openLauncher } = await import('./launcher.js');
    const kind = current.file ? detectFile(current.file) : detectText(current.text);
    openLauncher({
      title: 'Send result to',
      suggest: [
        ...((kind && kind.tools) || []),
        ...[...document.querySelectorAll('.tool-related-link')].map((a) => a.pathname.split('/')[2]),
      ],
      filter: (t) => t.slug !== cfg.slug && (current.file ? accepts(t.in, current.file) : t.in === 'text'),
      onPick: (t) => {
        result = current;
        goWith(toolPath(t.slug), { ...payload(), trail: [...trail, { slug: cfg.slug, settings: stepSettings() }] }).catch(fail);
      },
    });
  });
  send.id = 'tool-send';
  send.hidden = true;

  const link = button('Copy link', 'Copy a link to this tool with these settings. What you typed is not included.', async () => {
    const q = new URLSearchParams(changedFields(cfg, defaults, settingOnly)).toString();
    try {
      await navigator.clipboard.writeText(location.origin + location.pathname + (q ? `?${q}` : ''));
      note.textContent = 'Link copied. It opens this tool with these settings, without your content.';
    } catch {
      note.textContent = "Couldn't copy the link. Copy it from the address bar instead.";
    }
  });
  link.id = 'tool-copy-link';

  let next = null;
  if (recipe && recipe.steps[recipe.step + 1]) {
    const to = recipe.steps[recipe.step + 1];
    next = button(`Next: ${humanize(to.slug)}`, `Step ${recipe.step + 2} of ${recipe.steps.length}`, () => {
      if (!result) return;
      goWith(toolPath(to.slug), {
        ...payload(), settings: to.settings, recipe: { ...recipe, step: recipe.step + 1 },
      }).catch(fail);
    });
    next.id = 'tool-recipe-next';
    next.classList.add('tool-next-primary');
    next.hidden = true;
  }

  function saveForm() {
    const steps = () => [...trail, { slug: cfg.slug, settings: stepSettings() }];
    const wrap = document.createElement('form');
    wrap.className = 'tool-recipe';
    const label = document.createElement('label');
    label.htmlFor = 'tool-recipe-name';
    label.textContent = `${steps().map((s) => humanize(s.slug)).join(' → ')}`;
    const name = document.createElement('input');
    name.id = 'tool-recipe-name';
    name.className = 'tool-input';
    name.placeholder = 'Name these steps to use them again';
    name.maxLength = 60;
    const save = button('Save recipe', 'Save these steps and settings in this browser. Text you typed is not saved.', () => {});
    save.type = 'submit';
    wrap.append(label, name, save);
    wrap.addEventListener('submit', (e) => {
      e.preventDefault();
      const r = saveRecipe(name.value, steps());
      wrap.replaceChildren(r
        ? `Saved "${r.name}". Find it under Recipes when you search for a tool.`
        : "Couldn't save: your browser is blocking storage.");
    });
    return wrap;
  }

  const row = document.createElement('div');
  row.className = 'tool-next-row';
  if (next) row.append(next);
  row.append(send, link);
  if (recipe) {
    const p = document.createElement('p');
    p.className = 'tool-next-note';
    p.textContent = `${recipe.name}: step ${recipe.step + 1} of ${recipe.steps.length}`;
    bar.append(p);
    if (recipe.id) {
      const remove = button('Delete this recipe', 'Remove it from your saved recipes', () => {
        deleteRecipe(recipe.id);
        remove.remove();
        note.textContent = `Deleted "${recipe.name}".`;
        send.hidden ? link.focus() : send.focus();
      });
      remove.id = 'tool-recipe-delete';
      row.append(remove);
    }
  }
  bar.append(row, note);
  if (trail.length && !recipe) bar.append(saveForm());

  return {
    mount() {
      noteTool(cfg.slug);
      const widget = document.querySelector('.tool-widget');
      if (widget) widget.append(bar);
      const hero = document.querySelector('.tool-hero-sub');
      if (hero) {
        const pin = button('', '', () => {
          togglePin(cfg.slug);
          show();
        });
        pin.id = 'tool-pin';
        const show = () => {
          const on = isPinned(cfg.slug);
          pin.textContent = on ? 'Pinned' : 'Pin this tool';
          pin.title = on ? 'Remove it from your pinned tools' : 'Keep it at the top of your tools';
          pin.setAttribute('aria-pressed', String(on));
        };
        show();
        hero.after(pin);
      }
    },

    /** Fill in remembered settings, then whatever was handed over. Call after
     * the page's own defaults and before its first run. */
    prefill() {
      const inUrl = new URLSearchParams(location.search);
      const put = (values, allowed) => {
        for (const i of fieldsOf(cfg)) {
          const e = byId(i.elementId);
          if (!e || typeof values[i.name] !== 'string' || !allowed(i, e)) continue;
          const before = valueOf(e);
          applyField(e, values[i.name]);
          // A choice the tool no longer offers leaves a select empty.
          if (e.tagName === 'SELECT' && e.selectedIndex < 0) applyField(e, before);
        }
      };
      // A link or a recipe means exactly the settings it was made with.
      const given = (incoming && incoming.settings) || fieldsOf(cfg).some((i) => inUrl.has(i.name));
      if (!given) put(toolSettings(cfg.slug), remembered);
      if (incoming && incoming.settings) put(incoming.settings, () => true);
      const primary = primaryField(cfg);
      if (incoming && typeof incoming.text === 'string' && primary) applyField(byId(primary.elementId), incoming.text);
    },

    /** Save settings as they change. */
    watch() {
      let touched = false;
      const save = () => {
        touched = true;
        saveToolSettings(cfg.slug, changedFields(cfg, defaults, remembered));
      };
      for (const i of fieldsOf(cfg)) {
        const e = byId(i.elementId);
        if (e && remembered(i, e)) e.addEventListener('change', save);
      }
      // A page's own Reset button may change fields without an event.
      window.addEventListener('pagehide', () => touched && save());
      // The result belongs to the file before; the page may not say so itself.
      for (const i of cfg.inputs.filter((x) => x.source === 'file')) {
        const e = byId(i.elementId);
        if (e) e.addEventListener('change', () => this.setResult(null));
      }
      const reset = byId('tool-reset');
      if (reset) reset.addEventListener('click', () => saveToolSettings(cfg.slug, {}));
    },

    /** Put handed-over files in place, or act on a button clicked or a file
     * chosen while the page was still loading. Call once everything is wired. */
    async deliver(rerun) {
      replayClick(); // before the file, which Reset would clear
      // A page that builds its own layout may have cleared the widget.
      const widget = document.querySelector('.tool-widget');
      if (widget && !bar.isConnected) widget.append(bar);
      const files = (incoming && incoming.files) || [];
      const fileInput = hasFile(cfg) && byId(cfg.inputs.find((i) => i.source === 'file').elementId);
      if (fileInput && fileInput.files.length) {
        // Its change event came before anything listened. It is the latest
        // choice, so it also wins over a handed-over file.
        fileInput.dispatchEvent(new Event('change', { bubbles: true }));
        return;
      }
      if (!files.length) return;
      if (fileInput) {
        setFiles(fileInput, files);
        return;
      }
      const primary = primaryField(cfg);
      if (primary && isTextFile(files[0])) {
        const e = byId(primary.elementId);
        e.value = await files[0].text();
        e.dispatchEvent(new Event('input', { bubbles: true }));
        if (rerun) rerun();
        return;
      }
      note.textContent = `This tool can't open ${files[0].name}.`;
    },

    /** Tell the page what the current result is: {text}, {file} or null. */
    setResult(r) {
      result = r && (r.file || (r.text && r.text.trim())) ? r : null;
      send.hidden = !result;
      if (next) next.hidden = !result;
    },
  };
}
