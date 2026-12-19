// Draws the final pipeline once, as an SVG picture and as a draw.io file with the same layout.
// Usage: node build-diagram.mjs   (writes kit-final.svg and kit-final.drawio beside this file)
// The PNG is a headless-browser screenshot of the SVG. Plain words only; no paths, ids or codes.
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { STEPS, LOOPS, QUEUES, SIDE, LIMITS, PACE } from './steps-data.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const W = 2340;
const FONT = 'Segoe UI, Arial, sans-serif';
const INK = '#1f2933', SOFT = '#3b4654', GREY = '#5b6673', LOOP = '#6a3d9a', QUEUE = '#c2185b', RECORD = '#9aa5b1';
const KIND = {
  program: { fill: '#e6eef8', stroke: '#35639b', name: 'a program' },
  model: { fill: '#fcecc8', stroke: '#9a6208', name: 'a model request' },
  person: { fill: '#e2f1e5', stroke: '#3d7d4f', name: 'the person' },
};
const LANEFILL = { 1: '#f7fbf7', 2: '#f7f9fc', 3: '#fff9ec', 4: '#f7f9fc', 5: '#f4f6f9' };
const LANETITLE = { 1: 'The person', 2: 'Programs that prepare', 3: 'Model requests: one request each, no tools', 4: 'Programs that check and join', 5: 'The controller and the meter' };
const U = 260, BW = 190, X0 = 150, U3 = 360, LR = 2150;
const xe = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const cwOf = (size, bold) => size * (bold ? 0.56 : 0.54);
function wrap(t, px, size = 12, bold = false) {
  const cw = cwOf(size, bold), n = Math.max(4, Math.floor(px / cw)); const out = []; let cur = '';
  for (const w of String(t).split(' ')) { if (cur && (cur + ' ' + w).length > n) { out.push(cur); cur = w; } else cur = cur ? cur + ' ' + w : w; }
  if (cur) out.push(cur); return out;
}
const lh = (size) => Math.round(size * 1.28);

// ---------- model
const lanes = [], boxes = [], tiny = [], texts = [], paths = [], rects = [], bars = [];
function lab(text, x, y, o = {}) {
  const size = o.size || 12, w = o.w || 200; const lines = o.lines || wrap(text, w, size, o.bold);
  const t = { lines, x, y, w, size, align: o.align || 'start', color: o.color || INK, bold: !!o.bold, italic: !!o.italic, halo: o.halo !== false };
  texts.push(t); return lines.length * lh(size);
}
const P = (pts, o = {}) => paths.push({ pts, kind: o.kind || 'fwd', src: o.src, dst: o.dst, arrow: o.arrow !== false, w: o.w });
const R = (x, y, w, h, o = {}) => rects.push({ x, y, w, h, fill: o.fill || 'none', stroke: o.stroke || 'none', sw: o.sw || 1, rx: o.rx ?? 6 });
function queueMark(x, y) { for (let i = 0; i < 3; i++) bars.push({ x: x + i * 7, y, w: 5, h: 15 }); }

// ---------- placement
const PL = { 1: ['A', 1, 0], 2: ['A', 2, 1], 3: ['A', 2, 2], 4: ['A', 3, 3], 5: ['A', 3, 4], 6: ['A', 4, 5], 7: ['A', 2, 6], 8: ['A', 2, 7],
  9: ['B', 2, 0], 10: ['B', 5, 0], 11: ['B', 3, 1], 20: ['B', 5, 3], 12: ['B', 4, 4], 13: ['B', 4, 5], 14: ['B', 3, 6],
  15: ['C', 4, 0], 16: ['C', 4, 1], 17: ['C', 4, 2], 18: ['C', 4, 3], 19: ['C', 1, 4] };
