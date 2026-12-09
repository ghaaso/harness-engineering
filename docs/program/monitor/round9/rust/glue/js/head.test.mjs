// node --test glue/js/head.test.mjs : the head of the served page with the screens loaded (ts-F7; finding B3). Logic only, no
// browser: the page's own markup, its rule for the screens head and its failure chip are read from front/index.html.
// With screens.js loaded the head holds one Now, no All sessions/Hooks switch, no Narrower, no Jump, and no letter code
// made from a session tag; the old controls stay in the markup for a page opened without screens.js.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const Screens = createRequire(import.meta.url)('./screens.js');
const HERE = path.dirname(fileURLToPath(import.meta.url));
const html = fs.readFileSync(path.join(HERE, '../../app/src-tauri/front/index.html'), 'utf8');
const head = html.slice(html.indexOf('<div id="head">'), html.indexOf('<div id="mid">'));

// the ids the page hides once the screens head is drawn: `body.scr-head #x { display: none }` rules
function hiddenIds() {
  const ids = new Set();
  for (const m of html.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{\s*display:\s*none;?\s*\}/g)) {
    for (const sel of m[1].split(',')) {
      const s = sel.trim().match(/^body\.scr-head\s+#([\w-]+)$/);
      if (s) ids.add(s[1]);
    }
  }
  return ids;
}
// the head's markup without the elements hidden while the screens head is there
function visibleHead() {
  let rest = head;
  for (const id of hiddenIds()) {
    const m = rest.match(new RegExp('<(span|div|button|nav)\\b[^>]*id="' + id + '"[^>]*>'));
    if (!m) continue;
    const start = rest.indexOf(m[0]);
    if (m[1] === 'button') {
      rest = rest.slice(0, start) + rest.slice(rest.indexOf('</button>', start) + 9);
    } else {
      let depth = 0, end = start;
      const re = new RegExp('<(/?)' + m[1] + '\\b[^>]*>', 'g');
      re.lastIndex = start;
      for (let t; (t = re.exec(rest)); ) {
        depth += t[1] ? -1 : 1;
        if (depth === 0) { end = re.lastIndex; break; }
      }
      rest = rest.slice(0, start) + rest.slice(end);
    }
  }
  return rest;
}

test('the page marks itself as having the screens head once screens.js is loaded', () => {
  assert.ok(html.includes('src="/wasm/screens.js"'));
  assert.match(html, /document\.body\.classList\.add\('scr-head'\)/);
});

test('with the screens head: one Now, no All sessions/Hooks switch, no Narrower, no Jump', () => {
  const v = visibleHead();
  const buttons = [...v.matchAll(/<button\b[^>]*>([\s\S]*?)<\/button>/g)].map((b) => b[1].replace(/<[^>]*>/g, '').trim());
  const fromScreens = [...Screens.HEAD, ...Screens.END].map((b) => b.label);
  assert.equal([...buttons, ...fromScreens].filter((t) => t === 'Now').length, 1, 'one visible Now');
  for (const word of ['All sessions', 'Hooks', 'History', 'Jump']) assert.ok(!buttons.some((t) => t.startsWith(word)), word + ' is not drawn');
  assert.ok(!/id="narrower"|Narrower/.test(v), 'no Narrower');
  assert.ok(!/id="(views|pages|jumpb|clock)"/.test(v), 'no old switch or clock');
  assert.ok(fromScreens.includes('Hand over'), 'the screens head carries Hand over');
});

test('the failure chip names sessions by title, never by tag', () => {
  const src = html.match(/function failFacts\(\) \{[\s\S]*?\n  \}\n/);
  assert.ok(src, 'failFacts is in the page');
  const ctx = {
    booted: true,
    G: { input: () => ({ failures: { items: [{ part: 'tier', tag: 'STRM' }, { part: 'tier', tag: 'MMSA' }, { part: 'win', tag: 'STRM' }] }, scope: {} }) },
    D: { partById: { tier: { name: 'Tier hook' }, win: { name: 'Window ceiling' } } },
    sessOf: (t) => ({ STRM: { name: 'Stream the screens' }, MMSA: { name: 'Mend the arrows' } })[t]
  };
  vm.runInNewContext(src[0] + ';out = failFacts();', ctx);
  assert.equal(ctx.out.text, 'Tier hook, Window ceiling failed on Stream the screens, Mend the arrows');
  assert.ok(!/\b[A-Z]{2,5}\b/.test(ctx.out.text), 'no word of 2 to 5 capitals');
  assert.deepEqual(JSON.parse(JSON.stringify(ctx.out.pairs[0])), ['STRM', 'tier'], 'the chip still opens the failure by its tag');
});

// ts-R4: Find is a button of the screens head, and no head rule at 1150 or 1000 px takes the head's end away
test('Find is reachable from the head at every width: a button of the screens head, no rule hides its holder', () => {
  assert.ok([...Screens.HEAD, ...Screens.END].some((b) => b.screen === 'find' && b.label === 'Find'), 'the head carries Find');
  assert.ok(html.includes('id="screensEnd"'), 'the holder is in the head');
  const css = html.slice(0, html.indexOf('</style>')).replace(/\/\*[\s\S]*?\*\//g, '');
  for (const m of css.matchAll(/@media \(max-width: (\d+)px\) \{([\s\S]*?)\n\}/g)) {
    for (const r of m[2].matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
      if (/#right\b|#screensEnd\b|#screens\b/.test(r[1]) && /display:\s*none/.test(r[2])) assert.fail('hidden at ' + m[1] + ' px: ' + r[1].trim());
    }
  }
  assert.match(css, /#screens, #screensEnd \{[^}]*flex-wrap: wrap/, 'it wraps inside the head and keeps a size');
  assert.match(css, /#screensEnd \.scr \{/, 'its buttons have a rule');
});
