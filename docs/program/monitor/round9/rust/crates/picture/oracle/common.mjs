// The oracle of the layout units (A-skel-layout, PLAN.md row 2.1): draw.js itself, called on the frozen fixture.
// The fixture and the 88 configurations are those of migration/checks/layouts.mjs (C-020): the day of round8's data.js,
// tool/data/links.json and rw.json, the four minutes, both pages, the widths and levels, the four groups.
// `node <group>.mjs` writes expected/input.json (what the Rust layout reads) and expected/<group>.json (what that unit's
// section of draw.js returned for every layout it covers). The Rust tests (crates/picture/tests/) compare against them.
// Positions are compared too (to 1e-6): the Rust port measures with the same approximate measure, so they must agree.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const ROUND9 = path.resolve(here, '..', '..', '..', '..');
const TOOL = path.join(ROUND9, 'tool');
export const OUT = path.join(here, 'expected');
const require = createRequire(import.meta.url);

const readJson = (f) => { try { return JSON.parse(fs.readFileSync(path.join(TOOL, 'data', f), 'utf8')); } catch { return null; } };
const LJ = readJson('links.json') || { parts: {}, files: {} }, RW = readJson('rw.json') || {};
const links = {};
for (const from of Object.keys(LJ.parts)) {
  const by = new Map();
  for (const l of LJ.parts[from]) { if (l.to === from) continue; const e = by.get(l.to); if (e) e[1]++; else by.set(l.to, [l.to, 1, l.file, l.line]); }
  if (by.size) links[from] = [...by.values()];
}
globalThis.window = {};
require(path.resolve(ROUND9, '..', 'round8', 'clickable', 'shared', 'data.js'));
const D = globalThis.window.TOOL_DATA;
const { layoutPicture, partIsFile, partHasFile, quietGaps } = require(path.join(TOOL, 'src', 'draw.js'));
export { D, partIsFile, partHasFile, quietGaps };
const approx = (t, font) => { const m = /(\d+) ([\d.]+)px/.exec(font); return t.length * (+m[2]) * (+m[1] >= 600 ? 0.56 : 0.52); };
const inn = {}; for (const f of Object.keys(links)) for (const l of links[f]) (inn[l[0]] = inn[l[0]] || []).push([f, l[1], l[2], l[3]]);
const fails = {}; D.events.forEach((e) => { if (e.result === 'failed') (fails[e.session] = fails[e.session] || []).push(e); });

// the 88 runs, in layouts.mjs's order
const runs = [];
for (const [hh, mm, open] of [[3, 29, 'BR1'], [13, 3, 'BR4'], [0, 5, 'T7'], [14, 45, 'BR4']]) for (const history of [false, true]) for (const maxW of [1913, 816]) for (const level of [0, 1, 2, 3]) runs.push([hh, mm, open, history, maxW, level, null]);
for (const [hh, mm, group] of [[3, 29, ['BR1', 'BR2']], [3, 29, ['BR1', 'BR2', 'HAP', 'UX']], [3, 29, ['T7', 'UX']], [13, 3, ['BR4', 'T7', 'UX']]]) for (const history of [false, true]) for (const maxW of [1913, 1190, 816]) runs.push([hh, mm, group[0], history, maxW, 2, group]);

function cfgOf([hh, mm, open, history, maxW, level, group]) {
  const now = D.minuteOf(6, hh, mm);
  return { now, level, open, group, history, maxW, mem: {}, hookPass: () => ['hook:window-ceiling'], filesOf: () => [{ part: 'doc:briefs', last: now - 2 }, { part: 'script:lookup', last: now - 60 }], fired: () => true,
    failedEarlier: (sid) => (fails[sid] || []).filter((e) => e.t <= now).map((e) => e.part), rw: (sid) => RW[sid], links: { out: links, inn }, sel: level === 3 ? 'doc:briefs' : '' };
}

