// Level 2, unit l2-checks-1 (skeleton by A-skel-checks, 2026-11-30): the element sets of the picture, from the JavaScript
// layout and from the Rust layout through WebAssembly, for FM-01.picture and the level-2 half of C-020; and the layout time
// over the 88 layouts on both sides (a record beside FM-15, not a floor: SRS has none).
//
// FM-01 rule: the expected sets come from the old JavaScript run (layouts.mjs --sets, frozen by l2-baselines.mjs), never from
// the new code. So the Wasm side is judged from what it draws: its flat draw list is decoded here into ops, and the ops are
// turned into element strings by the same rules as setOf() of layouts.mjs. The Rust crate never prints element strings itself.
//
// The ops (the one shape both sides are reduced to):
//   { op: 'node', key }                       a session, hook, file or fold box ("node <key>")
//   { op: 'mark', key, ev }                   an event mark inside a node, ev = "<kind>|<tag>" ("mark <ev>")
//   { op: 'text', key, text }                 a text; key is the node it sits in, or '' for the over layer ("label <text>",
//                                             and "fold <key> <n>" for "+N", "+N earlier", or the first number of a fold node)
//   { op: 'line', stroke, dash, arrow }       a path, line or polyline of the lines or over layer ("line <stroke>|<dash or
//                                             solid>|<arrow or plain> <i>", the i-th of its class)
//
// What the unit writes into the bodies below, and nothing else in checks/ (the wiring into fm-more.mjs is l2-checks-3's):
//   layoutInputs()   the data and the 88 configurations exactly as layouts.mjs builds them (its lines 13-30 and the config
//                    loop), so the same cfg goes to layoutPicture() of tool/src/draw.js and to the Wasm module
//   opsOfJsLayout(r) the ops of one JavaScript layout result (r.nodes[].k and .html, r.lines, r.over)
//   opsOfDrawList(v) the ops of one Wasm draw list, v = the views the glue makes (FM-29: fresh from memory.buffer each call);
//                    the format is the picture crate's (crates/picture/src/layout, the flat draw list of PLAN row 2.1)
//   elementsOfOps    setOf()'s rules on ops; missingElements: the parity judgement (more on the Wasm side passes)
//   wasmLayouts      loads the page's own Wasm build in node (initSync with the .wasm bytes; the glue's build, not a second
//                    one) and runs the 88 configurations through the same exports the glue calls (one update, one frame)
//   cleanOf          C-020 at level 2: none throws, no NaN or undefined, none wider than its width + 4
//   timeLayouts      median and slowest of five runs per configuration and over all 88, for any layout function
//
// Command line (targets.json build.wasmLayoutCmd = node <this file> --pkg <dir of the Wasm build>):
//   --pkg <dir>            reads {how, configs} of layouts.mjs --configs on stdin, prints one JSON array: the element set of
//                          each configuration in the same order (what FM-01.picture of fm-more.mjs parses)
//   --pkg <dir> --clean    prints "<clean> of <all> layouts ran clean", exit 1 when one is not (C-020, level 2)
//   --time [--pkg <dir>]   prints {js, wasm} of timeLayouts as JSON (wasm only with --pkg); --out <file> also writes it
//
// What wasmLayouts expects of the Wasm build (the contract this check holds the glue to; l2-glue builds the other side):
//   <dir> holds one wasm-bindgen `--target web` pair, <name>.js and <name>_bg.wasm (the page's own build of rust/glue).
//   initSync({ module: bytes }) instantiates it; the exports used are the glue's: update, input, frame, state.
//   update(text) once, text = JSON of the replay's data: window.TOOL_DATA of round8/clickable/shared/data.js (its functions
//     dropped by JSON) with `measured: { links, rw }` from tool/data/links.json and tool/data/rw.json added.
//   Per configuration: input("set", 0, 0, 0, JSON of the configuration as layouts.mjs --configs gives it), then
//     frame(0, maxW, 1000, 0), which returns [place, length] of the nodes, lines and over buffers in that order (places in
//     bytes of Wasm memory, lengths in f64 values); then state(), whose JSON gives `strings` (the draw list's string table)
//     and `width` (or `bb` {x0, x1}) of the layout. A missing export or field is an error of that layout, so the check fails.
//   An error thrown by an export is that layout's error (C-020: a throw is not clean; FM-01: its set is empty, so it misses).
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { TOOL, ROUND9, sha } from './lib.mjs';
import { readFacts, pageData, ORACLE_DIR, ORACLE_NAME } from './first-page-data.mjs';

const require = createRequire(import.meta.url);
let INPUTS = null;

