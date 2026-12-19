import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const run = (config, view = {}, template = 'x') => { try { M.render(template, view, undefined, config); return 'ok'; } catch (e) { return [e.code, e.problems]; } };
      const required = ['a', { name: 'n', type: 'number' }, { oneOf: ['x', 'y'] }, 'b'];
      t.eq('all the problems, in order', run({ required, requiredAll: true }, { n: '5' }), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'a' }, { code: 'WRONG_TYPE', name: 'n' }, { code: 'MISSING_ONE_OF', name: 'x,y' }, { code: 'MISSING_VARIABLE', name: 'b' }]]);
      t.eq('the error is the first problem, others are not listed without the flag', run({ required }, { n: '5' }), ['MISSING_VARIABLE', undefined]);
      t.eq('requiredAll false', run({ required, requiredAll: false }, {}), ['MISSING_VARIABLE', undefined]);
      t.eq('a render with nothing wrong', run({ required: ['a'], requiredAll: true }, { a: 1 }), 'ok');
      t.eq('the first problem decides the code', run({ required: [{ name: 'n', type: 'number' }, 'a'], requiredAll: true }, { n: 'x' })[0], 'WRONG_TYPE');
      const tpl = '{{a}} {{{b}}} {{c | trim}} {{& d}} {{#s}}{{inner}}{{/s}} {{.}}';
      t.eq('requiredFromTemplate', run({ requiredFromTemplate: true, requiredAll: true }, { a: 1 }, tpl), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'b' }, { code: 'MISSING_VARIABLE', name: 'c' }, { code: 'MISSING_VARIABLE', name: 'd' }]]);
      t.eq('explicit entries come first', run({ required: ['z'], requiredFromTemplate: true, requiredAll: true }, { a: 1, b: 1, c: 1 }, tpl), ['MISSING_VARIABLE', [
        { code: 'MISSING_VARIABLE', name: 'z' }, { code: 'MISSING_VARIABLE', name: 'd' }]]);
      t.eq('everything there', run({ requiredFromTemplate: true }, { a: 1, b: 1, c: 1, d: 1 }, tpl), 'ok');
      t.eq('a dotted name', run({ requiredFromTemplate: true, requiredAll: true }, { u: {} }, '{{u.name}}'), ['MISSING_VARIABLE', [{ code: 'MISSING_VARIABLE', name: 'u.name' }]]);
      t.eq('other delimiters', run({ requiredFromTemplate: true, tags: ['<%', '%>'], requiredAll: true }, {}, '<%a%>{{b}}'), ['MISSING_VARIABLE', [{ code: 'MISSING_VARIABLE', name: 'a' }]]);
      t.eq('false is off', run({ requiredFromTemplate: false }, {}, '{{a}}'), 'ok');
      t.eq('the same name twice is one problem', run({ requiredFromTemplate: true, requiredAll: true }, {}, '{{a}}{{a}}')[1].length, 1);
      const bad = (config) => { try { M.render('x', {}, undefined, config); return 'ok'; } catch (e) { return [e.code, e.message]; } };
      t.eq('requiredAll must be a boolean', bad({ requiredAll: 'yes' }), ['INVALID_OPTION', 'mustache: requiredAll must be true or false']);
      t.eq('requiredFromTemplate must be a boolean', bad({ requiredFromTemplate: 1 }), ['INVALID_OPTION', 'mustache: requiredFromTemplate must be true or false']);
      t.eq('the entries are checked first', bad({ required: 'a', requiredAll: 'yes' }), ['INVALID_OPTION', 'mustache: required must be an array of names']);
      t.eq('requiredAll before requiredFromTemplate', bad({ requiredAll: 'yes', requiredFromTemplate: 1 }), ['INVALID_OPTION', 'mustache: requiredAll must be true or false']);
      t.eq('names of the template', M.variablesOf('{{a}}{{{b | trim}}}{{#c}}{{d}}{{/c}}{{a}}{{& e}}{{>p}}{{! f }}{{.}}{{^g}}{{h}}{{/g}}'), ['a', 'b', 'e']);
      t.eq('with filters left off', M.variablesOf('{{ a.b | trim | upper }}'), ['a.b']);
      t.eq('with tags', M.variablesOf('<%a%>{{b}}', ['<%', '%>']), ['a']);
      t.eq('no variables', M.variablesOf('text'), []);
      t.thrown('a template that does not parse', () => M.variablesOf('{{a'), (e) => e.code === 'UNCLOSED_TAG');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