const COUNTED = [4, 5, 14];
const stepOf = (n) => STEPS.find((s) => s.n === n);
const sx = (n) => { const [r, , c] = PL[n]; return r === 'C' ? X0 + U3 * c : X0 + U * c; };
const sw = (n) => (n === 11 ? 2 * U + BW : BW);
const capLines = (s) => (s.from ? wrap('from ' + s.from, sw(s.n) - 4, 12).length : 0);
function boxH(s) {
  const w = sw(s.n); const l1 = wrap(s.label, w - 46, 13, true).length, l2 = wrap(s.small, w - 22, 12).length;
  return 10 + l1 * lh(13) + 6 + l2 * lh(12) + 12 + (s.n === 11 ? 44 : 0) + (COUNTED.includes(s.n) ? 18 : 0);
}
const ROWS = [
  { id: 'A', lanes: ['1', '2', 'band', '3', '4'], title: 'Getting ready: steps 1 to 8' },
  { id: 'B', lanes: ['2', '3', '4', '5'], title: 'The round, first half: steps 9 to 14, with the controller (steps 10 and 20)' },
  { id: 'C', lanes: ['1', '4'], title: 'The round, second half: steps 15 to 19' },
];
const EXTRA = { A3: 50, B4: 50, B5: 66, C4: 72, B2: 4 };
const PADT = 36, PADB = 14, BANDH = 212;
const laneTop = {}, laneH = {}, rowTop = {}, rowBot = {};
const GAP = { AB: 150, BC: 180 };
let cy = 205;
for (const row of ROWS) {
  rowTop[row.id] = cy;
  for (const ln of row.lanes) {
    let h;
    if (ln === 'band') h = BANDH;
    else {
      const ss = STEPS.filter((s) => PL[s.n][0] === row.id && String(PL[s.n][1]) === ln);
      const mh = Math.max(...ss.map(boxH)), ch = Math.max(...ss.map((s) => (s.from ? capLines(s) * 15 + 8 : 0)));
      h = PADT + mh + ch + PADB + (EXTRA[row.id + ln] || 0);
    }
    laneTop[row.id + ln] = cy; laneH[row.id + ln] = h; cy += h;
  }
  rowBot[row.id] = cy;
  cy += row.id === 'A' ? GAP.AB : row.id === 'B' ? GAP.BC : 90;
}
const STRIP_Y = cy - 90 + 50, STRIP_H = 56, H = STRIP_Y + STRIP_H + 30;

// boxes
const S = {};
for (const s of STEPS) {
  const [r, ln] = PL[s.n]; const x = sx(s.n), w = sw(s.n), h = Math.max(...STEPS.filter((q) => PL[q.n][0] === r && PL[q.n][1] === ln).map(boxH));
  const y = laneTop[r + ln] + PADT; S[s.n] = { x, y, w, h, r: x + w, b: y + h, my: y + h / 2, cx: x + w / 2, cap: s.from ? capLines(s) * 15 + 8 : 0 };
}
const bx = (n) => S[n];

// lane bands + titles
for (const row of ROWS) for (const ln of row.lanes) {
  if (ln === 'band') continue;
  lanes.push({ id: row.id + ln, x: 8, y: laneTop[row.id + ln], w: LR - 8, h: laneH[row.id + ln], fill: LANEFILL[ln], title: LANETITLE[ln], lane: ln });
}
// row titles
const rowTitleY = { A: rowTop.A - 32, B: rowTop.B - 32, C: rowTop.C - 32 };
for (const row of ROWS) lab(row.title, 330, rowTitleY[row.id], { w: 900, size: 16, bold: true });

// header
lab('A design. Nothing here has been built or run.', 12, 12, { size: 28, bold: true, w: 1200, halo: false });
lab("One coding job passing through the pipeline from left to right: what each step does, what passes from step to step, where work goes round again, and where work waits. Programs do the deciding and the checking; a model is asked only in small single requests; the person's files change once, at the end.", 12, 52, { size: 14, w: 1280, color: SOFT, halo: false });
// never traded
lab('Never traded', 12, 124, { size: 15, bold: true, w: 130, halo: false });
LIMITS.forEach((t, i) => { const x = 150 + i * 470; R(x, 112, 450, 38, { fill: '#fff', stroke: '#8a94a0', sw: 1.5, rx: 6 }); lab(t, x + 12, 124, { w: 430, size: 13, halo: false }); });
// legend
{
  const lx = 1560, ly = 14; R(lx - 12, ly - 6, 760, 90, { fill: '#fff', stroke: '#c9d1da', rx: 6 });
  const item = (i, j, draw, text) => { const x = lx + i * 250, y = ly + 6 + j * 26; draw(x, y); lab(text, x + 44, y, { w: 200, size: 12, halo: false }); };
  item(0, 0, (x, y) => R(x, y - 1, 34, 16, { fill: KIND.program.fill, stroke: KIND.program.stroke, sw: 1.5, rx: 3 }), 'a program does it');
  item(0, 1, (x, y) => R(x, y - 1, 34, 16, { fill: KIND.model.fill, stroke: KIND.model.stroke, sw: 1.5, rx: 3 }), 'a model request, no tools');
  item(0, 2, (x, y) => R(x, y - 1, 34, 16, { fill: KIND.person.fill, stroke: KIND.person.stroke, sw: 1.5, rx: 3 }), 'the person');
  item(1, 0, (x, y) => P([[x, y + 7], [x + 34, y + 7]], {}), 'work moves on');
  item(1, 1, (x, y) => P([[x, y + 7], [x + 34, y + 7]], { kind: 'loop' }), 'work goes round again');
  item(1, 2, (x, y) => P([[x, y + 7], [x + 34, y + 7]], { kind: 'thin', arrow: false }), 'to the record');
  item(2, 0, (x, y) => queueMark(x + 6, y - 1), 'a place where work waits');
  item(2, 1, (x, y) => { R(x, y - 1, 34, 16, { fill: '#fff', stroke: '#2b2f36', sw: 1.2, rx: 8 }); }, 'a session with tools, in a copy');
}

