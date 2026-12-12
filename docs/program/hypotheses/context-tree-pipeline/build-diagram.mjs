// The session tree in harness kit v2: five lanes, one pipeline. Writes SVG and draw.io.
// Run: node docs/program/hypotheses/context-tree-pipeline/build-diagram.mjs
// PNG: bash docs/program/pipeline-diagram/build/shoot.sh <this folder>/context-tree-pipeline.svg <this folder>/context-tree-pipeline.png
// Content: the Picture section of CONTEXT-TREE-PIPELINE-2026-12-02.md (nothing added, nothing cut).
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const here = dirname(fileURLToPath(import.meta.url));
const W = 1880;
const K = { // fill, stroke
  prog: ['#dbeafe', '#1d4ed8'], sess: ['#fef3c7', '#b45309'], both: ['#dcfce7', '#15803d'], train: ['#f3e8ff', '#7e22ce'],
};
const INK = '#111827', MUTE = '#4b5563', LINE = '#374151';
const SW = 160, SG = 28, X0 = 150;               // slot width, gap between slots, first slot x
const slotX = (n) => X0 + (n - 1) * (SW + SG);   // n = 1..9
const corrX = (g) => X0 - SG / 2 + g * (SW + SG); // corridor g = 0..9: left of slot g+1
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// ---------- content
const LANES = [
  { id: 'A', name: 'Kit v2: one job', note: 'green: programs and model sessions', kind: 'both', steps: [
    ['prog', 'Code map and memory', ['names and their users', 'what changed together', 'one map shared']],
    ['both', 'Gate picks the lane', ['one session', 'site pipeline', 'search']],
    ['both', 'Plan and load sites', ['planners by levels', 'site record and prefix loaded ahead']],
    ['prog', 'Dispatcher hands out work', ['claims and leases', 'finishes soonest (rule 10)', 'routing test beside it']],
    ['sess', 'Worker acts', ['one place', 'proposes, never writes the user\'s files']],
    ['prog', 'Sorter checks', ['cheap checks in order', 'refusal checks']],
    ['prog', 'Landing line', ['batches', 'classes each change', 'tells readers']],
    ['both', 'Whole check and lenses', ['check beside the work', 'lens reads landed work']],
    ['prog', 'Hand back', ['whole check on the result', 'user\'s code changed once']],
  ] },
  { id: 'B', name: 'Window part: one session', note: 'green', kind: 'both', steps: [
    ['prog', 'Start small', ['catalog', 'site prefix', 'start packet']],
    ['prog', 'Hook at each act', ['takes the act\'s features']],
    ['prog', 'Deliver, refuse, check names', ['binding whole', 'headlines', 'names that do not exist']],
    ['prog', 'Gate on what enters', ['read cut to the place', 'big output kept in the record', 'bulk work in a child window']],
    ['sess', 'Act runs', []],
    ['sess', 'File the entry', ['one claim each', 'at every place boundary']],
    ['prog', 'Route the next unit', ['stay, split or merge', 'one test']],
    ['prog', 'Backstop line', ['compaction blocked', 'reaching it logged']],
  ], extra: [[9, 'prog', 'Set points', ['moved by the counts', 'between jobs'], 'tagB']] },
  { id: 'C', name: 'Lookup', note: 'blue: programs, no model', kind: 'prog', steps: [
    ['prog', 'Question record', ['kind', 'text', 'names', 'features', 'scrubbed']],
    ['prog', 'Find candidates', ['entries by reach and keys', 'code by channels']],
    ['prog', 'Check each one', ['stale', 'state', 'witness']],
    ['prog', 'Binding first', ['by exact reach', 'never ranked away']],
    ['prog', 'Score the rest', ['untrained score, or ranker if admitted'], { socket: true }],
    ['prog', 'Cut and pack', ['one cost rule', 'within budget']],
  ], extra: [[7, 'prog', 'Set points', ['moved by the counts', 'between jobs'], 'tagC']] },
  { id: 'D', name: 'Knowledge store', note: 'blue; the text of an entry is written by an amber session', kind: 'prog', steps: [
    ['prog', 'File as written', ['journal', 'never overwritten']],
    ['prog', 'Test at entry', ['form', 'names resolve', 'repeat or contradiction']],
    ['prog', 'Unconfirmed: a hint', []],
    ['prog', 'Witness', ['check passes', 'use then pass', 'owner\'s word', 'lens: only against']],
    ['prog', 'Settled: binding', []],
    ['prog', 'Invalidate on change', ['footprint differs', 'escaping change']],
    ['prog', 'Upkeep off the path', ['views by worth', 'promote to start', 'cold']],
    ['prog', 'Counts for set points', ['misses', 'unused deliveries', 'never zero for unknown']],
  ], sub: [[5, 'prog', 'Contested', 'sub5']] },
  { id: 'E', name: 'Trained ranker: a slot', note: 'purple: trained once, empty until admitted', kind: 'train', steps: [
    ['train', 'Train on many repositories', ['whole repositories held out']],
    ['train', 'Calibrate on unseen ones', []],
    ['train', 'Admission test', ['per kind', 'against the untrained path']],
    ['train', 'Serve, or slot stays empty', []],
    ['prog', 'Shadow check per repository', ['falls back if worse']],
  ], sub: [[4, 'prog', 'Untrained path serves', 'sub4']] },
];
// edges: [from, to, label, opts]; refs: 'A1' = lane A step 1; 'tagB','tagC' extra boxes; 'sub5' etc
const EDGES = [
  ['A1', 'C2', 'names, users, reach'],
  ['A1', 'E1', 'same index'],
  ['A1', 'E5', 'same index'],
  ['C6', 'A3', 'ranked part of the map'],
  ['A3', 'B1', 'site prefix'],
  ['A4', 'B7', 'which window', { both: true, dot: [1] }],
  ['A5', 'B2', 'each tool call'],
  ['B2', 'C1', 'act features'],
  ['C6', 'B3', 'delivered text', { dot: [2, 3] }],
  ['D5', 'C2', 'entries and keys'],
  ['D3', 'C2', 'hints and keys'],
  ['D6', 'C3', 'stale marks'],
  ['E4', 'C5s', 'chance per item (only when admitted)', { dash: true }],
  ['B6', 'D1', 'new claim'],
  ['A6', 'D4', 'check results', { dot: [6] }],
  ['A8', 'D4', 'check results', { dot: [6] }],
  ['A7', 'D6', 'escaping change'],
  ['D5', 'A6', 'refusal checks'],
  ['D7', 'B1', 'promoted to catalog and site record', { dot: [5] }],
  ['D8', 'tagB', 'counts to set points', { dot: [8] }],
  ['D8', 'tagC', 'counts to set points', { dot: [8] }],
  ['D8', 'E5', 'outcome log', { dot: [7] }],
  ['A6', 'A5', 'failure back', { dash: true }],
  ['A8', 'A4', 'fault re-opens place', { dash: true }],
];
const OPEN = ['1 speed against tokens', '2 one hook budget', '3 time per act', '4 site record against views', '5 promotion against loaded prefixes',
  '6 which entry a pass witnesses', '7 log shaped by delivery', '8 loops on shared errors', '9 edit set against need', '10 one entry form',
  '11 entries across repositories', '12 one start packet', '13 entries from discarded work', '14 diff arm at kit gates', '15 order of bring-up', '16 no card, no checks'];