/** The data and the 88 configurations of layouts.mjs, in its order. cfgOf(c) gives the full cfg layoutPicture takes. */
export function layoutInputs() {
  if (INPUTS) return INPUTS;
  const readJson = (f) => { try { return JSON.parse(fs.readFileSync(path.join(TOOL, 'data', f), 'utf8')); } catch { return null; } };
  const LJ = readJson('links.json') || { parts: {}, files: {} }, RW = readJson('rw.json') || {};
  const links = {};
  for (const from of Object.keys(LJ.parts)) {
    const by = new Map();
    for (const l of LJ.parts[from]) { if (l.to === from) continue; const e = by.get(l.to); if (e) e[1]++; else by.set(l.to, [l.to, 1, l.file, l.line]); }
    if (by.size) links[from] = [...by.values()];
  }
  if (!globalThis.window) globalThis.window = {};
  require(path.resolve(ROUND9, '..', 'round8', 'clickable', 'shared', 'data.js'));
  const D = globalThis.window.TOOL_DATA;
  const { layoutPicture } = require(path.join(TOOL, 'src', 'draw.js'));
  const approx = (t, font) => { const m = /(\d+) ([\d.]+)px/.exec(font); return t.length * (+m[2]) * (+m[1] >= 600 ? 0.56 : 0.52); };
  const inn = {}; for (const f of Object.keys(links)) for (const l of links[f]) (inn[l[0]] = inn[l[0]] || []).push([f, l[1], l[2], l[3]]);
  const fails = {}; D.events.forEach((e) => { if (e.result === 'failed') (fails[e.session] = fails[e.session] || []).push(e); });
  const runs = [];
  for (const [hh, mm, open] of [[3, 29, 'BR1'], [13, 3, 'BR4'], [0, 5, 'T7'], [14, 45, 'BR4']]) for (const history of [false, true]) for (const maxW of [1913, 816]) for (const level of [1, 2, 3]) runs.push([hh, mm, open, history, maxW, level, null]);
  for (const [hh, mm, group] of [[3, 29, ['BR1', 'BR2']], [3, 29, ['BR1', 'BR2', 'HAP', 'UX']], [3, 29, ['T7', 'UX']], [13, 3, ['BR4', 'T7', 'UX']]]) for (const history of [false, true]) for (const maxW of [1913, 1190, 816]) runs.push([hh, mm, group[0], history, maxW, 2, group]);
  const replay = runs.map(([hh, mm, open, history, maxW, level, group]) => ({ now: D.minuteOf(6, hh, mm), hh, mm, level, open, group, history, maxW, sel: level === 3 ? 'doc:briefs' : '' }));
  const fp = firstPageInputs(), configs = replay.concat(firstPageConfigs(fp));   // fp-B2: view 0 from the first-page oracle
  // a fresh cfg each call: layoutPicture may write into mem, as each layout of layouts.mjs had its own
  const cfgOf = (c) => {
    const now = c.now;
    return { now, level: c.level, open: c.open, group: c.group, history: c.history, maxW: c.maxW, mem: {}, hookPass: () => ['hook:window-ceiling'],
      filesOf: () => [{ part: 'doc:briefs', last: now - 2 }, { part: 'script:lookup', last: now - 60 }], fired: () => true,
      failedEarlier: (sid) => (fails[sid] || []).filter((e) => e.t <= now).map((e) => e.part), rw: (sid) => RW[sid], links: { out: links, inn },
      sel: typeof c.sel === 'string' ? c.sel : (c.level === 3 ? 'doc:briefs' : '') };
  };
  INPUTS = { D, configs, cfgOf, approx, layoutPicture, measured: { links: LJ, rw: RW }, fp };
  // the set of any configuration from the JavaScript side: today's draw.js for the replay, the approved picture's rules for view 0
  INPUTS.jsSetOf = (c) => (c.data === FP_DATA ? firstPageSet(fp.model, c, fp.hooks) : elementsOfOps(opsOfJsLayout(layoutPicture(D, cfgOf(c), approx))));
  return INPUTS;
}

