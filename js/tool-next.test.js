import { test } from 'node:test';
import assert from 'node:assert/strict';
import { accepts, changedFields, isRemembered, isSetting, primaryField } from '../tools/generator/assets/runtime/tool-next.js';
import { batchName } from '../tools/generator/assets/runtime/tool-batch.js';
import { handoffId } from '../tools/generator/assets/runtime/tool-handoff.js';

// A page is {id: element-like}; inputs mirror window.GIZZA_TOOL.
const page = (...fields) => {
  const els = {};
  const inputs = fields.map(([name, tagName, type, value, source = 'field']) => {
    els[`in-${name}`] = { tagName, type, value, checked: value === true };
    return { name, source, elementId: `in-${name}` };
  });
  return { cfg: { inputs }, el: (id) => els[id] };
};

test('pasted content goes to the big text box, even when a choice comes first', () => {
  const { cfg, el } = page(['mode', 'SELECT', 'select-one', 'a'], ['command', 'TEXTAREA', 'textarea', '']);
  assert.equal(primaryField(cfg, el).name, 'command');
});

test('file tools have no text target', () => {
  const { cfg, el } = page(['image', 'INPUT', 'file', '', 'file'], ['color', 'INPUT', 'text', '']);
  assert.equal(primaryField(cfg, el), null);
});

test('a calculator\'s numbers are content, a converter\'s are settings', () => {
  const calc = page(['price', 'INPUT', 'number', '300000']);
  assert.ok(!isSetting(calc.cfg, calc.cfg.inputs[0], calc.el('in-price'), calc.el));
  const fmt = page(['json', 'TEXTAREA', 'textarea', ''], ['indent', 'INPUT', 'number', '2']);
  assert.ok(isSetting(fmt.cfg, fmt.cfg.inputs[1], fmt.el('in-indent'), fmt.el));
  assert.ok(!isSetting(fmt.cfg, fmt.cfg.inputs[0], fmt.el('in-json'), fmt.el));
});

test('typed text and secrets are never settings', () => {
  const p = page(['text', 'TEXTAREA', 'textarea', ''], ['api_key', 'SELECT', 'select-one', 'x'], ['note', 'INPUT', 'text', 'hi']);
  for (const i of p.cfg.inputs) assert.ok(!isSetting(p.cfg, i, p.el(i.elementId), p.el), i.name);
});

test('only fields changed from their default are kept', () => {
  const p = page(['a', 'SELECT', 'select-one', 'x'], ['b', 'INPUT', 'checkbox', true], ['c', 'SELECT', 'select-one', 'same']);
  assert.deepEqual(changedFields(p.cfg, { a: 'y', b: 'false', c: 'same' }, () => true, p.el), { a: 'x', b: 'true' });
});

test('accept lists: wildcard, exact type and extension', () => {
  const png = { name: 'A.PNG', type: 'image/png' };
  assert.ok(accepts('image/*', png));
  assert.ok(accepts('image/jpeg, .png', png));
  assert.ok(!accepts('video/*', png));
  assert.ok(!accepts('text', png));
  assert.ok(!accepts('', png));
});

test('batch results keep their source name', () => {
  assert.equal(batchName('my.photo.png', 'output.jpg'), 'my.photo.jpg');
  assert.equal(batchName('clip', 'output.mp4'), 'clip.mp4');
});

test('only a well-formed fragment names a handoff', () => {
  assert.equal(handoffId('#in=0123456789abcdef01234567'), '0123456789abcdef01234567');
  assert.equal(handoffId('#in=<script>'), null);
  assert.equal(handoffId('#about'), null);
});

test('a usual quality is remembered; where one video was cut is not', () => {
  const p = page(['video', 'INPUT', 'file', '', 'file'], ['quality', 'INPUT', 'number', '60'], ['start', 'INPUT', 'number', '30'],
    ['fade_in', 'INPUT', 'number', '3'], ['format', 'SELECT', 'select-one', 'mp3']);
  const kept = (name, fallback) => {
    const i = p.cfg.inputs.find((x) => x.name === name);
    return isRemembered(p.cfg, i, p.el(i.elementId), fallback, p.el);
  };
  assert.ok(kept('quality', '80'));
  assert.ok(!kept('start', '0'));
  assert.ok(!kept('fade_in', '')); // no usual value
  assert.ok(kept('format', ''));
});
