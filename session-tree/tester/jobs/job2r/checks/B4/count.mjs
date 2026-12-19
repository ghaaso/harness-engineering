import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      t.eq('no tags', M.depthOf('x{{a}}'), 0);
      t.eq('a section', M.depthOf('{{#a}}{{/a}}'), 1);
      t.eq('an inverted section', M.depthOf('{{^a}}{{/a}}'), 1);
      t.eq('three levels', M.depthOf('{{#a}}{{^b}}{{#c}}{{/c}}{{/b}}{{/a}}'), 3);
      t.eq('the deepest of siblings', M.depthOf('{{#a}}{{/a}}{{#b}}{{#c}}{{/c}}{{/b}}{{#d}}{{/d}}'), 2);
      t.eq('a partial tag', M.depthOf('{{>p}}'), 1);
      t.eq('a partial in a section', M.depthOf('{{#a}}{{>p}}{{/a}}'), 2);
      t.eq('other tags are not levels', M.depthOf('{{#a}}{{x}}{{{y}}}{{! c }}{{/a}}'), 1);
      t.eq('with tags', M.depthOf('<%#a%><%#b%><%/b%><%/a%>', ['<%', '%>']), 2);
      t.thrown('a template that does not parse', () => M.depthOf('{{#a}}'), (e) => e.code === 'UNCLOSED_SECTION');
      const lambda = { f() { return (text, render) => render(text); }, a: true };
      t.is('a lambda section and the sections it renders', () => M.render('{{#f}}{{#a}}x{{/a}}{{/f}}', lambda, undefined, { maxDepth: { total: 2 } }), 'x');
      t.thrown('are counted together', () => M.render('{{#f}}{{#a}}x{{/a}}{{/f}}', lambda, undefined, { maxDepth: { total: 1 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      const deep = '{{#a}}{{#a}}{{#a}}x{{/a}}{{/a}}{{/a}}';
      t.thrown('over the limit', () => M.render(deep, { a: true }, undefined, { maxDepth: { total: 2 } }), (e) => e.code === 'DEPTH_EXCEEDED');
      t.is('the count starts again after an error', () => M.render(deep, { a: true }, undefined, { maxDepth: { total: 3 } }), 'x');
      t.thrown('a recursive partial', () => M.render('{{>r}}', {}, { r: '{{>r}}' }, { maxDepth: { total: 4 } }), (e) => e.code === 'DEPTH_EXCEEDED' && e.depth === 5);
      t.is('and again after a recursive one', () => M.render('{{#a}}x{{/a}}', { a: true }, undefined, { maxDepth: { total: 1 } }), 'x');
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