// ---- fp-B2 (FIRST-PAGE-ORCH.md (b) 2 and 5, PLAN.md step 7.3; owner: fp1-0011, "Yes, all 16"): view 0, Now and History -------
// The approved first page (R-001, R-007, R-008, R-009 as approved) replaces view 0. Its expected sets are made here from the
// first-page oracle's facts (C:/rust-work/oracle/first-page-20261201T1802Z: facts.json checked against checks/oracle.sha256,
// and data.json, today's reader on the same fixture) by the rules of the approved picture's script, first-page-poc/draw.mjs
// (version 3): which boxes, lines, words and marks it draws. FM-01's rule: JavaScript on real files, never the Rust build.
// Positions are not compared, as for the replay's sets. Views 1 to 3 (Now and History) keep their replay sets; the replay's
// 16 view-0 configurations are replaced by the 16 below, so there are 88 still.
//
// The 16 configurations: {data: "first-page-20261201T1802Z", now: the fixture's now in the data's minutes, level 0, history
// false and true (History shows the same boxes as Now, R-028 as approved; at the fixture's now the status is the latest),
// maxW 1913, 1190, 816 and 616 (600 px wide, R-009 as approved; the narrow ones expect the same tree wrapped into rows, never
// rails: the set is the same, and C-020's width rule forbids sideways scroll), open "" (the first level) or the id of the box
// draw.mjs shows opened (its children as a second level, one level at a time)}.
//
// The elements (missingElements judges them; positions and colours are not part of them):
//   node you, label You           him at the root
//   node s:<root id>              a box, keyed by its root session's id (BoxId of layout/boxes.rs), drawn on the level
//   held s:<root id>              a finished box with no work and no wait inside: drawn, or folded into a count (I4; R-008 as
//                                 approved); the held boxes not drawn need fold counts at least as large, and their words
//                                 are then one opening away, not judged
//   says <key> <words>            the node's texts, joined by one space, hold these words: the root's name in full (a box
//                                 grows with its name, N10, N21: never cut), the holder's status word, "waits inside" or
//                                 "work inside"; key "*" is any node or the over or lines layer
//   line any|solid|plain <i>      the i-th started line (from him to a box he started, from the opened box to a child), any
//                                 colour; held boxes count once together
//   line any|dash|arrow <i>       the i-th took-over line between two boxes that are not held; then also "says * took over"
// A root whose starter is not on show (a session the oracle does not hold) is its own box with no line from him; a root whose
// starter is not known says "?" (R-001 as approved: drawn as not known, never a line from him).
export const FP_DATA = ORACLE_NAME;
const short = (id) => String(id || '').slice(0, 8);
const norm = (t) => String(t).replace(/\s+/g, ' ').trim();

/** The first-page oracle: facts.json (verified against checks/oracle.sha256), data.json, the page data and the model. */
export function firstPageInputs(dir = ORACLE_DIR) {
  const facts = readFacts(dir, { verify: dir === ORACLE_DIR }), raw = fs.readFileSync(path.join(dir, 'data.json')), data = JSON.parse(raw.toString('utf8'));
  const now = Math.round((Date.parse(facts.asOf) - data.baseMs) / 6000) / 10;
  if (!Number.isFinite(now)) throw new Error('the first-page oracle gives no now (facts.json asOf, data.json baseMs)');
  const hooks = { refused: 0, failed: 0 };   // draw.mjs: the hooks block counts today's refused and failed hook events
  for (const e of data.events || []) if (e.t >= data.replayStart && /^hook:/.test(e.part) && e.result in hooks) hooks[e.result] += e.n || 1;
  return { dir, facts, data, now, hooks, page: pageData(facts), model: firstPageModel(facts), sha256: { facts: sha(fs.readFileSync(path.join(dir, 'facts.json'))), data: sha(raw) } };
}

/** draw.mjs's boxes on facts.json: { boxes (the first level, in its order), opened (the box it shows opened), children }. */
export function firstPageModel(facts) {
  const S = facts.sessions || [], byId = new Map(S.map((s) => [short(s.id), s]));
  const by = (s) => (s.starter && s.starter.kind === 'session' && byId.has(short(s.starter.by)) ? short(s.starter.by) : null);
  const kids = new Map(); for (const s of S) { const p = by(s); if (p) { if (!kids.has(p)) kids.set(p, []); kids.get(p).push(s); } }
  const takenBy = new Map(); for (const s of S) if (s.tookOverFrom && !takenBy.has(short(s.tookOverFrom.from))) takenBy.set(short(s.tookOverFrom.from), s);
  const key = (s) => (/[A-Za-z]/.test(s.started) ? '0' : '1') + String(s.started).slice(-5);
  const order = (a, b) => (key(a) < key(b) ? -1 : 1);
  const word = (s) => (s.status && s.status.how !== 'not known' ? s.status.word : 'not known');
  const members = (r) => { const out = []; (function go(s) { out.push(s); (kids.get(short(s.id)) || []).forEach(go); })(r); return out; };
  const boxOf = (r) => {
    const mem = members(r); let h = r;
    while (takenBy.has(short(h.id)) && mem.includes(takenBy.get(short(h.id)))) h = takenBy.get(short(h.id));
    const rest = mem.filter((s) => s !== h && s.today), inW = rest.some((s) => word(s) === 'working'), inA = rest.some((s) => word(s) === 'waits for you');
    return { r, mem, h, word: word(h), has: mem.length > 1, inW, inA, held: word(h) === 'finished' && !inW && !inA, after: null };
  };
  let boxes = S.filter((s) => !by(s)).sort(order).map(boxOf);
  for (const b of boxes.slice()) { const t = b.r.tookOverFrom, from = t && boxes.find((o) => o !== b && o.mem.some((s) => short(s.id) === short(t.from))); if (from) { boxes = boxes.filter((x) => x !== b); boxes.splice(boxes.indexOf(from) + 1, 0, b); b.after = from; } }
  const opened = boxes.filter((b) => b.h === b.r && b.has).sort((a, b) => b.mem.length - a.mem.length)[0] || null;
  const children = opened ? (kids.get(short(opened.r.id)) || []).slice().sort(order).map(boxOf) : [];
  for (const c of children) { const t = c.r.tookOverFrom, p = t && children.find((q) => short(q.r.id) === short(t.from)); if (p) c.after = p; }
  return { boxes, opened, children };
}