// ----- the steps' own text (kept in the model for both emitters)
const stepText = (s) => ({ ...s, ...S[s.n] });
const bandTop = laneTop.Aband + 12, bandBot = laneTop.Aband + BANDH - 12, bandMid = (bandTop + bandBot) / 2;
const BAND_X = 925, BAND_W = 710;
for (const s of STEPS) boxes.push({ n: s.n, kind: s.kind, label: s.label, small: s.small, from: s.from, ...S[s.n], container: s.n === 11 });
// worker boxes in step 11
{
  const b = S[11], names = ['place 1', 'place 2', 'place 3', 'place 4', 'place 5', 'place 6', 'place 7', 'place n'];
  names.forEach((t, i) => tiny.push({ x: b.x + 22 + i * 83, y: b.b - 38, w: 70, h: 28, text: t }));
}

// ---------- lanes 5 and 2 helpers
const RAIL = { A: rowBot.A + 14, B: rowBot.B + 14, C: rowBot.C + 14 };
const REC_X = 2310;
const yD12 = rowBot.A + 44, y89 = rowBot.A + 76;
const yB = rowBot.B + 44, yA = rowBot.B + 68, yC = rowBot.B + 94;

// ---------- row A arrows
{
  const a = bx(1), b = bx(2), mx = a.r + 35;
  P([[a.r, a.my], [mx, a.my], [mx, b.my], [b.x - 2, b.my]], { src: 1, dst: 2 });
  lab('the request, the base', mx + 8, b.y - 52, { w: 220 });
  const c = bx(3); P([[b.r, b.my], [c.x - 2, c.my]], { src: 2, dst: 3 }); lab('the set-up holds', (b.r + c.x) / 2, b.y - 22, { w: 160, align: 'middle' });
  // 3 -> 4
  const d = bx(4); P([[c.x + 30, c.b + c.cap], [c.x + 30, d.my], [d.x - 2, d.my]], { src: 3, dst: 4 });
  lab('a wide job', c.x + 40, d.my - 22, { w: 140 });
  // side roads band
  const bus = bandTop + 44, bxs = [], bw = 128, bg = 10;
  for (let i = 0; i < 5; i++) bxs.push(BAND_X + 15 + i * (bw + bg));
  const bandBoxTop = bandTop + 56;
  P([[c.x + 150, c.b + c.cap], [c.x + 150, bus], [bxs[4] + bw / 2, bus]], { arrow: false });
  bxs.forEach((x) => P([[x + bw / 2, bus], [x + bw / 2, bandBoxTop - 2]], {}));
  // d -> e
  const e = bx(5); P([[d.r, d.my], [e.x - 2, d.my]], { src: 4, dst: 5 }); lab('the start set, with the kind of each change', (d.r + e.x) / 2, d.y - 36, { w: 230, align: 'middle' });
  queueMark((d.r + e.x) / 2 - 10, d.my + 10);
  lab('before step 5: waits for the naming', (d.r + e.x) / 2, d.b + Math.max(d.cap, e.cap) + 8, { w: 200, align: 'middle', color: QUEUE });
  // 5 -> 6
  const f = bx(6); P([[e.r, e.my], [e.r + 15, e.my], [e.r + 15, f.my], [f.x - 2, f.my]], { src: 5, dst: 6 });
  lab('the agreed text', e.r + 24, e.my - 24, { w: 130 });
  // 6 -> 7
  const g = bx(7); P([[f.r, f.my], [f.r + 35, f.my], [f.r + 35, g.my], [g.x - 2, g.my]], { src: 6, dst: 7 });
  lab('the agreed text, checked; more places that must adapt', f.r + 44, laneTop.A3 + 110, { w: 230 });
  // 7 -> 8
  const h = bx(8); P([[g.r, g.my], [h.x - 2, h.my]], { src: 7, dst: 8 }); lab('places, pieces, the width the job can have', (g.r + h.x) / 2, g.y - 36, { w: 250, align: 'middle' });
  // band exit to 15 and D into band (drawn below)
  // 8 -> 9
  const nine = bx(9); P([[h.cx, h.b + h.cap], [h.cx, y89], [nine.x + 40, y89], [nine.x + 40, nine.y - 2]], { src: 8, dst: 9 });
  lab('the plan and the budget', h.cx + 8, y89 - 22, { w: 200 });
}
// band container
R(BAND_X, bandTop, BAND_W, bandBot - bandTop, { fill: '#f1f3f5', stroke: '#8a94a0', sw: 1.5, rx: 8 });
lab('Work that cannot be cut', BAND_X + 14, bandTop + 8, { w: 300, size: 14, bold: true, halo: false });
const sideBoxes = [];
SIDE.forEach((sd, i) => sideBoxes.push({ x: BAND_X + 15 + i * 138, y: bandTop + 56, w: 128, h: bandBot - bandTop - 56 - 12, t: sd.t, session: sd.session }));

