// Oracle tests of unit l2-checks-1 (l2-sets.mjs). The expected values come from the JavaScript (layouts.mjs, run here) or from
// the rules of setOf() written out by hand; none from the code under test. On the skeleton's empty bodies every test fails.
// Run: node --test docs/program/monitor/round9/migration/checks/l2-sets.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE } from './lib.mjs';
import fs from 'node:fs';
import os from 'node:os';
import crypto from 'node:crypto';
import { layoutInputs, opsOfJsLayout, opsOfDrawList, elementsOfOps, missingElements, cleanOf, timeLayouts, FP_DATA, sayingsOfOps } from './l2-sets.mjs';
import { ORACLE_DIR } from './first-page-data.mjs';

const js = (flag) => {
  const r = spawnSync(process.execPath, [path.join(HERE, 'layouts.mjs'), flag], { encoding: 'utf8', timeout: 140e3, maxBuffer: 256 * 1024 * 1024 });
  return JSON.parse(r.stdout.split('\n').find((l) => l.startsWith('[') || l.startsWith('{')));
};

test('the 88 configurations are those of layouts.mjs, in its order', () => {
  const want = js('--configs').configs, got = layoutInputs().configs;
  assert.equal(want.length, 88);
  assert.deepEqual(got, want);
});

test('the JavaScript layouts reduced to ops give exactly the sets of layouts.mjs --sets', () => {
  const want = js('--sets'), I = layoutInputs();
  assert.equal(I.configs.length, want.length);
  I.configs.forEach((c, i) => {
    if (c.data === FP_DATA) { assert.deepEqual(I.jsSetOf(c), want[i], 'layout ' + i + ' (first page)'); return; }
    const got = elementsOfOps(opsOfJsLayout(I.layoutPicture(I.D, I.cfgOf(c), I.approx)));
    assert.deepEqual([...got].sort(), [...want[i]].sort(), 'layout ' + i);
  });
});

