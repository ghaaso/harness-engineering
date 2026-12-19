import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const { registry } = Mustache;

test('trim filter', () => {
  assert.strictEqual(Mustache.render('[{{ n | trim }}]', { n: '  x ' }), '[x]');
  assert.strictEqual(Mustache.render('[{{n|trim}}]', { n: '  x ' }), '[x]');
});
test('quoted filter arguments', () => {
  registry.defineFilter('args', (v, ...a) => JSON.stringify(a), { replace: true });
  assert.strictEqual(Mustache.render('{{{ n | args "a b" c "" }}}', { n: 1 }), '["a b","c",""]');
  assert.strictEqual(Mustache.render('{{{ n | args "x|y" | trim }}}', { n: 1 }), '["x|y"]');
  assert.throws(() => Mustache.render('{{ n | args "open }}', { n: 1 }), /unterminated quote/);
  delete registry.filters.args;
});
test('define and names', () => {
  assert.strictEqual(registry.defineFilter('twice', (v) => v + v), registry);
  assert.throws(() => registry.defineFilter('twice', (v) => v), /already defined/);
  assert.throws(() => registry.defineFilter('bad name', (v) => v), /invalid filter name/);
  assert.throws(() => registry.defineMode('m', 5), /must be a function/);
  assert.ok(registry.filterNames().includes('twice'));
  assert.ok(registry.modeNames().includes('html'));
  delete registry.filters.twice;
});
test('own names only', () => {
  assert.throws(() => Mustache.render('{{ n | constructor }}', { n: 1 }), /unknown filter "constructor"/);
  assert.throws(() => Mustache.render('a', {}, undefined, { mode: 'toString' }), /unknown mode "toString"/);
});
test('unknown mode throws', () => {
  assert.throws(() => Mustache.render('a', {}, {}, { mode: 'nope' }), /unknown mode/);
});
test('hooks run', () => {
  const hook = (ctx) => { ctx.output += '!'; };
  registry.hooks.afterRender.push(hook);
  assert.strictEqual(Mustache.render('a', {}), 'a!');
  registry.hooks.afterRender.pop();
});
