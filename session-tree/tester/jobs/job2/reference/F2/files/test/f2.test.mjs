import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');

test('trim filter', () => {
  assert.strictEqual(Mustache.render('[{{ n | trim }}]', { n: '  x ' }), '[x]');
});
test('unknown mode throws', () => {
  assert.throws(() => Mustache.render('a', {}, {}, { mode: 'nope' }), /unknown mode/);
});
test('hooks run', () => {
  const hook = (ctx) => { ctx.output += '!'; };
  Mustache.registry.hooks.afterRender.push(hook);
  assert.strictEqual(Mustache.render('a', {}), 'a!');
  Mustache.registry.hooks.afterRender.pop();
});