// SVG strings of draw.js -> elements {t, a, s?, c?}; numbers as numbers, a path's d as [[command, ...numbers]]
const NUM = /^-?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?$/;
const unesc = (s) => s.replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
function parseD(d) { const out = []; for (const t of d.match(/[A-Za-z]|-?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?/g) || []) { if (/[A-Za-z]/.test(t)) out.push([t]); else out[out.length - 1].push(+t); } return out; }
export function parseSvg(s) {
  const root = { c: [] }, stack = [root], re = /<(\/?)([a-z]+)((?:\s+[a-z-]+="[^"]*")*)\s*(\/?)>|([^<]+)/g;
  let m;
  while ((m = re.exec(s))) {
    const top = stack[stack.length - 1];
    if (m[5] !== undefined) { top.s = (top.s || '') + unesc(m[5]); continue; }
    if (m[1]) { stack.pop(); continue; }
    const a = {};
    for (const [, k, v] of m[3].matchAll(/([a-z-]+)="([^"]*)"/g)) a[k] = k === 'd' ? parseD(v) : NUM.test(v) ? +v : unesc(v);
    const el = { t: m[2], a };
    (top.c = top.c || []).push(el);
    if (!m[4]) stack.push(el);
  }
  return root.c;
}

const pairs = (o) => Object.keys(o || {}).map((k) => [k, o[k]]);
function normal(r) {
  if (r.missing) return { missing: true };
  return { missing: false,
    nodes: r.nodes.map((n) => ({ k: n.k, kind: n.kind, x: n.x, y: n.y, act: n.act, back: n.back, tip: n.tip, el: parseSvg(n.html) })),
    lines: parseSvg(r.lines), over: parseSvg(r.over), bb: r.bb,
    anchors: { sess: pairs(r.anchors.sess), hook: pairs(r.anchors.hook), file: pairs(r.anchors.file) }, boxes: r.boxes, keep: r.keep,
    header: { clock: r.clock, day: r.day, working: r.working, helpers: r.helpers, waitingTags: r.waitingTags, failHooks: r.failHooks, failTags: r.failTags,
      group: r.group, rel: r.rel, fails: r.fails, focus: r.focus, focusState: r.focusState, rails: r.rails, sel: r.sel, tags: r.tags } };
}

// every layout: its configuration as the run had it, and draw.js's whole result in normal form
export function layouts() {
  return runs.map((run, i) => { const cfg = cfgOf(run); return { i, run, cfg, out: normal(layoutPicture(D, cfg, approx)) }; });
}

// what the Rust layout reads: the day, the file facts, and per layout the configuration with its callbacks evaluated
export function writeInput() {
  const wk = D.minuteOf(1, 0, 0) - D.minuteOf(0, 0, 0);
  const day = { wkDay: wk, dayNames: [0, 1, 2, 3, 4, 5, 6].map((d) => D.dayName(d * wk)),
    sessions: D.sessions.map((s) => ({ id: s.id, tag: s.tag, name: s.name, start: s.start, end: s.end === undefined ? null : s.end, parent: s.parent || null, segs: s.segs,
      helpers: s.helpers.map((h) => ({ id: h.id, kind: h.kind, model: h.model, start: h.start, end: h.end, parts: h.parts })), waits: s.waits.map((w) => [w[0], w[1], String(w[2] || '')]) })),
    parts: Object.fromEntries(Object.keys(D.partById).map((k) => { const p = D.partById[k]; return [k, { name: p.name, group: p.group || '', file: p.file === undefined ? null : p.file, dummy: !!p.dummy }]; })),
    away: ((D.owner && D.owner.away) || []).map((a) => ({ left: a.left, back: a.back })) };
  const files = { links: { out: links, inn }, rw: Object.fromEntries(Object.keys(RW).map((s) => [s, pairs(RW[s])])) };
  const hookIds = Object.keys(D.partById).filter((k) => k.indexOf('hook:') === 0);
  const ls = runs.map((run) => {
    const c = cfgOf(run), st = D.stateAt(c.now);
    return { cfg: { now: c.now, level: c.level, open: c.open, group: c.group, history: c.history, maxW: c.maxW, sel: c.sel, unfold: false,
      hookPass: Object.fromEntries(D.sessions.map((s) => [s.id, c.hookPass(s.id)])), fired: Object.fromEntries(hookIds.map((h) => [h, !!c.fired(h)])),
      failedEarlier: Object.fromEntries(D.sessions.map((s) => [s.id, c.failedEarlier(s.id)])), filesOf: c.filesOf(null) },
      state: { clock: st.clock, day: st.day, counts: { working: st.counts.working, helpers: st.counts.helpers }, marks: st.marks.map((k) => ({ tag: k.tag, part: k.part, result: k.result })),
        sessions: st.sessions.map((x) => ({ id: x.id, tag: x.tag, state: x.state, step: x.step || '', wait: x.wait ? { from: x.wait.from, report: String(x.wait.report) } : null,
          helpersRunning: x.helpersRunning.map(() => 0), helpersDone: x.helpersDone || 0, marks: x.marks.map((k) => ({ tag: k.tag || '', part: k.part, result: k.result })), stopped: !!x.stopped, since: x.since === undefined ? null : x.since })) } };
  });
  fs.mkdirSync(OUT, { recursive: true });
  fs.writeFileSync(path.join(OUT, 'input.json'), JSON.stringify({ day, files, layouts: ls }));
}

// A node prefix ending in `:` matches keys that start with it, `*` matches every node, any other prefix one key exactly.
// expected/<group>.json: for each layout `pick` covers, {i, nodes: {prefixes, items}, fields: {path: value}, lines: {mode, items}, over}.
// A field path is dotted; `boxes|k=h` keeps the array's entries whose k is h. Lines: `full` = all of r.lines, `prefix` = the
// Rust list must be a leading part of it (sections after this one add more lines at levels 2 and 3).
export function writeGroup(group, pick) {
  writeInput();
  const at = (o, p) => { const [route, filt] = p.split('|'); let v = route.split('.').reduce((a, k) => (a == null ? a : a[k]), o); if (filt && Array.isArray(v)) { const [fk, fv] = filt.split('='); v = v.filter((e) => String(e[fk]) === fv); } return v === undefined ? null : v; };
  const out = [];
  for (const L of layouts()) {
    const s = pick(L); if (!s) continue;
    const e = { i: L.i, missing: L.out.missing };
    if (!L.out.missing) {
      if (s.prefixes) e.nodes = { prefixes: s.prefixes, items: L.out.nodes.filter((n) => s.prefixes.some((p) => p === "*" || n.k === p || (p.endsWith(':') && n.k.indexOf(p) === 0))) };
      if (s.fields) e.fields = Object.fromEntries(s.fields.map((p) => [p, at(L.out, p)]));
      if (s.lines) e.lines = { mode: s.lines, items: L.out.lines };
      if (s.over) e.over = { items: L.out.over };
    }
    out.push(e);
  }
  fs.writeFileSync(path.join(OUT, group + '.json'), JSON.stringify({ group, layouts: out }));
  console.log(group + ':', out.length, 'layouts written to', path.join(OUT, group + '.json'));
}
// for fp-common.mjs (fp-B3): the same measure, links and normal form, used on the first-page fixture
export { approx, links, inn, normal };