// ---------- text wrapping and box sizes
const cw = (fs, bold) => fs * (bold ? 0.56 : 0.5);
function wrap(s, w, fs, bold) {
  const max = Math.max(6, Math.floor(w / cw(fs, bold))); const out = []; let cur = '';
  for (const word of s.split(' ')) {
    if ((cur + ' ' + word).trim().length > max && cur) { out.push(cur); cur = word; } else cur = (cur + ' ' + word).trim();
  }
  if (cur) out.push(cur); return out;
}
const TS = 15.5, FS = 13.5, LH = 18;
function layoutBox(kind, title, items, w = SW) {
  const tl = wrap(title, w - 20, TS, true);
  const il = items.map((t) => wrap(t, w - 30, FS, false));
  const lines = il.reduce((a, l) => a + l.length, 0);
  return { tl, il, h: 14 + tl.length * 20 + (items.length ? 4 : 0) + lines * LH + (items.length ? (items.length - 1) * 3 : 0) + 12 };
}
// lane geometry
const laneBoxes = {}; // ref -> {x,y,w,h,...}
const lanePos = [];
const pre = LANES.map((L) => {
  const steps = L.steps.map((s) => ({ s, lay: layoutBox(s[0], s[1], s[2]) }));
  const extra = (L.extra || []).map((e) => ({ e, lay: layoutBox(e[1], e[2], e[3]) }));
  const mainH = Math.max(...steps.map((x) => x.lay.h), ...extra.map((x) => x.lay.h));
  const subs = (L.sub || []).map((e) => ({ e, lay: layoutBox(e[1], e[2], []) }));
  return { L, steps, extra, mainH, subH: subs.length ? 22 + 50 : 0, subs };
});
// channels: count per gap (gap k lies below lane k)
const gapCount = LANES.map(() => 0);
const laneIdx = (r) => 'ABCDE'.indexOf(r[0]);
const resolved = EDGES.map((e) => {
  const [f, t, label, o = {}] = e;
  const fl = laneIdx(f), tl = f === t ? fl : t.startsWith('tag') ? (t === 'tagB' ? 1 : 2) : laneIdx(t);
  let gs, gt, exit, enter;
  if (fl === tl) { gs = gt = fl; exit = 'b'; enter = 'b'; }
  else if (tl > fl) { gs = fl; gt = tl - 1; exit = 'b'; enter = 't'; }
  else { gs = fl - 1; gt = tl; exit = 't'; enter = 'b'; }
  const r = { f, t, label, o, fl, tl, gs, gt, exit, enter };
  r.cs = gapCount[gs]++; if (gt !== gs) r.ct = gapCount[gt]++; else r.ct = r.cs;
  return r;
});
const GAP0 = 30, CH = 24;
const gapH = gapCount.map((n, i) => (i < LANES.length - 1 ? GAP0 + n * CH + (pre[i + 1] ? 0 : 0) : 0));
let y = 118; // below title
pre.forEach((p, i) => { p.y = y; p.h = p.mainH + p.subH + 16; y += p.h + gapH[i]; });
// gaps in this layout: gap i between lane i and lane i+1 ; the last gap leads to the strip (unused)
const gapTop = (i) => pre[i].y + pre[i].h; // channel y = gapTop + 16 + idx*CH
const chanY = (g, idx) => gapTop(g) + 16 + idx * CH;
const bottomOfLanes = y - gapH[4];