// ---------- row B arrows
{
  const nine = bx(9), ten = bx(10), el = bx(11), tw = bx(12), th = bx(13), fo = bx(14), tz = bx(20);
  const lane4Top = laneTop.B4, lane5Top = laneTop.B5;
  // 9 -> 10
  const vx = nine.x + 140; P([[vx, nine.b + nine.cap], [vx, ten.y - 2]], { src: 9, dst: 10 });
  lab('ready requests', vx - 8, lane4Top + 40, { w: 120, align: 'end' });
  // 10 -> 11 (starts), C
  P([[ten.r, ten.y + 28], [ten.r + 22, ten.y + 28], [ten.r + 22, el.my - 12], [el.x - 2, el.my - 12]], { src: 10, dst: 11 });
  lab('starts', ten.r + 14, lane4Top + 60, { w: 60, align: 'end' });
  P([[ten.r, ten.y + 46], [ten.r + 52, ten.y + 46], [ten.r + 52, el.my + 14], [el.x - 2, el.my + 14]], { kind: 'loop' });
  lab('C   a second start for a slow one', ten.r + 60, lane4Top + 90, { w: 260, color: LOOP });
  queueMark(ten.r + 64, lane4Top + 30);
  lab('before step 11: waits for the agreed text and its checks', ten.r + 90, lane4Top + 26, { w: 270, color: QUEUE });
  // 11 -> 12
  P([[el.r, el.my], [el.r + 35, el.my], [el.r + 35, tw.my], [tw.x - 2, tw.my]], { src: 11, dst: 12 });
  lab('proposed changes', el.r + 44, el.my + 8, { w: 120 });
  // 12 -> 13
  P([[tw.r, tw.my], [th.x - 2, th.my]], { src: 12, dst: 13 }); lab('changes in form', (tw.r + th.x) / 2, tw.y - 20, { w: 140, align: 'middle' });
  queueMark((tw.r + th.x) / 2 - 10, tw.my + 10);
  lab('before step 13: answers wait for a check slot (kept short)', (tw.r + th.x) / 2, tw.b + 8, { w: 250, align: 'middle', color: QUEUE });
  lab('the first queue to form', (tw.r + th.x) / 2, tw.b + 40, { w: 250, align: 'middle', color: QUEUE, bold: true });
  // 13 -> 14
  P([[th.r, th.my], [th.r + 35, th.my], [th.r + 35, fo.my], [fo.x - 2, fo.my]], { src: 13, dst: 14 });
  lab('changes that pass the programs (only where a look is needed)', th.x + 40, fo.my - 62, { w: 190 });
  // loop A
  const yAl = laneTop.B3 + 14;
  P([[fo.cx, fo.y], [fo.cx, yAl], [el.r - 100, yAl], [el.r - 100, el.y - 2]], { kind: 'loop' });
  P([[tw.cx, tw.y], [tw.cx, yAl]], { kind: 'loop', arrow: false });
  P([[th.x + 30, th.y], [th.x + 30, yAl]], { kind: 'loop', arrow: false });
  lab('A   thrown away, made again (few tries)', tw.cx - 130, yAl - 20, { w: 340, color: LOOP });
  // loop B
  P([[el.x + 50, el.y], [el.x + 50, nine.my], [nine.r + 2, nine.my]], { kind: 'loop' });
  lab('B   the worker lacks text: add it once, send again', el.x + 58, nine.my - 14, { w: 360, color: LOOP });
  // 20 / 10
  P([[tz.x - 2, tz.y + 62], [ten.r + 2, tz.y + 62]], {});
  lab("room left under the budget and the plan's lines", ten.r + 14, tz.y + 40, { w: 400 });
  P([[tz.x - 2, tz.y + 92], [ten.r + 2, tz.y + 92]], { kind: 'loop' });
  lab('F   the meter slows the starts', ten.r + 14, tz.y + 96, { w: 300, color: LOOP });
  // tokens: collector from every worker box
  const collY = lane4Top + 12;
  tiny.forEach((t) => P([[t.x + t.w / 2, t.y + t.h], [t.x + t.w / 2, collY]], { arrow: false }));
  P([[tiny[0].x + 35, collY], [tz.cx + 40, collY], [tz.cx + 40, tz.y - 2]], { src: 11, dst: 20 });
  lab('four token counts per request', tiny[2].x + 70, collY + 8, { w: 320 });
  // queue under 10
  queueMark(ten.x + 2, ten.b + ten.cap + 8);
  lab("under step 10: the whole job waits at the plan's line, and goes on at the reset", ten.x + 30, ten.b + ten.cap + 6, { w: 380, color: QUEUE });
  // pace note
  const nx = X0 + U * 6, ny = lane5Top + PADT, nw = LR - nx - 8;
  R(nx, ny, nw, tz.h, { fill: '#fff', stroke: '#8a94a0', sw: 1.5, rx: 6 });
  lab('What sets the pace', nx + 12, ny + 8, { w: nw - 24, size: 13, bold: true, halo: false });
  lab(PACE, nx + 12, ny + 8 + lh(13) + 4, { w: nw - 24, halo: false });
}

