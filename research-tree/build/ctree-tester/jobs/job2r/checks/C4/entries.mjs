import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const at = (required, view = {}) => { try { M.render('x', view, undefined, { required }); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      const wrong = (type, value) => at([{ name: 'v', type }], { v: value });
      t.eq('number given a string', wrong('number', '5'), ['WRONG_TYPE', 'mustache: required variable "v" must be a number']);
      t.eq('string given a number', wrong('string', 5), ['WRONG_TYPE', 'mustache: required variable "v" must be a string']);
      t.eq('boolean given a word', wrong('boolean', 'x'), ['WRONG_TYPE', 'mustache: required variable "v" must be a boolean']);
      t.eq('array given an object', wrong('array', {}), ['WRONG_TYPE', 'mustache: required variable "v" must be an array']);
      t.eq('object given an array', wrong('object', []), ['WRONG_TYPE', 'mustache: required variable "v" must be an object']);
      for (const [type, value] of [['number', 0], ['string', ''], ['boolean', false], ['array', []], ['object', {}]]) t.eq('right ' + type, wrong(type, value), 'ok');
      t.eq('a name without a type', at([{ name: 'a' }], {})[0], 'MISSING_VARIABLE');
      t.eq('a name that is there', at([{ name: 'a' }], { a: 0 }), 'ok');
      t.eq('the dotted name of an entry', at([{ name: 'u.n', type: 'number' }], { u: { n: 1 } }), 'ok');
      t.eq('optional and missing', at([{ name: 'a', type: 'number', optional: true }], {}), 'ok');
      t.eq('optional and present, wrong', at([{ name: 'a', type: 'number', optional: true }], { a: 'x' })[0], 'WRONG_TYPE');
      t.eq('optional false', at([{ name: 'a', optional: false }], {})[0], 'MISSING_VARIABLE');
      t.eq('one of, none there', at([{ oneOf: ['a', 'b'] }], {}), ['MISSING_ONE_OF', 'mustache: one of "a", "b" is required']);
      t.eq('one of, the second there', at([{ oneOf: ['a', 'b'] }], { b: 1 }), 'ok');
      t.eq('one of, falsy values are there', at([{ oneOf: ['a', 'b', 'c'] }], { c: false }), 'ok');
      t.eq('one of, three names', at([{ oneOf: ['a', 'b', 'c'] }], {})[1], 'mustache: one of "a", "b", "c" is required');
      t.eq('entries in order', at(['a', { name: 'b', type: 'number' }, { oneOf: ['x', 'y'] }], { a: 1, b: 'q' }), ['WRONG_TYPE', 'mustache: required variable "b" must be a number']);
      t.eq('a plain name first', at(['a', { name: 'b', type: 'number' }], { b: 'q' })[0], 'MISSING_VARIABLE');
      const bad = (required) => at(required);
      t.eq('an entry that is not a name or an object', bad([5]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('an array entry', bad([['a']]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('a null entry', bad([null]), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('unknown key', bad([{ name: 'a', must: 1 }]), ['INVALID_OPTION', 'mustache: unknown required entry key "must"']);
      t.eq('no name', bad([{ type: 'number' }]), ['INVALID_OPTION', 'mustache: required entry needs a name']);
      t.eq('empty name', bad([{ name: '' }]), ['INVALID_OPTION', 'mustache: required entry needs a name']);
      t.eq('unknown type', bad([{ name: 'x', type: 'date' }]), ['INVALID_OPTION', 'mustache: invalid type "date" for required variable "x"']);
      t.eq('an inherited name is no type', bad([{ name: 'x', type: 'toString' }]), ['INVALID_OPTION', 'mustache: invalid type "toString" for required variable "x"']);
      t.eq('optional not a boolean', bad([{ name: 'x', optional: 'yes' }]), ['INVALID_OPTION', 'mustache: required entry "optional" must be true or false']);
      t.eq('one of with one name', bad([{ oneOf: ['a'] }]), ['INVALID_OPTION', 'mustache: oneOf needs at least two names']);
      t.eq('one of with numbers', bad([{ oneOf: ['a', 1] }]), ['INVALID_OPTION', 'mustache: oneOf needs at least two names']);
      t.eq('one of with a type', bad([{ oneOf: ['a', 'b'], type: 'number' }]), ['INVALID_OPTION', 'mustache: oneOf cannot be combined with other keys']);
      t.eq('the entries are checked before the values', at([{ name: 'a', type: 'date' }, 'b'], { a: 1, b: 1 })[0], 'INVALID_OPTION');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
