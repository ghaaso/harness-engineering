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
