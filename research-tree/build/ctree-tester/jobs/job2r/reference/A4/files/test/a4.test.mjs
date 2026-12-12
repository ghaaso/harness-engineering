import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const Mustache = require('../lib/index.js');
const code = (fn) => { try { fn(); return null; } catch (e) { return [e.code, e.message, e.line, e.column]; } };

test('strict mode', () => {
  assert.throws(() => Mustache.render('{{a}}', {}, undefined, { strict: true }), (e) => e.code === 'UNDEFINED_VARIABLE');
  assert.strictEqual(Mustache.render('{{a}}', {}), '');
});
test('strict object form', () => {
  assert.deepStrictEqual(code(() => Mustache.render('x\n {{#a}}{{/a}}', {}, undefined, { strict: { sections: true } })), ['UNDEFINED_SECTION', 'mustache: undefined section "a"', 2, 2]);
  assert.deepStrictEqual(code(() => Mustache.render('{{>p}}', {}, {}, { strict: { partials: true } })), ['MISSING_PARTIAL', 'mustache: missing partial "p"', 1, 1]);
  assert.strictEqual(Mustache.render('{{a.b}}', {}, undefined, { strict: { ignore: ['a.*'] } }), '');
});
test('a filter runs once', () => {
  let n = 0;
  Mustache.registry.filters.count = (v) => { n += 1; return v; };
  Mustache.render('{{ a | count }}', { a: 1 }, undefined, { strict: true });
  assert.strictEqual(n, 1);
  delete Mustache.registry.filters.count;
});
test('problems lists them all', () => {
  assert.deepStrictEqual(Mustache.problems('{{a}}\n{{b}}', {}), [{ code: 'UNDEFINED_VARIABLE', name: 'a', line: 1, column: 1 }, { code: 'UNDEFINED_VARIABLE', name: 'b', line: 2, column: 1 }]);
});