// ---------- row C arrows
{
  const f15 = bx(15), f16 = bx(16), f17 = bx(17), f18 = bx(18), f19 = bx(19);
  P([[f15.r, f15.my], [f16.x - 2, f16.my]], { src: 15, dst: 16 }); lab('accepted changes', (f15.r + f16.x) / 2, f15.y - 20, { w: 160, align: 'middle' });
  P([[f16.r, f16.my], [f17.x - 2, f17.my]], { src: 16, dst: 17 }); lab('the whole change on one copy', (f16.r + f17.x) / 2, f16.y - 36, { w: 160, align: 'middle' });
  queueMark((f16.r + f17.x) / 2 - 10, f16.my + 10);
  lab('before step 17: everything waits for the last places, then for the whole check', (f16.r + f17.x) / 2, f16.b + Math.max(f16.cap, f17.cap) + 8, { w: 250, align: 'middle', color: QUEUE });
  P([[f17.r, f17.my], [f18.x - 2, f18.my]], { src: 17, dst: 18 }); lab('"the whole check passed"', (f17.r + f18.x) / 2, f17.y - 36, { w: 160, align: 'middle' });
  const vx = f18.r + 42; P([[f18.r, f18.my], [vx, f18.my], [vx, f19.my], [f19.x - 2, f19.my]], { src: 18, dst: 19 });
  lab("the person's files, changed once", vx + 10, f18.my - 68, { w: 118 });
  // beside step 15 queue
  queueMark(f15.x + 2, f15.b + f15.cap + 8);
  lab('beside step 15: places on a contested agreement wait for the end of the round', f15.x + 30, f15.b + f15.cap + 6, { w: 300, color: QUEUE });
  // loop E over the top
  const yE = f16.y - 52;
  P([[f17.x + 130, f17.y], [f17.x + 130, yE], [f16.x + 130, yE], [f16.x + 130, f16.y - 2]], { kind: 'loop' });
  lab('E   the whole check failed: find the place, swap in a spare or make it again', f16.x + 140, yE - 40, { w: 360, color: LOOP });
  // changes into 15 (13 or 14)
  const f14 = bx(14), f13 = bx(13);
  P([[f14.r, f14.my], [2175, f14.my], [2175, yA], [f15.x + 100, yA], [f15.x + 100, f15.y - 2]], { src: 14, dst: 15 });
  P([[f13.x + 150, f13.b + f13.cap], [f13.x + 150, yA]], { arrow: false });
  lab('changes that passed their looks', 900, yA - 19, { w: 300 });
  // band -> 15
  P([[BAND_X + BAND_W, bandMid], [2205, bandMid], [2205, yB], [f15.x + 50, yB], [f15.x + 50, f15.y - 2]], { src: null, dst: 15 });
  lab('proposals, checked like any other', BAND_X + BAND_W + 50, bandMid - 20, { w: 300 });
  // loop D
  const f5 = bx(5), x5 = f5.r - 20;
  P([[f15.x + 150, f15.y], [f15.x + 150, yC], [2250, yC], [2250, yD12], [x5, yD12], [x5, f5.b + f5.cap + 2]], { kind: 'loopD' });
  lab('D   the agreed text is wrong or silent: held to the end of the round, the head amends. A round; three at most.', 1640, yC + 8, { w: 560, color: LOOP, bold: true });
  lab('Only what was given a changed text runs again.', 1640, yC + 8 + 2 * lh(12), { w: 560, color: LOOP, bold: true });
  // D to the band
  P([[1860, yD12], [1860, bandBot + 14], [1590, bandBot + 14], [1590, bandBot + 2]], { kind: 'loop' });
  lab('not settled in three rounds: one hand takes over', 1872, bandBot + 20, { w: 185, color: LOOP });
  // G
  const f8 = bx(8);
  P([[f19.r, f19.my], [2280, f19.my], [2280, f8.my], [f8.r + 2, f8.my]], { kind: 'loopThin', src: 19, dst: 8 });
  lab("G   counted results set the next job's plan", f8.r + 12, f8.my - 76, { w: 112, color: LOOP });
}
// record drops
for (const s of STEPS) {
  const [r] = PL[s.n]; const b = bx(s.n);
  P([[b.x + 20, b.b + b.cap + (s.n === 4 || s.n === 5 || s.n === 14 ? 0 : 0)], [b.x + 20, RAIL[r]]], { kind: 'thin', arrow: false });
}
for (const r of ['A', 'B', 'C']) P([[X0 + 20, RAIL[r]], [REC_X, RAIL[r]]], { kind: 'thin', arrow: false });
P([[REC_X, RAIL.A], [REC_X, STRIP_Y - 2]], { kind: 'thin' });
R(8, STRIP_Y, W - 16, STRIP_H, { fill: '#eef0f3', stroke: '#8a94a0', sw: 1.5, rx: 8 });
lab('The record: written first, every request is made from it', 22, STRIP_Y + 8, { w: 900, size: 16, bold: true, halo: false });
lab('every change of state, one line', W - 30, STRIP_Y + 8 + 20, { w: 600, align: 'end', size: 13, halo: false });

