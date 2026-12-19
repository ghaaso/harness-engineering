// C-020: the layouts that tool/src/build.mjs runs once per view in node (its part after "smoke test in node"), copied here
// so run.mjs never calls build.mjs (that would rewrite tool/index.html). The configurations are the same 88.
// Prints "<clean> of <all> layouts ran clean". Exit 1 when one throws, has NaN or undefined, or is wider than its width + 4.
// step 0.4 (second helper): --configs prints the 88 configurations as one JSON object {how, configs}; --sets prints one JSON line,
// an array with one entry per layout (same order): the elements the picture shows, as strings "node <k>", "mark <kind>|<tag>",
// "fold <k> <n>", "line <class> <i>" (the i-th line of that class: stroke, dash, arrow head) and "label <text>". FM-01.picture
// reads both: the Wasm layout must show every element of each set (more is allowed, so the i-th line of a class counts lines).
// fp-B2 (FIRST-PAGE-ORCH.md (b) 2 and 5, PLAN.md step 7.3; owner: fp1-0011): view 0 is the approved first page. The replay's
// 16 view-0 layouts are replaced by 16 on the first-page oracle (l2-sets.mjs firstPageConfigs: Now and History, widths 1913,
// 1190, 816 and 616, the first level and one box opened), whose sets come from the oracle's facts by the approved picture's
// rules (l2-sets.mjs firstPageSet), not from today's draw.js: today's view 0 is not the approved one. Their narrow layouts
// expect the tree wrapped into rows under its parents (R-009 as approved), never rails: the same set at every width. In the
// plain run a first-page layout is clean when its set is made with no NaN or undefined; its width is C-020's at level 2
// (l2-sets.mjs --clean), on the build. Views 1 to 3 are today's, unchanged.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { TOOL, ROUND9 } from './lib.mjs';
import { FP_DATA, firstPageInputs, firstPageConfigs, firstPageSet } from './l2-sets.mjs';
const require = createRequire(import.meta.url);
const readJson = (f) => { try { return JSON.parse(fs.readFileSync(path.join(TOOL, 'data', f), 'utf8')); } catch { return null; } };
const LJ = readJson('links.json') || { parts: {}, files: {} }, RW = readJson('rw.json') || {};
const links = {};
for (const from of Object.keys(LJ.parts)) {
  const by = new Map();
  for (const l of LJ.parts[from]) { if (l.to === from) continue; const e = by.get(l.to); if (e) e[1]++; else by.set(l.to, [l.to, 1, l.file, l.line]); }
  if (by.size) links[from] = [...by.values()];
}
const dataFile = path.resolve(ROUND9, '..', 'round8', 'clickable', 'shared', 'data.js');
globalThis.window = {};
require(dataFile);
const D = globalThis.window.TOOL_DATA;
const { layoutPicture } = require(path.join(TOOL, 'src', 'draw.js'));
const approx = (t, font) => { const m = /(\d+) ([\d.]+)px/.exec(font); return t.length * (+m[2]) * (+m[1] >= 600 ? 0.56 : 0.52); };
const inn = {}; for (const f of Object.keys(links)) for (const l of links[f]) (inn[l[0]] = inn[l[0]] || []).push([f, l[1], l[2], l[3]]);
const fails = {}; D.events.forEach((e) => { if (e.result === 'failed') (fails[e.session] = fails[e.session] || []).push(e); });
let bad = 0;
const MODE = process.argv.includes('--sets') ? 'sets' : process.argv.includes('--configs') ? 'configs' : '', SETS = [], CONFIGS = [];
const runs = [];
for (const [hh, mm, open] of [[3, 29, 'BR1'], [13, 3, 'BR4'], [0, 5, 'T7'], [14, 45, 'BR4']]) for (const history of [false, true]) for (const maxW of [1913, 816]) for (const level of [1, 2, 3]) runs.push([hh, mm, open, history, maxW, level, null]);
for (const [hh, mm, group] of [[3, 29, ['BR1', 'BR2']], [3, 29, ['BR1', 'BR2', 'HAP', 'UX']], [3, 29, ['T7', 'UX']], [13, 3, ['BR4', 'T7', 'UX']]]) for (const history of [false, true]) for (const maxW of [1913, 1190, 816]) runs.push([hh, mm, group[0], history, maxW, 2, group]);
const FP = firstPageInputs();
for (const c of firstPageConfigs(FP)) runs.push([c.hh, c.mm, c.open, c.history, c.maxW, c.level, c.group, c]);
for (const [hh, mm, open, history, maxW, level, group, fpc] of runs) {
  if (fpc) {   // the first page: its set from the oracle's facts (fp-B2)
    CONFIGS.push(fpc); if (MODE === 'configs') continue;
    let set; try { set = firstPageSet(FP.model, fpc, FP.hooks); } catch (e) { bad++; console.log('THROWS', 'first page', JSON.stringify(fpc), e.stack.split('\n').slice(0, 3).join(' | ')); continue; }
    if (/NaN|undefined/.test(set.join(' ')) || !set.length) { bad++; console.log('FLAW', 'first page', JSON.stringify(fpc)); continue; }
    if (MODE === 'sets') SETS.push(set);
    continue;
  }
  const now = D.minuteOf(6, hh, mm);
  const cfg = { now, level, open, group, history, maxW, mem: {}, hookPass: () => ['hook:window-ceiling'], filesOf: () => [{ part: 'doc:briefs', last: now - 2 }, { part: 'script:lookup', last: now - 60 }], fired: () => true,
    failedEarlier: (sid) => (fails[sid] || []).filter((e) => e.t <= now).map((e) => e.part), rw: (sid) => RW[sid], links: { out: links, inn }, sel: level === 3 ? 'doc:briefs' : '' };
  CONFIGS.push({ now, hh, mm, level, open, group, history, maxW, sel: cfg.sel });
  if (MODE === 'configs') continue;
  let r; try { r = layoutPicture(D, cfg, approx); } catch (e) { bad++; console.log('THROWS', hh, mm, level, history, maxW, group, e.stack.split('\n').slice(0, 3).join(' | ')); continue; }
  if (r.missing) { SETS.push([]); continue; }
  if (MODE === 'sets') SETS.push(setOf(r));
  const all = r.nodes.map((n) => n.html + n.x + ' ' + n.y).join('') + r.lines + r.over, w = Math.round(r.bb.x1 - r.bb.x0);
  if (/NaN|undefined/.test(all) || w > maxW + 4) { bad++; console.log('FLAW', hh, mm, level, history, maxW, group); }
}
if (MODE === 'configs') {
  console.log(JSON.stringify({ how: 'For a config with data "' + FP_DATA + '": firstPageSet of l2-sets.mjs on that first-page oracle (facts.json, data.json). Else layoutPicture(D, cfg, approx) of tool/src/draw.js for each config, in this order. D: window.TOOL_DATA of round8/clickable/shared/data.js. now = D.minuteOf(6, hh, mm). mem {}. hookPass() = ["hook:window-ceiling"]. filesOf() = [{part:"doc:briefs",last:now-2},{part:"script:lookup",last:now-60}]. fired() = true. failedEarlier(sid) = the parts of D.events of sid with result "failed" and t <= now. rw(sid) = tool/data/rw.json[sid]. links.out: per part of tool/data/links.json parts, its targets other than itself as [to, count, file, line] in first-seen order; links.inn: the same turned round as [from, count, file, line]. approx(text, font) = length * px * (weight >= 600 ? 0.56 : 0.52). sel: "doc:briefs" at level 3, else "".', configs: CONFIGS }));
  process.exit(0);
}
if (MODE === 'sets') { console.log(JSON.stringify(SETS)); process.exit(bad ? 1 : 0); }
console.log((runs.length - bad) + ' of ' + runs.length + ' layouts ran clean');
process.exit(bad ? 1 : 0);