test('ops follow the rules of setOf (written out by hand)', () => {
  const ops = [
    { op: 'node', key: 'BR1' }, { op: 'mark', key: 'BR1', ev: 'tool|Bash' }, { op: 'text', key: 'BR1', text: '+3' },
    { op: 'node', key: 'fold:docs' }, { op: 'text', key: 'fold:docs', text: '12 files' },
    { op: 'line', stroke: '#c00', dash: true, arrow: true }, { op: 'line', stroke: '#c00', dash: true, arrow: true },
    { op: 'line', stroke: '#888', dash: false, arrow: false }, { op: 'text', key: '', text: 'refused' },
  ];
  assert.deepEqual([...elementsOfOps(ops)].sort(), ['fold BR1 3', 'fold fold:docs 12', 'label +3', 'label 12 files', 'label refused',
    'line #888|solid|plain 1', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2', 'mark tool|Bash', 'node BR1', 'node fold:docs'].sort());
});

// One draw list encoded by hand from the format documented in rust/crates/picture/src/layout/draw.rs (codes NODE 1, OPEN 2,
// END 3, CONTENT 4; values NUM 1, STR 2, PATH 3; tags rect 1, text 2, path 3; attributes x 2, d 11, stroke 14,
// stroke-dasharray 16, marker-end 21, font-size 22, data-ev 25; path commands by position M 1 .. z 12 or by letter code).
// The expected elements are setOf()'s rules applied by hand to the SVG this list stands for.
test('a hand-encoded Wasm draw list decodes to the elements setOf would give its SVG', () => {
  const strings = ['BR1', 'session', 'open:BR1', '', 'tool|Bash|ok', '+3', '#c00', '4 3', 'url(#ah)', 'refused', 'a<b', 'inside lines'];
  const nodes = [1, 0, 1, 10, 20, 2, 0, 3, // NODE BR1 session x 10 y 20 act open:BR1 back 0 tip ''
    2, 1, 1, 25, 2, 4, 3, // <rect data-ev="tool|Bash|ok"></rect>
    2, 2, 2, 2, 1, 5, 22, 1, 12, 4, 5, 3, // <text x="5" font-size="12">+3</text>
    2, 2, 0, 4, 10, 3, // <text>a<b</text>, escaped as draw.js writes it
    2, 2, 0, 4, 3, 3, // <text></text> with an empty string: no label
    3];
  const lines = [2, 3, 4, 11, 3, 3, 1, 0, 0, 2, 5, 5, 7, 14, 2, 6, 16, 2, 7, 21, 2, 8, 3, // <path d="M0 0L5 5Z" stroke dash arrow>
    2, 3, 4, 11, 3, 2, 77, 1, 2, 97, 1, 1, 0, 0, 1, 3, 4, 14, 2, 6, 16, 2, 7, 21, 2, 8, 3, // the same class, d by letter codes
    2, 2, 0, 4, 11, 3]; // a text in the lines layer: setOf reads no labels there
  const over = [2, 3, 1, 14, 2, 6, 3, 2, 2, 0, 4, 9, 3]; // <path stroke="#c00"> and <text>refused</text>
  const ops = opsOfDrawList({ nodes: Float64Array.from(nodes), lines: Float64Array.from(lines), over: Float64Array.from(over), strings });
  assert.deepEqual([...elementsOfOps(ops)].sort(), ['fold BR1 3', 'label +3', 'label a&lt;b', 'label refused', 'line #c00|dash|arrow 1',
    'line #c00|dash|arrow 2', 'line #c00|solid|plain 1', 'mark tool|Bash', 'node BR1'].sort());
  assert.throws(() => opsOfDrawList({ nodes: [9], lines: [], over: [], strings: [] }), /code 9/);
  assert.throws(() => opsOfDrawList({ nodes: [2, 1, 1, 25, 2], lines: [], over: [], strings: [] }), /short/);
});

test('break-it: one element removed is found, a missing second line of a class is found, extras pass', () => {
  const a = [['node BR1', 'label x', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2'], ['node T7']];
  assert.deepEqual(missingElements(a, [['node BR1', 'label x', 'line #c00|dash|arrow 1', 'line #c00|dash|arrow 2'], []]), ['1: node T7']);
  assert.deepEqual(missingElements(a, [['node BR1', 'label x', 'line #c00|dash|arrow 1'], ['node T7']]), ['0: line #c00|dash|arrow 2']);
  assert.deepEqual(missingElements(a, [[...a[0], 'label extra'], ['node T7', 'node UX']]), []);
  const sets = js('--sets'), drawn = sets.map(drawnOf); let found = 0;
  assert.deepEqual(missingElements(sets, drawn), []);
  sets.forEach((s, i) => { if (!s.length) return; const w = drawn.map((x) => [...x]); w[i] = drawn[i].slice(1); if (missingElements(sets, w).length === 1) found++; });
  assert.equal(found, sets.filter((s) => s.length).length);
});

// fp-B2: what a build that draws the approved first page faithfully prints (hand rules from the element list in l2-sets.mjs):
// a held box drawn as its node, each "says" as a text of its node (any: the over layer); the rest as it is.
function drawnOf(set) {
  return set.map((k) => (k.startsWith('held ') ? 'node ' + k.slice(5) : k.startsWith('says ') ? 'text ' + (k.split(' ')[1] === '*' ? '~over' + k.slice(6) : k.slice(5)) : k));
}

test('fp-B2 break-it: on every remade view-0 set, each element removed from a faithful drawing is found', () => {
  const sets = js('--sets'), I = layoutInputs(); let n = 0;
  I.configs.forEach((c, i) => {
    if (c.data !== FP_DATA) return; n++;
    const d = drawnOf(sets[i]);
    assert.deepEqual(missingElements([sets[i]], [d]), [], 'layout ' + i);
    d.forEach((x, j) => { const w = d.filter((_, k) => k !== j); assert.ok(missingElements([sets[i]], [w]).length >= 1, 'layout ' + i + ': removing ' + x + ' is not found'); });
  });
  assert.equal(n, 16);
});

test('fp-B2: held boxes may fold into a count, a name cut short is found, words match whole', () => {
  const want = [['node you', 'held s:a', 'says s:a Alpha job', 'held s:b', 'says s:b Beta', 'node s:c', 'says s:c Gamma run', 'says s:c waits for you', 'says * 3 refused']];
  const base = ['node you', 'node s:c', 'text s:c Gamma run waits for you', 'text ~over Hooks 3 refused · 1 failed today'];
  assert.deepEqual(missingElements(want, [[...base, 'fold fold:finished 2']]), []);
  assert.deepEqual(missingElements(want, [[...base, 'node fold:x', 'text fold:x 2 finished']]), []);
  assert.deepEqual(missingElements(want, [[...base, 'fold fold:finished 1']]), ['0: 2 finished boxes neither drawn nor folded (fold counts 1)']);
  assert.deepEqual(missingElements(want, [[...base, 'node s:a', 'text s:a Alpha j…', 'fold fold:finished 1']]), ['0: says s:a Alpha job']);
  assert.deepEqual(missingElements(want, [['node you', 'node s:c', 'text s:c Gamma running waits for you', 'text ~over 13 refused', 'fold f 2']]), ['0: says s:c Gamma run', '0: says * 3 refused']);
  // the Wasm side: the texts of a node joined, the lines layer's texts, lines counted over every colour
  const ops = [{ op: 'node', key: 's:c' }, { op: 'text', key: 's:c', text: 'Gamma' }, { op: 'text', key: 's:c', text: 'run' }, { op: 'ltext', text: 'took over' },
    { op: 'line', stroke: '#111', dash: false, arrow: false }, { op: 'line', stroke: '#222', dash: false, arrow: false }, { op: 'line', stroke: '#111', dash: true, arrow: true }];
  assert.deepEqual(sayingsOfOps(ops).sort(), ['line any|dash|arrow 1', 'line any|solid|plain 1', 'line any|solid|plain 2', 'text s:c Gamma run', 'text ~lines took over'].sort());
  assert.deepEqual(elementsOfOps(ops).filter((x) => x.startsWith('label')), ['label Gamma', 'label run']);
});

// The independent oracle: the approved picture's own script, first-page-poc/draw.mjs (version 3, pinned by sha256), run on the
// oracle's facts.json and data.json in a work folder; the boxes it draws (name, word, what is inside) and its lines are read
// from the page it writes, and the remade sets must say the same.
const POC = process.env.FIRST_PAGE_POC || 'C:/Users/User/Documents/projects/harness-engineering/docs/program/monitor/round9/first-page-poc';
const DRAW_SHA = '5eaefff25240b03d3bdafa12575e0733c70dd2f86807ef5d9851d930ec2f2404';
test('fp-B2: the remade view-0 sets say what the approved picture\'s draw.mjs draws on the oracle\'s facts', () => {
  const src = path.join(POC, 'draw.mjs'); assert.ok(fs.existsSync(src), 'draw.mjs of the approved picture not found at ' + src + ' (set FIRST_PAGE_POC)');
  const code = fs.readFileSync(src), h = crypto.createHash('sha256').update(code).digest('hex');
  assert.equal(h, DRAW_SHA, 'first-page-poc/draw.mjs changed since the approved version 3');
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'fp-draw-'));
  fs.writeFileSync(path.join(d, 'draw.mjs'), code);
  for (const f of ['facts.json', 'data.json']) fs.copyFileSync(path.join(ORACLE_DIR, f), path.join(d, f));
  const r = spawnSync(process.execPath, [path.join(d, 'draw.mjs')], { encoding: 'utf8', timeout: 60e3 }); assert.equal(r.status, 0, r.stderr);
  const page = fs.readFileSync(path.join(d, 'page.html'), 'utf8'), un = (t) => t.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
  const drawn = [...page.matchAll(/<div class="node[^"]*" style="left:\d+px;top:(\d+)px"><div class="nm">([^<]*)<\/div>\s*<div class="stt"><i[^>]*><\/i><span class="w[^"]*">([^<]*)<\/span>(?:<span class="in[^"]*">· <span[^>]*>([^<]*)<\/span>)?/g)]
    .map((m) => [m[1] === '196' ? 'top' : 'child', un(m[2]), un(m[3]), m[4] || ''].join(' | ')).sort();
  const I = layoutInputs(), M = I.fp.model, row = (lv, b) => [lv, b.r.title, b.word, b.inA ? 'waits inside' : b.inW ? 'work inside' : ''].join(' | ');
  assert.deepEqual([...M.boxes.map((b) => row('top', b)), ...M.children.map((b) => row('child', b))].sort(), drawn);
  const solid = [...page.matchAll(/<path class="ln" d=/g)].length, took = [...page.matchAll(/<path class="ln wo arrow"/g)].length;
  assert.equal(solid, M.boxes.filter((b) => b.r.starter.kind === 'you').length + M.children.length);
  assert.equal(took, M.boxes.filter((b) => b.after).length + M.children.filter((b) => b.after).length);
  // and the set of the opened configuration names every one of those boxes, with its name and word (held ones may fold)
  const c = I.configs.find((x) => x.data === FP_DATA && x.open && !x.history && x.maxW === 1913), set = new Set(I.jsSetOf(c)), esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  for (const b of [...M.boxes, ...M.children]) { const k = 's:' + b.r.id.slice(0, 8); assert.ok(set.has('node ' + k) || set.has('held ' + k), k); assert.ok(set.has('says ' + k + ' ' + esc(b.r.title.replace(/\s+/g, ' ').trim())), k + ' name'); assert.ok(set.has('says ' + k + ' ' + b.word), k + ' word'); }
  fs.rmSync(d, { recursive: true, force: true });
});

test('C-020 at level 2: a throw, a NaN or a layout wider than its width + 4 is not clean', () => {
  const cfg = { maxW: 816 };
  assert.equal(cleanOf(cfg, { error: null, width: 818, numbers: [1, 2] }).clean, true);
  assert.equal(cleanOf(cfg, { error: null, width: 821, numbers: [1, 2] }).clean, false);
  assert.equal(cleanOf(cfg, { error: null, width: 800, numbers: [1, NaN] }).clean, false);
  assert.equal(cleanOf(cfg, { error: 'RuntimeError: unreachable', width: 0, numbers: [] }).clean, false);
});

test('layout time: one entry per configuration, median within slowest, a slow configuration shows', () => {
  const spin = (ms) => { const end = performance.now() + ms; while (performance.now() < end); };
  const configs = [{ ms: 0 }, { ms: 3 }, { ms: 0 }];
  const t = timeLayouts((c) => spin(c.ms), configs, 5);
  assert.equal(t.runs, 5);
  assert.equal(t.perConfig.length, 3);
  for (const p of t.perConfig) assert.ok(p.median <= p.slowest);
  assert.ok(t.perConfig[1].median >= 3 && t.perConfig[1].median > t.perConfig[0].median);
  assert.ok(t.total.median >= 3 && t.total.median <= t.total.slowest);
});
