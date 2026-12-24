// tool-memory.js — what this browser remembers about the tools: recent and
// pinned tools, each tool's last settings, and saved recipes. localStorage
// only; nothing here is ever sent anywhere.
//
// Never stored: text or files the user puts into a tool. Callers pass
// `settings` made only of choices (see tool-settings in tool-next.js).

const KEYS = {
  recent: 'gizza.tools.recent',
  pins: 'gizza.tools.pins',
  settings: 'gizza.tools.settings',
  recipes: 'gizza.tools.recipes',
};
const MAX_RECENT = 12;
const MAX_SETTINGS = 60;
const MAX_RECIPES = 50;
/** Dispatched on window after a change here or in another tab. */
export const MEMORY_EVENT = 'gizza-memory';

const isSlug = (s) => typeof s === 'string' && /^[a-z0-9][a-z0-9-]{0,99}$/.test(s);

function read(key, fallback, valid) {
  try {
    const v = JSON.parse(globalThis.localStorage.getItem(key));
    return valid(v) ? v : fallback;
  } catch {
    return fallback; // absent, corrupt, or storage blocked
  }
}

function write(key, value) {
  try {
    globalThis.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    return false; // private mode or full: the site works without memory
  }
  if (typeof window !== 'undefined') window.dispatchEvent(new Event(MEMORY_EVENT));
  return true;
}

if (typeof window !== 'undefined' && window.addEventListener) {
  window.addEventListener('storage', (e) => {
    if (e.key === null || Object.values(KEYS).includes(e.key)) window.dispatchEvent(new Event(MEMORY_EVENT));
  });
}

export const recentTools = () => read(KEYS.recent, [], Array.isArray).filter(isSlug);
export function noteTool(slug) {
  if (!isSlug(slug)) return;
  write(KEYS.recent, [slug, ...recentTools().filter((s) => s !== slug)].slice(0, MAX_RECENT));
}
export const clearRecent = () => write(KEYS.recent, []);

export const pinnedTools = () => read(KEYS.pins, [], Array.isArray).filter(isSlug);
export const isPinned = (slug) => pinnedTools().includes(slug);
export function togglePin(slug) {
  if (!isSlug(slug)) return false;
  const pins = pinnedTools();
  const on = !pins.includes(slug);
  write(KEYS.pins, on ? [...pins, slug] : pins.filter((s) => s !== slug));
  return on;
}

const isMap = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
export const toolSettings = (slug) => {
  const all = read(KEYS.settings, {}, isMap);
  return Object.hasOwn(all, slug) && isMap(all[slug]) ? all[slug] : {};
};
export function saveToolSettings(slug, settings) {
  if (!isSlug(slug)) return;
  const { [slug]: _old, ...rest } = read(KEYS.settings, {}, isMap);
  // Newest last, so the oldest fall off first.
  const kept = Object.entries(rest).slice(-(MAX_SETTINGS - 1));
  if (Object.keys(settings).length) kept.push([slug, settings]);
  write(KEYS.settings, Object.fromEntries(kept));
}

const isStep = (s) => isMap(s) && isSlug(s.slug) && isMap(s.settings);
export const isRecipe = (r) =>
  isMap(r) && typeof r.id === 'string' && typeof r.name === 'string' &&
  Array.isArray(r.steps) && r.steps.length > 1 && r.steps.every(isStep);
export const recipes = () => read(KEYS.recipes, [], Array.isArray).filter(isRecipe);
export function saveRecipe(name, steps) {
  const recipe = {
    id: `r${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`,
    name: String(name).trim().slice(0, 60) || 'My recipe',
    steps,
  };
  if (!isRecipe(recipe)) return null;
  return write(KEYS.recipes, [recipe, ...recipes()].slice(0, MAX_RECIPES)) ? recipe : null;
}
export const deleteRecipe = (id) => write(KEYS.recipes, recipes().filter((r) => r.id !== id));