/** The 16 view-0 configurations on the first-page oracle (header above). */
export function firstPageConfigs(fp) {
  const out = [], open = fp.model.opened ? short(fp.model.opened.r.id) : '', day = ((fp.now % 1440) + 1440) % 1440;
  for (const history of [false, true]) for (const maxW of [1913, 1190, 816, 616]) for (const o of ['', open])
    out.push({ data: FP_DATA, now: fp.now, hh: Math.floor(day / 60), mm: Math.floor(day % 60), level: 0, open: o, group: null, history, maxW, sel: '' });
  return out;
}

/** The expected elements of one view-0 configuration, by draw.mjs's rules (header above). */
export function firstPageSet(model, cfg, hooks) {
  const out = ['node you', 'label You'];
  let solid = 0, solidHeld = false, took = 0;
  const box = (b) => {
    const k = 's:' + short(b.r.id);
    out.push((b.held ? 'held ' : 'node ') + k, 'says ' + k + ' ' + esc(norm(b.r.title)), 'says ' + k + ' ' + esc(b.word));
    if (b.inA) out.push('says ' + k + ' waits inside'); else if (b.inW) out.push('says ' + k + ' work inside');
  };
  const line = (b) => { if (b.held) solidHeld = true; else solid++; };
  for (const b of model.boxes) {
    box(b);
    if (b.r.starter && b.r.starter.kind === 'you' && b.r.starter.how !== 'not known') line(b);
    else if (!b.r.starter || b.r.starter.how === 'not known') out.push('says * ?');
    if (b.after && !b.held && !b.after.held) took++;
  }
  if (cfg.open && model.opened && short(model.opened.r.id) === short(cfg.open)) for (const c of model.children) { box(c); line(c); if (c.after && !c.held && !c.after.held) took++; }
  if (solidHeld) solid++;
  for (let i = 1; i <= solid; i++) out.push('line any|solid|plain ' + i);
  for (let i = 1; i <= took; i++) out.push('line any|dash|arrow ' + i);
  if (took) out.push('says * took over');
  out.push('says * Hooks', 'says * ' + hooks.refused + ' refused', 'says * ' + hooks.failed + ' failed');
  return [...new Set(out)];
}

/** The data the Wasm build is updated with for the first-page configurations: data.json with one row per session of the
 *  oracle (a second file is part of its session, R-091: its events go to that session), each row with starter, status and
 *  tookOverFrom as Known (first-page-data.mjs pageData), and no measured links. */
export function firstPageWasmData(fp) {
  const d = JSON.parse(JSON.stringify(fp.data)), facts = new Map(fp.page.sessions.map((s) => [short(s.id), s])), owner = new Map();
  for (const s of fp.facts.sessions || []) for (const f of s.files || [s.id]) owner.set(short(f), short(s.id));
  d.sessions = (d.sessions || []).filter((s) => facts.has(short(s.id))).map((s) => { const p = facts.get(short(s.id)); return { ...s, starter: p.starter, status: p.status, tookOverFrom: p.tookOverFrom }; });
  for (const e of d.events || []) if (owner.has(short(e.session))) e.session = owner.get(short(e.session));
  d.measured = { links: { parts: {}, files: {} }, rw: {} };
  return d;
}

/** What the Wasm side adds for the first-page elements: "text <key> <the node's texts joined>" per node, "text ~over" and
 *  "text ~lines" for the texts of those layers, and "line any|<dash>|<arrow> <i>" counted over every stroke colour. */
