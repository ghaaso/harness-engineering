import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t) => {
      const f = (name, v) => M.render('{{{ v | ' + name + ' }}}', { v });
      t.is('camel', () => f('camel', 'hello big-world_x'), 'helloBigWorldX');
      t.is('camel from capitals', () => f('camel', 'Hello World'), 'helloWorld');
      t.is('camel keeps word borders', () => f('camel', 'helloWorld'), 'helloWorld');
      t.is('camel upper', () => f('camel upper', 'hello big'), 'HelloBig');
      t.is('camel of nothing', () => f('camel', ''), '');
      t.is('snake', () => f('snake', 'HTMLParser v2'), 'html_parser_v_2');
      t.is('snake from camel', () => f('snake', 'helloWorld'), 'hello_world');
      t.is('snake trims separators', () => f('snake', '--a--b--'), 'a_b');
      t.is('kebab', () => f('kebab', 'Hello World 42'), 'hello-world-42');
      t.is('kebab drops non-ASCII letters', () => f('kebab', 'caf\u00e9 au lait'), 'caf-au-lait');
      t.is('constant', () => f('constant', 'helloWorld x'), 'HELLO_WORLD_X');
      t.is('words', () => f('words', 'a--b  c'), 'a b c');
      t.is('title', () => f('title', 'the  lord OF rings'), 'The  Lord Of Rings');
      t.is('title of nothing', () => f('title', ''), '');
      t.eq('Mustache.words', M.words('XMLHttp2Request'), ['XML', 'Http', '2', 'Request']);
      t.eq('Mustache.words of a number', M.words(12), ['12']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