// lane-title texts
for (const l of lanes) lab(l.title, 16, l.y + l.h / 2 - 20, { w: 124, size: 13, bold: true, halo: false });

// ============ SVG
const s = [];
s.push(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="${FONT}">`);
s.push('<title>The kit: the final pipeline</title>');
const mk = (id, c) => `<marker id="${id}" markerWidth="10" markerHeight="10" refX="9" refY="5" orient="auto" markerUnits="userSpaceOnUse"><path d="M0,0 L10,5 L0,10 z" fill="${c}"/></marker>`;
s.push(`<defs>${mk('af', SOFT)}${mk('al', LOOP)}${mk('at', RECORD)}</defs>`);
s.push(`<rect width="${W}" height="${H}" fill="#ffffff"/>`);
for (const l of lanes) s.push(`<rect x="${l.x}" y="${l.y}" width="${l.w}" height="${l.h}" fill="${l.fill}" stroke="#d3dae2"/><line x1="146" y1="${l.y}" x2="146" y2="${l.y + l.h}" stroke="#d3dae2"/>`);
function rpath(pts, r = 12) {
  let d = `M${pts[0][0]},${pts[0][1]}`;
  for (let i = 1; i < pts.length - 1; i++) {
    const [x0, y0] = pts[i - 1], [x1, y1] = pts[i], [x2, y2] = pts[i + 1];
    const l1 = Math.hypot(x1 - x0, y1 - y0), l2 = Math.hypot(x2 - x1, y2 - y1), rr = Math.min(r, l1 / 2, l2 / 2);
    d += ` L${x1 - ((x1 - x0) / l1) * rr},${y1 - ((y1 - y0) / l1) * rr} Q${x1},${y1} ${x1 + ((x2 - x1) / l2) * rr},${y1 + ((y2 - y1) / l2) * rr}`;
  }
  const l = pts[pts.length - 1]; return d + ` L${l[0]},${l[1]}`;
}
const pstyle = (p) => p.kind === 'thin' ? { c: '#b9c2cc', sw: 1, dash: '', m: p.arrow ? 'at' : '' }
  : p.kind === 'loop' ? { c: LOOP, sw: 2, dash: '8 5', m: p.arrow ? 'al' : '' }
  : p.kind === 'loopD' ? { c: LOOP, sw: 3.5, dash: '10 6', m: 'al' }
  : p.kind === 'loopThin' ? { c: LOOP, sw: 1.5, dash: '8 5', m: 'al' }
  : { c: SOFT, sw: 2, dash: '', m: p.arrow ? 'af' : '' };
const drawOrder = [...paths.filter((p) => p.kind === 'thin'), ...paths.filter((p) => p.kind !== 'thin')];
for (const r of rects) s.push(`<rect x="${r.x}" y="${r.y}" width="${r.w}" height="${r.h}" rx="${r.rx}" fill="${r.fill}" stroke="${r.stroke}" stroke-width="${r.sw}"/>`);
for (const p of drawOrder) { const st = pstyle(p); s.push(`<path d="${rpath(p.pts)}" fill="none" stroke="${st.c}" stroke-width="${st.sw}"${st.dash ? ` stroke-dasharray="${st.dash}"` : ''}${st.m ? ` marker-end="url(#${st.m})"` : ''}/>`); }
for (const b of bars) s.push(`<rect x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}" fill="${QUEUE}"/>`);
for (const sb of sideBoxes) {
  s.push(`<rect x="${sb.x}" y="${sb.y}" width="${sb.w}" height="${sb.h}" rx="5" fill="#ffffff" stroke="#7a8591" stroke-width="1.3"/>`);
  const ls = wrap(sb.t, sb.w - 14, 12); ls.forEach((l, i) => s.push(`<text x="${sb.x + 7}" y="${sb.y + 17 + i * 15}" font-size="12" fill="${INK}">${xe(l)}</text>`));
  if (sb.session) { const py = sb.y + sb.h - 22; s.push(`<rect x="${sb.x + 6}" y="${py}" width="${sb.w - 12}" height="17" rx="8.5" fill="#fff" stroke="#2b2f36"/><text x="${sb.x + sb.w / 2}" y="${py + 12.5}" font-size="11.5" text-anchor="middle" fill="${INK}" font-weight="600">a session in a copy</text>`); }
}
// session sign legend text says the full words in the legend; boxes carry the short sign
for (const b of boxes) {
  const k = KIND[b.kind];
  s.push(`<rect x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}" rx="8" fill="${k.fill}" stroke="${k.stroke}" stroke-width="1.8"/>`);
  s.push(`<circle cx="${b.x + 18}" cy="${b.y + 18}" r="11" fill="${k.stroke}"/><text x="${b.x + 18}" y="${b.y + 22.5}" font-size="12" font-weight="700" text-anchor="middle" fill="#fff">${b.n}</text>`);
  const l1 = wrap(b.label, b.w - 46, 13, true); l1.forEach((l, i) => s.push(`<text x="${b.x + 36}" y="${b.y + 22 + i * lh(13)}" font-size="13" font-weight="700" fill="${INK}">${xe(l)}</text>`));
  const y2 = b.y + 10 + l1.length * lh(13) + 6; const l2 = wrap(b.small, b.w - 22, 12);
  l2.forEach((l, i) => s.push(`<text x="${b.x + 11}" y="${y2 + 11 + i * lh(12)}" font-size="12" fill="${INK}">${xe(l)}</text>`));
  if (COUNTED.includes(b.n)) s.push(`<text x="${b.x + 11}" y="${b.b - 9}" font-size="12" font-style="italic" fill="${GREY}">counted at step 20</text>`);
  if (b.from) wrap('from ' + b.from, b.w - 4, 12).forEach((l, i) => s.push(`<text x="${b.x + 2}" y="${b.b + 16 + i * 15}" font-size="12" font-style="italic" fill="${GREY}">${xe(l)}</text>`));
}
for (const t of tiny) { s.push(`<rect x="${t.x}" y="${t.y}" width="${t.w}" height="${t.h}" rx="4" fill="#fff" stroke="${KIND.model.stroke}" stroke-width="1.3"/><text x="${t.x + t.w / 2}" y="${t.y + 18}" font-size="12" text-anchor="middle" fill="${INK}">${xe(t.text)}</text>`); }
for (const t of texts) {
  t.lines.forEach((l, i) => {
    const y = t.y + t.size * 0.88 + i * lh(t.size); const anchor = t.align;
    s.push(`<text x="${t.x}" y="${y}" font-size="${t.size}"${t.bold ? ' font-weight="700"' : ''}${t.italic ? ' font-style="italic"' : ''} text-anchor="${anchor}" fill="${t.color}"${t.halo ? ' stroke="#ffffff" stroke-width="4" stroke-linejoin="round" paint-order="stroke"' : ''}>${xe(l)}</text>`);
  });
}
s.push('</svg>');
writeFileSync(join(here, 'kit-final.svg'), s.join('\n') + '\n');