function setOf(r) {
  const out = new Set(), texts = (h) => [...String(h).matchAll(/<text\b[^>]*>([^<]*)<\/text>/g)].map((m) => m[1].trim()).filter(Boolean);
  for (const n of r.nodes) {
    out.add('node ' + n.k);
    for (const m of String(n.html).matchAll(/data-ev="([^"|]*)\|([^"|]*)/g)) out.add('mark ' + m[1] + '|' + m[2]);
    // a fold: "+N" or "+N earlier" anywhere, or the first number of a fold node (fold:<folder>, fx:fold)
    for (const t of texts(n.html)) { const f = /^\+(\d+)(?: earlier)?$/.exec(t) || (/^(fold:|fx:fold)/.test(n.k) ? /(\d+)/.exec(t) : null); if (f) out.add('fold ' + n.k + ' ' + f[1]); out.add('label ' + t); }
  }
  const per = {};
  for (const m of String(r.lines).concat(String(r.over || '')).matchAll(/<(path|line|polyline)\b([^>]*)>/g)) {
    const a = m[2], at = (k) => ((new RegExp(k + '="([^"]*)"')).exec(a) || [])[1] || '';
    const c = (at('stroke') || '-') + '|' + (at('stroke-dasharray') ? 'dash' : 'solid') + '|' + (at('marker-end') ? 'arrow' : 'plain');
    per[c] = (per[c] || 0) + 1; out.add('line ' + c + ' ' + per[c]);
  }
  for (const t of texts(r.over || '')) out.add('label ' + t);
  return [...out];
}
