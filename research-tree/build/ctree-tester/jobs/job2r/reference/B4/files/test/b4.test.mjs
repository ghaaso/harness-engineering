import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const r = (tpl, v, p, maxDepth) => Mustache.render(tpl, v, p, { maxDepth });
const caught = (fn) => { try { fn(); } catch (e) { return e; } return null; };

test('limit', () => {
  assert.strictEqual(r('{{#a}}{{#b}}x{{/b}}{{/a}}', { a: { b: 1 } }, undefined, 2), 'x');
  assert.strictEqual(caught(() => r('{{#a}}{{#b}}x{{/b}}{{/a}}', { a: { b: 1 } }, undefined, 1)).code, 'DEPTH_EXCEEDED');
  assert.strictEqual(caught(() => r('x', {}, undefined, 0)).code, 'INVALID_OPTION');
});
test('object form', () => {
  const e = caught(() => r('{{#a}}{{#b}}x{{/b}}{{/a}}', { a: { b: 1 } }, undefined, { sections: 1 }));
  assert.deepStrictEqual([e.code, e.message, e.kind, e.tag, e.limit, e.depth], ['DEPTH_EXCEEDED', 'mustache: sections nested deeper than 1', 'section', 'b', 1, 2]);
  assert.strictEqual(r('{{^a}}{{^b}}x{{/b}}{{/a}}', {}, undefined, { total: 1 }), 'x');
  assert.strictEqual(caught(() => r('{{^a}}{{^b}}x{{/b}}{{/a}}', {}, undefined, { total: 1, inverted: true })).code, 'DEPTH_EXCEEDED');
});
test('depthOf', () => {
  assert.strictEqual(Mustache.depthOf('{{#a}}{{>p}}{{/a}}{{^b}}{{/b}}'), 2);
  assert.strictEqual(Mustache.depthOf('x'), 0);
});