// ============ draw.io
const c = []; let n = 2; const id = () => 'c' + n++;
const styleBase = (k) => `rounded=1;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacing=8;fillColor=${k.fill};strokeColor=${k.stroke};fontColor=${INK};fontSize=12;arcSize=4;`;
const laneIds = {};
for (const l of lanes) {
  laneIds[l.id] = id();
  c.push(`<mxCell id="${laneIds[l.id]}" value="${xe(l.title)}" style="rounded=0;whiteSpace=wrap;html=1;container=1;collapsible=0;align=left;verticalAlign=middle;spacingLeft=8;spacingRight=${l.w - 134};fontStyle=1;fontSize=13;fillColor=${l.fill};strokeColor=#d3dae2;fontColor=${INK};" vertex="1" parent="1"><mxGeometry x="${l.x}" y="${l.y}" width="${l.w}" height="${l.h}" as="geometry"/></mxCell>`);
}
const laneOf = (b) => { const [r, ln] = PL[b.n]; return lanes.find((l) => l.id === r + ln); };
const boxId = {};
for (const b of boxes) {
  const l = laneOf(b); const k = KIND[b.kind]; boxId[b.n] = id();
  const html = `<b>${b.n}. ${b.label}</b><br>${b.small}${COUNTED.includes(b.n) ? '<br><i>counted at step 20</i>' : ''}`;
  c.push(`<mxCell id="${boxId[b.n]}" value="${xe(html)}" style="${styleBase(k)}${b.container ? 'container=1;collapsible=0;' : ''}" vertex="1" parent="${laneIds[l.id]}"><mxGeometry x="${b.x - l.x}" y="${b.y - l.y}" width="${b.w}" height="${b.h}" as="geometry"/></mxCell>`);
  if (b.container) for (const t of tiny) c.push(`<mxCell id="${id()}" value="${xe(t.text)}" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#ffffff;strokeColor=${KIND.model.stroke};fontColor=${INK};fontSize=12;" vertex="1" parent="${boxId[b.n]}"><mxGeometry x="${t.x - b.x}" y="${t.y - b.y}" width="${t.w}" height="${t.h}" as="geometry"/></mxCell>`);
  if (b.from) c.push(`<mxCell id="${id()}" value="${xe('from ' + b.from)}" style="text;html=1;align=left;verticalAlign=top;fontColor=${GREY};fontStyle=2;fontSize=12;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="${b.x}" y="${b.b + 2}" width="${b.w}" height="${capLines(stepOf(b.n)) * 15 + 4}" as="geometry"/></mxCell>`);
}
for (const r of rects) { if (r.fill === 'none' && r.stroke === 'none') continue; c.push(`<mxCell id="${id()}" value="" style="rounded=1;whiteSpace=wrap;html=1;fillColor=${r.fill};strokeColor=${r.stroke};arcSize=6;" vertex="1" parent="1"><mxGeometry x="${r.x}" y="${r.y}" width="${r.w}" height="${r.h}" as="geometry"/></mxCell>`); }
for (const bq of bars) c.push(`<mxCell id="${id()}" value="" style="rounded=0;html=1;fillColor=${QUEUE};strokeColor=none;" vertex="1" parent="1"><mxGeometry x="${bq.x}" y="${bq.y}" width="${bq.w}" height="${bq.h}" as="geometry"/></mxCell>`);
for (const sb of sideBoxes) {
  c.push(`<mxCell id="${id()}" value="${xe(sb.t)}${sb.session ? '&lt;br&gt;&lt;b&gt;a session in a copy&lt;/b&gt;' : ''}" style="rounded=1;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacing=6;fillColor=#ffffff;strokeColor=#7a8591;fontColor=${INK};fontSize=12;" vertex="1" parent="1"><mxGeometry x="${sb.x}" y="${sb.y}" width="${sb.w}" height="${sb.h}" as="geometry"/></mxCell>`);
}
for (const t of texts) {
  const h = t.lines.length * lh(t.size) + 2; const x = t.align === 'middle' ? t.x - t.w / 2 : t.align === 'end' ? t.x - t.w : t.x;
  const al = t.align === 'middle' ? 'center' : t.align === 'end' ? 'right' : 'left';
  c.push(`<mxCell id="${id()}" value="${xe(t.lines.join(' '))}" style="text;html=1;align=${al};verticalAlign=top;whiteSpace=wrap;fontColor=${t.color};fontSize=${t.size};${t.bold ? 'fontStyle=1;' : ''}spacing=0;spacingLeft=0;spacingTop=0;" vertex="1" parent="1"><mxGeometry x="${x}" y="${t.y}" width="${t.w}" height="${h}" as="geometry"/></mxCell>`);
}
for (const p of paths) {
  const st = pstyle(p); const pts = p.pts; const mid = pts.slice(1, -1);
  const attrs = [];
  c.push(`<mxCell id="${id()}" value="" style="edgeStyle=none;rounded=1;html=1;strokeColor=${st.c};strokeWidth=${st.sw};${st.dash ? 'dashed=1;' : ''}endArrow=${st.m ? 'block' : 'none'};endFill=1;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${pts[0][0]}" y="${pts[0][1]}" as="sourcePoint"/><mxPoint x="${pts[pts.length - 1][0]}" y="${pts[pts.length - 1][1]}" as="targetPoint"/>${mid.length ? `<Array as="points">${mid.map((q) => `<mxPoint x="${q[0]}" y="${q[1]}"/>`).join('')}</Array>` : ''}</mxGeometry></mxCell>`);
}
const xml = `<mxfile host="app.diagrams.net"><diagram name="The kit: the final pipeline"><mxGraphModel dx="1400" dy="900" grid="0" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="${W}" pageHeight="${H}" math="0" shadow="0"><root><mxCell id="0"/><mxCell id="1" parent="0"/>${c.join('')}</root></mxGraphModel></diagram></mxfile>\n`;
writeFileSync(join(here, 'kit-final.drawio'), xml);

// ---- the builder's own counts
const loopsLetters = ['A', 'B', 'C', 'D', 'E', 'F', 'G'].filter((L) => texts.some((t) => t.lines[0].startsWith(L + '   ')));
console.log(JSON.stringify({ W, H, steps: boxes.length, lanes: 6, sideBoxes: sideBoxes.length, limits: LIMITS.length, queues: texts.filter((t) => /^(before|beside|under) step/.test(t.lines[0])).length, loops: loopsLetters.join('') }));
