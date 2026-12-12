import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const r = (t, v = {}, c) => Mustache.render(t, v, undefined, c);
const code = (fn) => { try { fn(); return null; } catch (e) { return e.code; } };

test('repeat', () => {
  assert.strictEqual(r('{{#repeat 3}}ab{{/repeat}}'), 'ababab');
  assert.strictEqual(r('{{#repeat 2}}\nL\n{{/repeat}}'), 'L\nL\n');
  assert.strictEqual(r('{{#repeats}}x{{/repeats}}', { repeats: [1, 2] }), 'xx');
});
test('count from a name, loop variables, separator', () => {
  assert.strictEqual(r('{{#repeat n}}{{@number}}/{{@count}}{{/repeat}}', { n: 2 }), '1/22/2');
  assert.strictEqual(r('{{#repeat 3 sep=", "}}{{@index}}{{/repeat}}', {}), '0, 1, 2');
  assert.strictEqual(r('{{#repeat 3}}{{#@first}}F{{/@first}}{{#@last}}L{{/@last}}.{{/repeat}}'), 'F..L.');
});
test('errors', () => {
  assert.strictEqual(code(() => r('{{#repeat n}}{{/repeat}}', { n: -1 })), 'INVALID_REPEAT');
  assert.strictEqual(code(() => r('{{#repeat 1001}}{{/repeat}}')), 'REPEAT_LIMIT');
  assert.strictEqual(code(() => r('{{#repeat 1}}{{#repeat 1}}{{/repeat}}{{/repeat}}')), 'NESTED_REPEAT');
  assert.strictEqual(code(() => r('x', {}, { maxRepeat: 0 })), 'INVALID_OPTION');
});