export function sayingsOfOps(ops) {
  const texts = new Map(), per = {}, out = [];
  for (const o of ops || []) {
    if (o.op === 'text' || o.op === 'ltext') { const k = o.op === 'ltext' ? '~lines' : o.key === '' ? '~over' : o.key; if (!texts.has(k)) texts.set(k, []); texts.get(k).push(o.text); }
    else if (o.op === 'line') { const c = 'any|' + (o.dash ? 'dash' : 'solid') + '|' + (o.arrow ? 'arrow' : 'plain'); per[c] = (per[c] || 0) + 1; out.push('line ' + c + ' ' + per[c]); }
  }
  for (const [k, t] of texts) out.push('text ' + k + ' ' + norm(t.join(' ')));
  return out;
}

/** The elements of one Wasm layout as the CLI prints them: setOf()'s, then the first page's. */
export const wasmElements = (ops) => [...elementsOfOps(ops), ...sayingsOfOps(ops)];

// the fold counts of a set: per node key the largest of its fold elements and its "<n> finished" texts, summed over keys
function foldCount(got) {
  const per = new Map(), up = (k, n) => per.set(k, Math.max(per.get(k) || 0, n));
  for (const x of got) {
    let m = /^fold (\S+) (\d+)$/.exec(x); if (m) { up(m[1], +m[2]); continue; }
    m = /^text (\S+) (.*)$/.exec(x); if (m) for (const f of m[2].matchAll(/(\d+) finished/g)) up(m[1], +f[1]);
  }
  let n = 0; for (const v of per.values()) n += v; return n;
}

