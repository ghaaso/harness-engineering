// The page must parse: every inline script of front/index.html and every script it loads
// (served from front/ or, for /wasm/NAME.js, from glue/js/NAME.js) compiles with vm.Script.
// All are classic scripts (no type="module" in the page), so vm.Script is the right compiler.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const front = path.resolve(here, '../../app/src-tauri/front');
const html = fs.readFileSync(path.join(front, 'index.html'), 'utf8');
const tags = [...html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi)];

test('the page has script blocks', () => assert.ok(tags.length > 0));

test('no script of the page is a module (so vm.Script is the right compiler)', () => {
  for (const t of tags) assert.ok(!/type\s*=\s*["']?module/i.test(t[1]), 'module script: ' + t[1]);
});

tags.forEach((t, i) => {
  const src = /\bsrc\s*=\s*["']([^"']+)["']/i.exec(t[1]);
  if (!src) {
    test('inline script block ' + i + ' parses', () => {
      assert.doesNotThrow(() => new vm.Script(t[2], { filename: 'index.html#inline' + i }));
    });
    return;
  }
  const url = src[1];
  test('script ' + url + ' parses', () => {
    const rel = url.replace(/^\//, '');
    const candidates = [path.join(front, rel)];
    if (rel.startsWith('wasm/')) candidates.push(path.join(here, rel.slice(5)));
    const file = candidates.find((f) => fs.existsSync(f));
    assert.ok(file, 'script not found in front/ or glue/js/: ' + url);
    assert.doesNotThrow(() => new vm.Script(fs.readFileSync(file, 'utf8'), { filename: file }));
  });
});

test('no style rule for a class the page script puts on body also sets the head buttons\' size (ts-R1, B1)', () => {
  const script = tags.map((t) => t[2]).join('\n');
  const classes = new Set();
  for (const m of script.matchAll(/document\.body\.classList\.add\(([^)]*)\)/g)) {
    for (const c of m[1].matchAll(/['"]([\w-]+)['"]/g)) classes.add(c[1]);
  }
  assert.ok(classes.size > 0, 'the page puts no class on body');
  const css = [...html.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)].map((s) => s[1]).join('\n');
  for (const c of classes) {
    for (const r of css.matchAll(/(^|\})\s*([^{}@]+)\{([^}]*)\}/g)) {
      const sels = r[2].split(',').map((s) => s.trim());
      if (sels.some((s) => s === '.' + c || s === '.' + c + ':hover') && /\b(height|padding|border-radius)\s*:/.test(r[3])) {
        assert.fail('rule ".' + c + '" sizes elements and the page puts "' + c + '" on body: ' + r[2].trim());
      }
    }
  }
});

test('window.__tool.state() of the page carries the picture\'s view (the layer control reads view.layer) (ts-R1, B2)', () => {
  const at = html.indexOf('window.__tool = {');
  const from = html.indexOf('state: function ()', at);
  const to = html.indexOf('counts: function', from);
  assert.ok(at > 0 && from > at && to > from, 'the page defines __tool.state');
  assert.match(html.slice(from, to), /\bview\s*:\s*ST\b/, '__tool.state() has no view key, so the layer control falls back to the screen statement');
});
