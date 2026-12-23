import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';

const store = new Map();
globalThis.localStorage = {
  getItem: (k) => (store.has(k) ? store.get(k) : null),
  setItem: (k, v) => store.set(k, String(v)),
};
const m = await import('../tools/generator/assets/runtime/tool-memory.js');
beforeEach(() => store.clear());

test('recent tools: newest first, no repeats, capped', () => {
  for (let i = 0; i < 20; i++) m.noteTool(`tool-${i}`);
  m.noteTool('tool-15');
  assert.equal(m.recentTools().length, 12);
  assert.deepEqual(m.recentTools().slice(0, 2), ['tool-15', 'tool-19']);
});

test('pins toggle and keep their order', () => {
  assert.equal(m.togglePin('b'), true);
  assert.equal(m.togglePin('a'), true);
  assert.deepEqual(m.pinnedTools(), ['b', 'a']);
  assert.equal(m.togglePin('b'), false);
  assert.deepEqual(m.pinnedTools(), ['a']);
});

test('settings are per tool, and empty settings forget the tool', () => {
  m.saveToolSettings('a', { indent: '4' });
  m.saveToolSettings('b', { x: '1' });
  assert.deepEqual(m.toolSettings('a'), { indent: '4' });
  m.saveToolSettings('a', {});
  assert.deepEqual(m.toolSettings('a'), {});
  assert.deepEqual(m.toolSettings('b'), { x: '1' });
  assert.deepEqual(m.toolSettings('constructor'), {});
});

test('corrupt or foreign values are ignored', () => {
  store.set('gizza.tools.recent', '{"a":1}');
  store.set('gizza.tools.pins', '["ok","../../evil",5]');
  store.set('gizza.tools.recipes', '[{"id":"x"}]');
  assert.deepEqual(m.recentTools(), []);
  assert.deepEqual(m.pinnedTools(), ['ok']);
  assert.deepEqual(m.recipes(), []);
});

test('recipes need two steps, and can be deleted', () => {
  assert.equal(m.saveRecipe('one', [{ slug: 'a', settings: {} }]), null);
  const r = m.saveRecipe('  ', [{ slug: 'a', settings: {} }, { slug: 'b', settings: { x: '1' } }]);
  assert.equal(r.name, 'My recipe');
  assert.equal(m.recipes()[0].steps[1].settings.x, '1');
  m.deleteRecipe(r.id);
  assert.deepEqual(m.recipes(), []);
});

test('blocked storage never throws', () => {
  const real = globalThis.localStorage;
  globalThis.localStorage = { getItem() { throw new Error('no'); }, setItem() { throw new Error('no'); } };
  try {
    m.noteTool('a');
    assert.deepEqual(m.recentTools(), []);
    assert.equal(m.saveRecipe('r', [{ slug: 'a', settings: {} }, { slug: 'b', settings: {} }]), null);
  } finally {
    globalThis.localStorage = real;
  }
});
