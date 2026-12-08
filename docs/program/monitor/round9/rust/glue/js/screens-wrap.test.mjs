// node --test glue/js/screens-wrap.test.mjs : a long unbroken line must not make Hand over, Refused calls or While you were
// away wider than the window (ts-R1, finding (e)): each screen's style sheet lets its text break anywhere.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
for (const [file, cls] of [['screen-handover.js', 'hx'], ['screen-refused.js', 'rx'], ['screen-away.js', 'ax']]) {
  test(file + ': the text of the screen wraps anywhere, so it is never wider than the window', () => {
    const src = fs.readFileSync(path.join(here, file), 'utf8');
    const style = /var STYLE = ([\s\S]*?<\/style>');/.exec(src);
    assert.ok(style, 'no STYLE in ' + file);
    assert.ok(style[1].includes('.' + cls + ',.' + cls + ' *{overflow-wrap:anywhere}'), 'no wrap rule for .' + cls);
  });
}
