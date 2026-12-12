import test from 'node:test';
import assert from 'node:assert';
import { createRequire } from 'node:module';
const Mustache = createRequire(import.meta.url)('../lib/index.js');
const f = (name, v, ...args) => Mustache.render('{{{ v | ' + name + ' ' + args.join(' ') + ' }}}', { v });

test('case filters', () => {
  assert.strictEqual(f('upper', 'ab'), 'AB');
  assert.strictEqual(f('lower', 'AB'), 'ab');
  assert.strictEqual(f('capitalize', 'hELLO'), 'Hello');
});
test('word filters', () => {
  assert.strictEqual(f('camel', 'hello big-world_x'), 'helloBigWorldX');
  assert.strictEqual(f('camel', 'hello big', 'upper'), 'HelloBig');
  assert.strictEqual(f('snake', 'HTMLParser v2'), 'html_parser_v_2');
  assert.strictEqual(f('title', 'the  lord OF rings'), 'The  Lord Of Rings');
  assert.deepStrictEqual(Mustache.words('caf\u00e9 au'), ['caf', 'au']);
});