const TEXT_RE = /<text\b[^>]*>([^<]*)<\/text>/g;
const textsOf = (h) => [...String(h).matchAll(TEXT_RE)].map((m) => m[1].trim()).filter(Boolean);
const EV_RE = /data-ev="([^"|]*)\|([^"|]*)/g;

/** The ops of one JavaScript layout result. */
export function opsOfJsLayout(r) {
  if (!r || r.missing) return [];
  const ops = [];
  for (const n of r.nodes || []) {
    ops.push({ op: 'node', key: n.k });
    for (const m of String(n.html).matchAll(EV_RE)) ops.push({ op: 'mark', key: n.k, ev: m[1] + '|' + m[2] });
    for (const t of textsOf(n.html)) ops.push({ op: 'text', key: n.k, text: t });
  }
  for (const m of String(r.lines).concat(String(r.over || '')).matchAll(/<(path|line|polyline)\b([^>]*)>/g)) {
    const a = m[2], at = (k) => ((new RegExp(k + '="([^"]*)"')).exec(a) || [])[1] || '';
    ops.push({ op: 'line', stroke: at('stroke'), dash: Boolean(at('stroke-dasharray')), arrow: Boolean(at('marker-end')) });
  }
  for (const t of textsOf(r.over || '')) ops.push({ op: 'text', key: '', text: t });
  return ops;
}

// The codes of crates/picture/src/layout/draw.rs (code = position + 1).
const CODE = { NODE: 1, OPEN: 2, END: 3, CONTENT: 4 };
const TAGS = ['rect', 'text', 'path', 'circle', 'ellipse', 'g', 'title'];
const ATTRS = ['class', 'x', 'y', 'width', 'height', 'rx', 'ry', 'cx', 'cy', 'r', 'd', 'fill', 'fill-opacity', 'stroke', 'stroke-width',
  'stroke-dasharray', 'stroke-linecap', 'stroke-linejoin', 'paint-order', 'opacity', 'marker-end', 'font-size', 'font-weight', 'text-anchor', 'data-ev'];
// Path commands carry their argument count: by position in Seg (M L H V C Q Z l h v a z) or by the letter's char code.
const ARGS_BY_POS = [2, 2, 1, 1, 6, 4, 0, 2, 1, 1, 7, 0];
const ARGS_BY_LETTER = { 77: 2, 76: 2, 72: 1, 86: 1, 67: 6, 81: 4, 90: 0, 108: 2, 104: 1, 118: 1, 97: 7, 122: 0 };
// draw.js escapes every text and attribute it writes; the draw list holds them unescaped, so they are escaped back here
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** One buffer of the draw list as a tree of { tag, key?, attrs, text, children }; a bad entry throws with its place. */
function decodeBuffer(buf, strings, layer) {
  const b = buf || [], n = b.length, root = { tag: '#root', attrs: {}, text: null, children: [] }, stack = [root];
  let i = 0;
  const fail = (what) => { throw new Error('draw list ' + layer + ': ' + what); };
  const take = (what) => { if (i >= n) fail('short entry at ' + i + ', ' + what + ' missing'); return b[i++]; };
  const str = (what) => { const x = take(what); if (!Number.isInteger(x) || x < 0 || x >= strings.length) fail('string index ' + x + ' (' + what + ') at ' + (i - 1) + ' outside the table of ' + strings.length); return strings[x]; };
  const count = (what) => { const x = take(what); if (!Number.isInteger(x) || x < 0) fail('bad count ' + x + ' (' + what + ') at ' + (i - 1)); return x; };
  while (i < n) {
    const at = i, code = b[i++], top = stack[stack.length - 1];
    if (code === CODE.NODE) {
      const key = str('key'), kind = str('kind'), x = take('x'), y = take('y'), act = str('act'), back = take('back'), tip = str('tip');
      const el = { tag: 'node', key, kind, x, y, act, back, tip, attrs: {}, text: null, children: [] };
      top.children.push(el); stack.push(el);
    } else if (code === CODE.OPEN) {
      const t = take('tag'), tag = TAGS[t - 1]; if (!tag) fail('unknown tag ' + t + ' at ' + (i - 1));
      const attrs = {};
      for (let a = count('attribute count'); a > 0; a--) {
        const ac = take('attribute'), name = ATTRS[ac - 1]; if (!name) fail('unknown attribute ' + ac + ' at ' + (i - 1));
        const kind = take('value kind');
        if (kind === 1) attrs[name] = take('number');
        else if (kind === 2) attrs[name] = str('string');
        else if (kind === 3) {
          const segs = [];
          for (let k = count('path length'); k > 0; k--) {
            const cmd = take('path command'), argc = cmd >= 1 && cmd <= 12 ? ARGS_BY_POS[cmd - 1] : ARGS_BY_LETTER[cmd];
            if (argc === undefined) fail('unknown path command ' + cmd + ' at ' + (i - 1));
            const args = []; for (let k2 = 0; k2 < argc; k2++) args.push(take('path argument'));
            segs.push([cmd, args]);
          }
          attrs[name] = { path: segs };
        } else fail('unknown value kind ' + kind + ' at ' + (i - 1));
      }
      const el = { tag, attrs, text: null, children: [] };
      top.children.push(el); stack.push(el);
    } else if (code === CODE.CONTENT) {
      const s = str('content'); if (top === root) fail('content with nothing open at ' + at);
      top.text = (top.text || '') + s;
    } else if (code === CODE.END) {
      if (top === root) fail('end with nothing open at ' + at);
      stack.pop();
    } else fail('unknown code ' + code + ' at ' + at);
  }
  if (stack.length > 1) fail('short list: ' + (stack.length - 1) + ' entries not closed at its end');
  return root.children;
}

const valueText = (v) => (v === undefined || v === null ? '' : typeof v === 'object' ? 'path' : esc(v));
const textOf = (el) => (el.tag === 'text' && !el.children.length ? esc(el.text || '').trim() : '');

/** The ops of one Wasm draw list; v holds the typed views and the string table the glue reads. */
export function opsOfDrawList(v) {
  const strings = (v && v.strings) || [], ops = [];
  const walk = (els, fn) => { for (const el of els) { fn(el); walk(el.children, fn); } };
  // nodes: every keyed node, with the marks and texts inside it (a node inside a node keeps its own key)
  const inNode = (el, key) => {
    if (el.tag === 'node') { ops.push({ op: 'node', key: el.key }); key = el.key; } else if (key !== null) {
      const ev = el.attrs['data-ev'];
      if (ev !== undefined) { const m = /^([^"|]*)\|([^"|]*)/.exec(valueText(ev)); if (m) ops.push({ op: 'mark', key, ev: m[1] + '|' + m[2] }); }
      const t = textOf(el); if (t) ops.push({ op: 'text', key, text: t });
    }
    for (const c of el.children) inNode(c, key);
  };
  for (const el of decodeBuffer(v && v.nodes, strings, 'nodes')) inNode(el, null);
  const lineOp = (el) => {
    if (el.tag === 'path') ops.push({ op: 'line', stroke: valueText(el.attrs.stroke), dash: valueText(el.attrs['stroke-dasharray']) !== '', arrow: valueText(el.attrs['marker-end']) !== '' });
  };
  walk(decodeBuffer(v && v.lines, strings, 'lines'), (el) => { lineOp(el); const t = textOf(el); if (t) ops.push({ op: 'ltext', text: t }); });
  const over = decodeBuffer(v && v.over, strings, 'over');
  walk(over, lineOp);
  walk(over, (el) => { const t = textOf(el); if (t) ops.push({ op: 'text', key: '', text: t }); });
  return ops;
}

/** The element strings of a list of ops, by the rules of setOf() in layouts.mjs. */
export function elementsOfOps(ops) {
  const out = new Set(), per = {};
  for (const o of ops || []) {
    if (o.op === 'node') out.add('node ' + o.key);
    else if (o.op === 'mark') out.add('mark ' + o.ev);
    else if (o.op === 'text') {
      if (o.key !== '') {
        const f = /^\+(\d+)(?: earlier)?$/.exec(o.text) || (/^(fold:|fx:fold)/.test(o.key) ? /(\d+)/.exec(o.text) : null);
        if (f) out.add('fold ' + o.key + ' ' + f[1]);
      }
      out.add('label ' + o.text);
    } else if (o.op === 'ltext') {
      // a text of the lines layer: no element of setOf (sayingsOfOps reads it)
    } else if (o.op === 'line') {
      const c = (o.stroke || '-') + '|' + (o.dash ? 'dash' : 'solid') + '|' + (o.arrow ? 'arrow' : 'plain');
      per[c] = (per[c] || 0) + 1; out.add('line ' + c + ' ' + per[c]);
    } else throw new Error('elementsOfOps: unknown op ' + JSON.stringify(o));
  }
  return [...out];
}

/** Every element of the JavaScript sets that the Wasm sets lack, as "<layout index>: <element>". Extras pass. The first
 *  page's elements (fp-B2): "held <k>" is met by "node <k>" or by fold counts covering every held box not drawn; "says <k>
 *  <words>" by a "text <k> ..." holding the words (k "*": any), and not judged for a held box that is folded. */
export function missingElements(jsSets, wasmSets) {
  const miss = [];
  (jsSets || []).forEach((s, i) => {
    const got = (wasmSets || [])[i] || [], have = new Set(got);
    const folded = new Set(s.filter((k) => k.startsWith('held ') && !have.has('node ' + k.slice(5))).map((k) => k.slice(5)));
    if (folded.size) { const n = foldCount(got); if (n < folded.size) miss.push(i + ': ' + folded.size + ' finished boxes neither drawn nor folded (fold counts ' + n + ')'); }
    let texts = null;
    for (const k of s) {
      if (k.startsWith('held ')) continue;
      if (k.startsWith('says ')) {
        const sp = k.indexOf(' ', 5), key = k.slice(5, sp), words = norm(k.slice(sp + 1));
        if (folded.has(key)) continue;
        if (!texts) texts = got.filter((x) => x.startsWith('text ')).map((x) => { const j = x.indexOf(' ', 5); return [x.slice(5, j), ' ' + x.slice(j + 1) + ' ']; });
        if (!texts.some(([tk, t]) => (key === '*' || tk === key) && t.includes(' ' + words + ' '))) miss.push(i + ': ' + k);
        continue;
      }
      if (!have.has(k)) miss.push(i + ': ' + k);
    }
  });
  return miss;
}

/** C-020 for one layout: { throws, nan, width, maxW, clean }. result = { error, width, numbers, strings? }. */
export function cleanOf(cfg, result) {
  const r = result || {}, maxW = cfg.maxW, width = r.width;
  const throws = Boolean(r.error);
  // layouts.mjs looks for the words NaN and undefined in what was drawn: here every number must be finite and no string may hold them
  const nan = (r.numbers || []).some((x) => typeof x !== 'number' || !Number.isFinite(x)) || (r.strings || []).some((s) => /NaN|undefined/.test(String(s)));
  const clean = !throws && !nan && typeof width === 'number' && Number.isFinite(width) && width <= maxW + 4;
  return { throws, nan, width, maxW, clean };
}

/** Loads the Wasm build in pkgDir (the contract in the header): run(config) gives { lists, strings, width } of one layout. */
async function loadWasm(pkgDir) {
  const files = fs.readdirSync(pkgDir), wasmFile = files.find((f) => f.endsWith('_bg.wasm'));
  if (!wasmFile) throw new Error('no <name>_bg.wasm in ' + pkgDir);
  const jsFile = path.join(pkgDir, wasmFile.replace(/_bg\.wasm$/, '.js'));
  if (!fs.existsSync(jsFile)) throw new Error('no ' + path.basename(jsFile) + ' beside ' + wasmFile + ' in ' + pkgDir);
  const glue = await import(pathToFileURL(jsFile).href);
  for (const k of ['initSync', 'update', 'input', 'frame', 'state']) if (typeof glue[k] !== 'function') throw new Error('the Wasm build exports no ' + k + '()');
  const exp = glue.initSync({ module: fs.readFileSync(path.join(pkgDir, wasmFile)) }), memory = exp && exp.memory;
  if (!memory) throw new Error('initSync gave no memory');
  const I = layoutInputs(), day = JSON.parse(JSON.stringify(I.D));
  day.measured = I.measured;
  // fp-B2: the replay's data for the replay's configurations, the first-page oracle's for view 0; update() once per switch
  const texts = { replay: JSON.stringify(day) }; let on = null;
  const use = (which) => { if (on === which) return; if (!texts[which]) texts[which] = JSON.stringify(firstPageWasmData(I.fp)); glue.update(texts[which]); on = which; };
  use('replay');
  const run = (config) => {
    use(config.data === FP_DATA ? FP_DATA : 'replay');
    glue.input('set', 0, 0, 0, JSON.stringify(config));
    const at = Array.from(glue.frame(0, config.maxW, 1000, 0));
    if (at.length < 6) throw new Error('frame() returned ' + at.length + ' numbers, not the place and length of nodes, lines and over');
    // FM-29: the views are made fresh from memory.buffer after the frame, and copied before the next call
    const view = (k) => Array.from(new Float64Array(memory.buffer, at[2 * k], at[2 * k + 1]));
    const lists = { nodes: view(0), lines: view(1), over: view(2) }, st = JSON.parse(glue.state());
    if (!Array.isArray(st.strings)) throw new Error('state() gives no strings');
    const width = typeof st.width === 'number' ? st.width : st.bb ? Math.round(st.bb.x1 - st.bb.x0) : NaN;
    return { lists, strings: st.strings, width };
  };
  return { run };
}

/** Runs each configuration through the Wasm build in pkgDir: [{ ops, width, error }] in the order of configs. */
export async function wasmLayouts(pkgDir, configs) {
  const w = await loadWasm(pkgDir);
  return configs.map((config) => {
    try {
      const o = w.run(config);
      return { ops: opsOfDrawList({ ...o.lists, strings: o.strings }), width: o.width, error: null, numbers: [...o.lists.nodes, ...o.lists.lines, ...o.lists.over], strings: o.strings };
    } catch (e) {
      return { ops: [], width: 0, error: String((e && e.stack) || e).split('\n')[0], numbers: [], strings: [] };
    }
  });
}

const median = (xs) => { const s = [...xs].sort((a, b) => a - b), m = s.length >> 1; return !s.length ? 0 : s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
const slowest = (xs) => (xs.length ? Math.max(...xs) : 0);

/** Times fn(config) over all configs, runs times: { runs, perConfig: [{ median, slowest }], total: { median, slowest } } in ms. */
export function timeLayouts(fn, configs, runs = 5) {
  const per = configs.map(() => []), totals = [];
  for (let r = 0; r < runs; r++) {
    let sum = 0;
    configs.forEach((c, i) => { const t0 = performance.now(); fn(c); const d = performance.now() - t0; per[i].push(d); sum += d; });
    totals.push(sum);
  }
  return { runs, perConfig: per.map((xs) => ({ median: median(xs), slowest: slowest(xs) })), total: { median: median(totals), slowest: slowest(totals) } };
}

function readConfigs() {
  let text = '';
  try { text = fs.readFileSync(0, 'utf8'); } catch { text = ''; }
  const line = text.split('\n').find((l) => l.trim().startsWith('{'));
  return line ? JSON.parse(line).configs : layoutInputs().configs;
}

async function main(argv) {
  const at = (k) => { const i = argv.indexOf(k); return i < 0 ? null : argv[i + 1]; };
  const pkg = at('--pkg');
  if (argv.includes('--time')) {
    const I = layoutInputs(), out = { js: timeLayouts((c) => I.layoutPicture(I.D, I.cfgOf(c), I.approx), I.configs.filter((c) => c.data !== FP_DATA)), wasm: null };
    if (pkg) { const w = await loadWasm(pkg); out.wasm = timeLayouts((c) => w.run(c), I.configs); }
    if (at('--out')) fs.writeFileSync(at('--out'), JSON.stringify(out, null, 1));
    console.log(JSON.stringify(out));
    return 0;
  }
  if (!pkg) { console.log('l2-sets.mjs: give --pkg <dir of the Wasm build>, or --time'); return 2; }
  if (argv.includes('--clean')) {
    const configs = layoutInputs().configs, res = await wasmLayouts(pkg, configs);
    let good = 0;
    res.forEach((r, i) => { const c = cleanOf(configs[i], r); if (c.clean) good++; else console.log('NOT CLEAN', i, JSON.stringify(configs[i]), JSON.stringify({ ...c, error: r.error })); });
    console.log(good + ' of ' + configs.length + ' layouts ran clean');
    return good === configs.length ? 0 : 1;
  }
  const res = await wasmLayouts(pkg, readConfigs());
  res.forEach((r, i) => { if (r.error) console.error('layout ' + i + ' failed: ' + r.error); });
  console.log(JSON.stringify(res.map((r) => wasmElements(r.ops))));
  return res.some((r) => r.error) ? 1 : 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