// register boxes
pre.forEach((p, li) => {
  p.steps.forEach((st, i) => { laneBoxes[LANES[li].id + (i + 1)] = { x: slotX(i + 1), y: p.y + 8, w: SW, h: p.mainH, kind: st.s[0], title: st.s[1], lay: st.lay, num: i + 1, opt: st.s[3] || {}, lane: li }; });
  p.extra.forEach((x) => { laneBoxes[x.e[4]] = { x: slotX(x.e[0]), y: p.y + 8, w: SW, h: p.mainH, kind: x.e[1], title: x.e[2], lay: x.lay, tag: true, lane: li, dashed: true }; });
  p.subs.forEach((x) => { const par = laneBoxes[LANES[li].id + x.e[0]]; laneBoxes[x.e[3]] = { x: par.x, y: par.y + par.h + 22, w: SW, h: 50, kind: x.e[1], title: x.e[2], lay: x.lay, sub: true, lane: li, parent: par }; });
});
// ---------- output buffers
const svg = [], cells = []; let cid = 2;
function rect(x, y, w, h, fill, stroke, o = {}) {
  svg.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${o.rx ?? 8}" fill="${fill}" stroke="${stroke}" stroke-width="${o.sw ?? 1.6}"${o.dash ? ' stroke-dasharray="6 4"' : ''}${o.op ? ` opacity="${o.op}"` : ''}/>`);
}
function txt(x, y, s, fs, o = {}) {
  svg.push(`<text x="${x}" y="${y}" font-size="${fs}" font-weight="${o.bold ? 600 : 400}" fill="${o.fill || INK}"${o.anchor ? ` text-anchor="${o.anchor}"` : ''}>${esc(s)}</text>`);
}
function cellBox(x, y, w, h, fill, stroke, html, o = {}) {
  cells.push(`<mxCell id="${cid++}" value="${esc(html)}" style="rounded=1;arcSize=6;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacingLeft=8;spacingTop=4;fillColor=${fill};strokeColor=${stroke};fontSize=11;${o.dash ? 'dashed=1;' : ''}${o.style || ''}" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
}
function cellText(x, y, w, h, s, fs, o = {}) {
  cells.push(`<mxCell id="${cid++}" value="${esc(s)}" style="text;html=1;align=${o.align || 'left'};verticalAlign=middle;whiteSpace=wrap;fontSize=${Math.round(fs - 1.5)};${o.bold ? 'fontStyle=1;' : ''}fontColor=${o.fill || INK};${o.bg ? 'labelBackgroundColor=#ffffff;' : ''}" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
}
// ---------- lanes (background, label, boxes)
const lineLayer = [], chipLayer = [];
pre.forEach((p, li) => {
  const L = p.L; const [lf, ls] = K[L.kind];
  svg.push(`<rect x="12" y="${p.y}" width="${W - 24}" height="${p.h}" rx="12" fill="${lf}" fill-opacity="0.38" stroke="${ls}" stroke-opacity="0.5" stroke-width="1.2"/>`);
  cells.push(`<mxCell id="${cid++}" value="" style="rounded=1;arcSize=3;fillColor=${lf};strokeColor=${ls};opacity=40;" vertex="1" parent="1"><mxGeometry x="12" y="${p.y}" width="${W - 24}" height="${p.h}" as="geometry"/></mxCell>`);
  txt(26, p.y + 38, L.id, 30, { bold: true, fill: ls });
  const nl = wrap(L.name, 98, 15, true); nl.forEach((l, i) => txt(26, p.y + 66 + i * 19, l, 15, { bold: true }));
  const nn = wrap(L.note, 100, 12.5, false); nn.forEach((l, i) => txt(26, p.y + 66 + nl.length * 19 + 6 + i * 16, l, 12.5, { fill: MUTE }));
  cellText(20, p.y + 8, 112, p.h - 16, `<b>${L.id}  ${esc(L.name)}</b><br><font color="${MUTE}">${esc(L.note)}</font>`, 13, {});
});
function drawBox(key, b) {
  const [fill, stroke] = K[b.kind];
  rect(b.x, b.y, b.w, b.h, fill, stroke, { dash: b.dashed, sw: b.sub ? 1.4 : 1.8 });
  let ty = b.y + 14 + 6;
  const num = b.num ? `${b.num}. ` : '';
  const html = [];
  b.lay.tl.forEach((l, i) => { txt(b.x + 10, ty, (i === 0 ? num : '') + l, TS, { bold: true }); ty += 20; });
  html.push(`<b>${esc(num + b.title)}</b>`);
  if (b.lay.il.length) ty += 2;
  b.lay.il.forEach((ls) => { ls.forEach((l, i) => { txt(b.x + 10, ty, (i === 0 ? '• ' : '   ') + l, FS); ty += LH; }); ty += 3; });
  const items = [...b.lay.il].map((ls) => '• ' + ls.join(' '));
  cellBox(b.x, b.y, b.w, b.h, fill, stroke, html.concat(items).join('<br>'), { dash: b.dashed });
  if (b.opt && b.opt.socket) {
    const sx = b.x + b.w - 74, sy = b.y + b.h - 8;
    rect(sx, sy, 60, 16, K.train[0], K.train[1], { rx: 4, sw: 1.6 });
    txt(sx + 30, sy + 12.5, 'socket', 12, { anchor: 'middle', fill: K.train[1], bold: true });
    cellBox(sx, sy, 60, 16, K.train[0], K.train[1], 'socket', { style: 'align=center;spacingLeft=0;spacingTop=0;' });
    b.sock = { x: sx + 30, y: sy + 16 };
  }
}
// ---------- ports and routing
const ports = {}; // key+side -> count
function port(ref, side) {
  const b = ref === 'C5s' ? { x: laneBoxes.C5.x + laneBoxes.C5.w - 74, w: 60, y: laneBoxes.C5.y + laneBoxes.C5.h + 8, h: 0 } : laneBoxes[ref];
  const k = ref + side; const n = ports[k] || 0; ports[k] = n + 1;
  const total = EDGES.length; // spread: offsets alternate around centre
  const off = [0, -16, 16, -32, 32, -46, 46][n] ?? (n * 6);
  const x = ref === 'C5s' ? b.x + 30 + (n ? (n % 2 ? -12 : 12) : 0) : b.x + b.w / 2 + off;
  const yy = ref === 'C5s' ? b.y : side === 't' ? b.y : b.y + b.h;
  return [x, yy];
}
const corrUse = {};
function pickCorr(sx, tx, sl, tl) {
  const lo = Math.min(sx, tx), hi = Math.max(sx, tx); let best = null;
  for (let g = 0; g <= 9; g++) {
    const cx = corrX(g); if (cx < lo - 4 || cx > hi + 4) continue;
    const u = corrUse[g] || 0; const score = u * 1000 + Math.abs(cx - (sx + tx) / 2);
    if (best === null || score < best.score) best = { g, score };
  }
  if (!best) { let g = Math.round((((sx + tx) / 2) - X0 + SG / 2) / (SW + SG)); g = Math.max(0, Math.min(9, g)); best = { g }; }
  const n = corrUse[best.g] || 0; corrUse[best.g] = n + 1;
  return corrX(best.g) + [0, -5, 5, -10, 10, -15, 15, -20, 20][n % 9];
}
const chips = [];
function route(r) {
  const fromRef = r.f, toRef = r.t;
  const [sx, sy] = port(fromRef, r.exit); const [tx, ty] = port(toRef === 'C5s' ? 'C5s' : toRef, r.enter);
  const cyS = chanY(r.gs, r.cs), cyT = chanY(r.gt, r.ct);
  let pts;
  if (r.fl === r.tl) { // same lane, back arc
    pts = [[sx, sy], [sx, cyS], [tx, cyS], [tx, ty]];
  } else if (r.gs === r.gt) {
    pts = [[sx, sy], [sx, cyS], [tx, cyS], [tx, ty]];
  } else {
    const cx = pickCorr(sx, tx, r.fl, r.tl);
    pts = [[sx, sy], [sx, cyS], [cx, cyS], [cx, cyT], [tx, cyT], [tx, ty]];
  }
  // compress duplicate points
  pts = pts.filter((p, i) => i === 0 || p[0] !== pts[i - 1][0] || p[1] !== pts[i - 1][1]);
  const dash = r.o.dash ? ' stroke-dasharray="7 5"' : '';
  const mk = `marker-end="url(#ah)"${r.o.both ? ' marker-start="url(#ah)"' : ''}`;
  lineLayer.push(`<path d="M ${pts.map((p) => p.join(' ')).join(' L ')}" fill="none" stroke="${LINE}" stroke-width="1.9" stroke-linejoin="round"${dash} ${mk}/>`);
  const [a, b] = [pts[0], pts[pts.length - 1]], mid = pts.slice(1, -1);
  cells.push(`<mxCell id="${cid++}" style="endArrow=block;${r.o.both ? 'startArrow=block;' : ''}html=1;rounded=0;strokeColor=${LINE};strokeWidth=2;${r.o.dash ? 'dashed=1;' : ''}" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${a[0]}" y="${a[1]}" as="sourcePoint"/><mxPoint x="${b[0]}" y="${b[1]}" as="targetPoint"/>${mid.length ? `<Array as="points">${mid.map((p) => `<mxPoint x="${p[0]}" y="${p[1]}"/>`).join('')}</Array>` : ''}</mxGeometry></mxCell>`);
  // label chip: on the longest horizontal segment at the target channel
  let best = null;
  for (let i = 0; i + 1 < pts.length; i++) if (pts[i][1] === pts[i + 1][1] && pts[i][0] !== pts[i + 1][0]) {
    const len = Math.abs(pts[i][0] - pts[i + 1][0]); const pref = (r.tl === r.fl || r.gs === r.gt || i >= 2) ? 1 : 0;
    if (!best || pref > best.pref || (pref === best.pref && len > best.len)) best = { i, len, pref };
  }
  if (best) chips.push({ r, a: pts[best.i], b: pts[best.i + 1], y: pts[best.i][1] });
}
resolved.forEach(route);
// chips placed on their horizontal runs, nudged apart horizontally when sharing a channel
function chipW(s, dots) { return Math.round(s.length * 6.3) + 12 + (dots ? dots.length * 20 : 0); }
const placed = [];
chips.forEach((c) => {
  const dots = c.r.o.dot || []; const w = chipW(c.r.label, dots), h = 18;
  const lo = Math.min(c.a[0], c.b[0]), hi = Math.max(c.a[0], c.b[0]);
  let x = Math.max(lo + 4, Math.min((lo + hi) / 2 - w / 2, hi - w - 4));
  if (hi - lo < w + 8) x = (lo + hi) / 2 - w / 2;
  let tries = 0;
  while (placed.some((p) => Math.abs(p.y - c.y) < h && x < p.x + p.w + 4 && x + w + 4 > p.x) && tries < 60) { x += 14; tries++; }
  placed.push({ x, y: c.y, w });
  chipLayer.push({ x, y: c.y - h / 2, w, h, label: c.r.label, dots });
});
// ---------- draw: lines first, then boxes (box edges stay clean), then chips
Object.entries(laneBoxes).forEach(([k, b]) => drawBox(k, b));
// arrows within a lane, left to right
pre.forEach((p, li) => {
  const id = LANES[li].id; const n = p.steps.length;
  for (let i = 1; i < n; i++) { const a = laneBoxes[id + i], b = laneBoxes[id + (i + 1)]; inLane([a.x + a.w, a.y + a.h / 2], [b.x, b.y + b.h / 2]); }
});
function inLane(a, b, dash) {
  lineLayer.push(`<path d="M ${a.join(' ')} L ${b.join(' ')}" stroke="${LINE}" stroke-width="2.4"${dash ? ' stroke-dasharray="6 4"' : ''} fill="none" marker-end="url(#ah)"/>`);
  cells.push(`<mxCell id="${cid++}" style="endArrow=block;html=1;strokeColor=${LINE};strokeWidth=2;${dash ? 'dashed=1;' : ''}" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${a[0]}" y="${a[1]}" as="sourcePoint"/><mxPoint x="${b[0]}" y="${b[1]}" as="targetPoint"/></mxGeometry></mxCell>`);
}
// sub-branches: Contested (solid), Untrained path serves (dashed: slot empty)
{ const d5 = laneBoxes.D5, c = laneBoxes.sub5; inLane([d5.x + d5.w / 2, d5.y + d5.h], [c.x + c.w / 2, c.y]);
  const e4 = laneBoxes.E4, u = laneBoxes.sub4; inLane([e4.x + e4.w / 2, e4.y + e4.h], [u.x + u.w / 2, u.y], true);
  txt(u.x + u.w / 2 + 8, e4.y + e4.h + 15, 'empty', 12, { fill: MUTE });
  txt(c.x + c.w / 2 + 8, d5.y + d5.h + 15, 'in doubt', 12, { fill: MUTE }); }
// untrained path serves also feeds score the rest: note in its box
// ---------- title, key, strip
const titleY = 38;
const head = [];
head.push(`<text x="24" y="${titleY}" font-size="26" font-weight="600" fill="${INK}">Session tree in harness kit v2: one pipeline with the knowledge store and a trained ranker</text>`);
head.push(`<text x="24" y="${titleY + 26}" font-size="15" fill="${MUTE}">Nothing built. A design for testing. Each lane is one piece, a pipeline of steps left to right; the lanes are joined by the labelled lines.</text>`);
cellText(24, 10, 1200, 34, 'Session tree in harness kit v2: one pipeline with the knowledge store and a trained ranker', 26, { bold: true });
cellText(24, 44, 1200, 24, 'Nothing built. A design for testing.', 15, { fill: MUTE });
// key at top right
{ const kx = 1230, ky = 14; const items = [['prog', 'program, no model'], ['sess', 'model session'], ['both', 'both'], ['train', 'trained slot']];
  let x = kx; items.forEach(([k, l]) => { head.push(`<rect x="${x}" y="${ky}" width="22" height="15" rx="3" fill="${K[k][0]}" stroke="${K[k][1]}" stroke-width="1.5"/><text x="${x + 28}" y="${ky + 13}" font-size="13.5" fill="${INK}">${esc(l)}</text>`);
    cells.push(`<mxCell id="${cid++}" value="" style="rounded=1;fillColor=${K[k][0]};strokeColor=${K[k][1]};" vertex="1" parent="1"><mxGeometry x="${x}" y="${ky}" width="22" height="15" as="geometry"/></mxCell>`);
    cellText(x + 26, ky - 3, 120, 20, l, 13.5); x += 28 + l.length * 7.3 + 22; });
  head.push(`<path d="M ${kx} ${ky + 38} L ${kx + 50} ${ky + 38}" stroke="${LINE}" stroke-width="1.9" stroke-dasharray="7 5" marker-end="url(#ah)"/><text x="${kx + 60}" y="${ky + 43}" font-size="13.5" fill="${INK}">dashed: only sometimes, or work going back</text>`);
  head.push(`<circle cx="${kx + 430}" cy="${ky + 38}" r="9" fill="#ffffff" stroke="#b91c1c" stroke-width="1.6"/><text x="${kx + 430}" y="${ky + 42.5}" font-size="11.5" font-weight="600" text-anchor="middle" fill="#b91c1c">n</text><text x="${kx + 446}" y="${ky + 43}" font-size="13.5" fill="${INK}">an open point (list below)</text>`);
  cells.push(`<mxCell id="${cid++}" style="endArrow=block;html=1;strokeColor=${LINE};dashed=1;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${kx}" y="${ky + 38}" as="sourcePoint"/><mxPoint x="${kx + 50}" y="${ky + 38}" as="targetPoint"/></mxGeometry></mxCell>`);
  cellText(kx + 56, ky + 28, 360, 20, 'dashed: only sometimes, or work going back', 13.5);
  cellText(kx + 446, ky + 28, 330, 20, '(n) an open point (list below)', 13.5); }
// strip of open points
const stripY = bottomOfLanes + 24;
{ const sx = 24; const cols = 4; const colW = (W - 48) / cols; const rows = Math.ceil(OPEN.length / cols); const sh = 48 + rows * 26 + 10;
  head.push(`<rect x="12" y="${stripY}" width="${W - 24}" height="${sh}" rx="10" fill="#ffffff" stroke="#9ca3af" stroke-width="1.4"/>`);
  head.push(`<text x="26" y="${stripY + 28}" font-size="16" font-weight="600" fill="${INK}">The sixteen open points of how the pieces cooperate (listed, not settled)</text>`);
  cellBox(12, stripY, W - 24, sh, '#ffffff', '#9ca3af', '<b>The sixteen open points of how the pieces cooperate (listed, not settled)</b><br>' + OPEN.join(' &nbsp; | &nbsp; '), {});
  OPEN.forEach((o, i) => { const c = i % cols, r = Math.floor(i / cols); head.push(`<text x="${26 + c * colW}" y="${stripY + 56 + r * 26}" font-size="14.5" fill="${INK}">${esc(o)}</text>`); });
  var H = Math.round(stripY + sh + 16); }
// ---------- chips svg
const chipSvg = [];
chipLayer.forEach((c) => {
  chipSvg.push(`<rect x="${c.x}" y="${c.y}" width="${c.w}" height="${c.h}" rx="9" fill="#ffffff" stroke="#9ca3af" stroke-width="1"/>`);
  let tx = c.x + 7;
  c.dots.forEach((d) => { chipSvg.push(`<circle cx="${tx + 8}" cy="${c.y + 9}" r="8" fill="#ffffff" stroke="#b91c1c" stroke-width="1.6"/><text x="${tx + 8}" y="${c.y + 13}" font-size="11.5" font-weight="600" text-anchor="middle" fill="#b91c1c">${d}</text>`); tx += 20; });
  chipSvg.push(`<text x="${tx}" y="${c.y + 13.2}" font-size="12.5" fill="${INK}">${esc(c.label)}</text>`);
  cellText(c.x, c.y, c.w, c.h, (c.dots.length ? c.dots.map((d) => `(${d}) `).join('') : '') + c.label, 12.5, { bg: true, align: 'center' });
});
// order: lane bands + boxes are in svg[]; lines must lie under boxes but over the lane bands. Rebuild order.
const bands = svg.filter((s) => s.startsWith('<rect x="12"') || /font-size="(30|15|12.5)"/.test(s) && s.includes('x="26"'));
const rest = svg.filter((s) => !bands.includes(s));
const out = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Segoe UI, Arial, sans-serif">
<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="${LINE}"/></marker></defs>
<rect width="${W}" height="${H}" fill="#ffffff"/>
${head.join('\n')}
${bands.join('\n')}
${lineLayer.join('\n')}
${rest.join('\n')}
${chipSvg.join('\n')}
</svg>
`;
fs.writeFileSync(join(here, 'context-tree-pipeline.svg'), out);
const drawio = `<mxfile host="app.diagrams.net"><diagram name="Session tree in harness kit v2" id="context-tree-pipeline"><mxGraphModel dx="${W}" dy="${H}" grid="0" page="1" pageWidth="${W}" pageHeight="${H}"><root><mxCell id="0"/><mxCell id="1" parent="0"/>
${cells.join('\n')}
</root></mxGraphModel></diagram></mxfile>
`;
fs.writeFileSync(join(here, 'context-tree-pipeline.drawio'), drawio);
console.log(`svg ${out.length} bytes, drawio ${drawio.length} bytes, ${cells.length} cells, ${W}x${H}`);
