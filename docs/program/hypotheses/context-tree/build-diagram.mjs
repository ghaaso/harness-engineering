// The session tree inside kit v2: one layout, written out as SVG and as draw.io.
// Run: node docs/program/hypotheses/context-tree/build-diagram.mjs
// PNG: bash docs/program/pipeline-diagram/build/shoot.sh <this folder>/context-tree.svg <this folder>/context-tree.png
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const here = dirname(fileURLToPath(import.meta.url));
const W = 1840, H = 1000;
const C = { prog: ['#dbeafe', '#1d4ed8'], sess: ['#fffbeb', '#b45309'], rec: ['#f3f4f6', '#4b5563'], kit: ['#ffffff', '#9ca3af'], cell: ['#ffffff', '#6b7280'], ink: '#111827', mute: '#4b5563', line: '#b91c1c' };
const SEG = { start: '#f59e0b', brief: '#fcd34d', grown: '#fde68a', open: '#ffffff' };
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const svg = [], cells = []; let id = 2;

function box(x, y, w, h, kind, title, lines = [], o = {}) {
  const [fill, stroke] = C[kind];
  svg.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${fill}" stroke="${stroke}" stroke-width="${o.sw ?? 1.6}"/>`);
  let ty = y + (o.pad ?? 24);
  if (title) { svg.push(`<text x="${x + 14}" y="${ty}" font-size="${o.ts ?? 17}" font-weight="600" fill="${C.ink}">${esc(title)}</text>`); ty += (o.lh ?? 21) + 2; }
  for (const l of lines) { svg.push(`<text x="${x + 14}" y="${ty}" font-size="${o.fs ?? 14.5}" fill="${C.ink}">${esc(l)}</text>`); ty += o.lh ?? 21; }
  const label = (title ? `<b>${esc(title)}</b>` + (lines.length ? '<br>' : '') : '') + lines.map(esc).join('<br>');
  cells.push(`<mxCell id="${id++}" value="${esc(label)}" style="rounded=1;arcSize=5;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacingLeft=10;spacingTop=6;fillColor=${fill};strokeColor=${stroke};fontSize=13;" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
}
function text(x, y, s, o = {}) {
  svg.push(`<text x="${x}" y="${y}" font-size="${o.fs ?? 14.5}" font-weight="${o.fw ?? 400}" fill="${o.fill || C.ink}">${esc(s)}</text>`);
  const w = o.w ?? Math.max(60, Math.round(s.length * (o.fs ?? 14.5) * 0.52));
  cells.push(`<mxCell id="${id++}" value="${esc(esc(s))}" style="text;html=1;align=left;verticalAlign=middle;fontSize=${Math.round((o.fs ?? 14.5) - 1)};${o.fw ? 'fontStyle=1;' : ''}fontColor=${o.fill || C.ink};" vertex="1" parent="1"><mxGeometry x="${x}" y="${y - 16}" width="${w}" height="22" as="geometry"/></mxCell>`);
}
function arrow(x1, y1, x2, y2) {
  svg.push(`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${C.mute}" stroke-width="2" marker-end="url(#ah)"/>`);
  cells.push(`<mxCell id="${id++}" style="endArrow=block;html=1;strokeColor=${C.mute};strokeWidth=2;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${x1}" y="${y1}" as="sourcePoint"/><mxPoint x="${x2}" y="${y2}" as="targetPoint"/></mxGeometry></mxCell>`);
}
// An arrow that leaves to the right, goes down beside the text, and comes back to the left: it crosses no label.
function elbow(x1, y1, xv, y2, x2) {
  svg.push(`<path d="M ${x1} ${y1} H ${xv} V ${y2} H ${x2}" fill="none" stroke="${C.mute}" stroke-width="2" marker-end="url(#ah)"/>`);
  cells.push(`<mxCell id="${id++}" style="endArrow=block;html=1;rounded=0;strokeColor=${C.mute};strokeWidth=2;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${x1}" y="${y1}" as="sourcePoint"/><mxPoint x="${x2}" y="${y2}" as="targetPoint"/><Array as="points"><mxPoint x="${xv}" y="${y1}"/><mxPoint x="${xv}" y="${y2}"/></Array></mxGeometry></mxCell>`);
}
// A window as a bar. segs: [up to (thousand tokens), fill, dashed]. K: pixels per thousand tokens.
const K = 1.25;
function bar(x, y, name, segs) {
  text(x - 50, y + 19, name, { fw: 600, fs: 15, w: 40 });
  let from = 0;
  for (const [to, fill, dash] of segs) {
    const xx = x + from * K, ww = (to - from) * K;
    svg.push(`<rect x="${xx}" y="${y}" width="${ww}" height="26" fill="${fill}" stroke="${C.sess[1]}" stroke-width="1.2"${dash ? ' stroke-dasharray="5 4"' : ''}/>`);
    cells.push(`<mxCell id="${id++}" value="" style="rounded=0;fillColor=${fill};strokeColor=${C.sess[1]};${dash ? 'dashed=1;' : ''}" vertex="1" parent="1"><mxGeometry x="${xx}" y="${y}" width="${ww}" height="26" as="geometry"/></mxCell>`);
    from = to;
  }
}
// The line W*, drawn across the bars only, so that it crosses no label.
function lineAt(x, y1, y2, label = true) {
  svg.push(`<line x1="${x}" y1="${y1}" x2="${x}" y2="${y2}" stroke="${C.line}" stroke-width="2" stroke-dasharray="6 4"/>`);
  cells.push(`<mxCell id="${id++}" style="endArrow=none;html=1;dashed=1;strokeColor=${C.line};strokeWidth=2;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${x}" y="${y1}" as="sourcePoint"/><mxPoint x="${x}" y="${y2}" as="targetPoint"/></mxGeometry></mxCell>`);
  if (label) text(x - 10, y1 - 5, 'W*', { fs: 13, fill: C.line, fw: 600, w: 30 });
}
function swatch(x, y, fill, label, dash) {
  svg.push(`<rect x="${x}" y="${y - 11}" width="18" height="13" fill="${fill}" stroke="${C.sess[1]}" stroke-width="1.1"${dash ? ' stroke-dasharray="4 3"' : ''}/>`);
  cells.push(`<mxCell id="${id++}" value="" style="rounded=0;fillColor=${fill};strokeColor=${C.sess[1]};${dash ? 'dashed=1;' : ''}" vertex="1" parent="1"><mxGeometry x="${x}" y="${y - 11}" width="18" height="13" as="geometry"/></mxCell>`);
  text(x + 25, y, label, { fs: 13.5, fill: C.mute });
}

// ---- title and legend
text(60, 44, 'The session tree inside harness kit v2: each session\'s window kept in its best range', { fs: 26, fw: 600, w: 1300 });
text(60, 72, 'A design: nothing shown here is built or tested. Blue is a program with no model in it. Amber is a model session. Grey is the record on disk.', { fs: 15, fill: C.mute, w: 1300 });
swatch(1420, 40, SEG.start, 'fixed start'); swatch(1570, 40, SEG.brief, 'brief and loaded prefix');
swatch(1420, 66, SEG.grown, 'grown while working'); swatch(1620, 66, SEG.open, 'projected, or moved', true);

// ---- row 1: kit v2's pipeline, and the person's conversation
text(60, 98, 'Kit v2\'s pipeline for one job (designed, not built), and where the tree touches it', { fs: 13, fill: C.mute, w: 700 });
const steps = [['1 Map and memory', 'key order and figures'], ['2 Gate', 'widens an outgrown job'], ['3 Plan and load', 'starts prepared ahead'],
  ['4 Write', 'a chain\'s length is W*'], ['5 Check', ''], ['6 Land', ''], ['7 Hand back', '']];
steps.forEach(([t, s], i) => box(60 + i * 190, 106, 180, 58, 'kit', t, s ? [s] : [], { ts: 14.5, fs: 12.5, pad: 22, lh: 17, sw: 1.3 }));
box(1420, 100, 360, 74, 'sess', 'The person\'s conversation', ['no range; it gets a page from the ledger', 'its next start is prepared; he moves in one step'], { ts: 15.5, fs: 13.5, pad: 22, lh: 19 });

// ---- row 2: the ledger and the keeper
box(60, 196, 1150, 150, 'prog', 'The ledger holds the tree\'s inner nodes. Only the dispatcher writes it; no session routes.');
box(80, 236, 350, 62, 'cell', '', ['places A1 to A9 · owner S1', 'epoch 4 · fill 215K · load 6 places'], { pad: 25, sw: 1.2 });
box(450, 236, 350, 62, 'cell', '', ['places A9 to B4 · owner S2', 'epoch 2 · fill 125K · load 3 places'], { pad: 25, sw: 1.2 });
box(820, 236, 370, 62, 'cell', '', ['places B4 to C2 · owner S3', 'epoch 7 · fill 262K · due'], { pad: 25, sw: 1.2 });
text(80, 328, 'Keys are kit v2\'s places in the code map\'s order: box, area, place. A range is a run of neighbours, and has one owner.', { w: 1000 });
box(1240, 196, 540, 150, 'prog', 'The keeper, on a tick', ['projects every end window: W + Q·g·m', 'acts, cheapest first: close, redistribute, one successor', 'for two, roll over, split', 'one commit per change; starts successors unattended']);

// ---- the hook
box(60, 360, 1720, 40, 'prog', 'The hook, in every session at each step boundary: reads the fill from the transcript, appends what changed, refuses new work at the line.', [], { ts: 15.5, pad: 26 });

// ---- row 3: the three acts on windows
const P = [60, 640, 1220];
box(P[0], 418, 560, 242, 'sess', 'Split ahead: unstarted work moves before it fills a window', [], { ts: 16 });
box(P[1], 418, 560, 242, 'sess', 'Roll over at the line: started work gets one successor', [], { ts: 16 });
box(P[2], 418, 560, 242, 'sess', 'Merge only where a start is due: one successor for two', [], { ts: 16 });
{ // split ahead
  const x = P[0] + 70;
  bar(x, 470, 'S1', [[90, SEG.start], [110, SEG.brief], [215, SEG.grown], [300, SEG.open, true]]);
  text(x, 514, 'S1 at 215K: its projected end passes the line', { fs: 14 });
  bar(x, 540, 'S2', [[90, SEG.start], [110, SEG.brief], [125, SEG.grown], [195, SEG.open, true]]);
  text(x, 584, 'S2 has room: it takes S1\'s unstarted places', { fs: 14 });
  lineAt(x + 260 * K, 462, 502); lineAt(x + 260 * K, 534, 572, false);
  elbow(x + 300 * K, 483, x + 395, 553, x + 195 * K + 5);
  text(P[0] + 20, 640, 'S1 keeps its context and ends below its line: no hand-over.', { fs: 14, fw: 600 });
}
{ // roll over
  const x = P[1] + 70;
  bar(x, 470, 'S3', [[90, SEG.start], [110, SEG.brief], [262, SEG.grown]]);
  text(x, 514, 'S3 at its line: entries written, window let go', { fs: 14 });
  bar(x, 540, 'S3\'', [[90, SEG.start], [112, SEG.brief]]);
  text(x, 584, 'its successor: fixed start, loaded prefix, a program-made brief', { fs: 14 });
  lineAt(x + 260 * K, 462, 502); lineAt(x + 260 * K, 534, 572, false);
  elbow(x + 262 * K, 483, x + 350, 553, x + 112 * K + 5);
  text(P[1] + 20, 640, 'Nothing is summarised. Lost: at most the place in flight.', { fs: 14, fw: 600 });
}
{ // one successor for two
  const x = P[2] + 70;
  bar(x, 470, 'S4', [[90, SEG.start], [110, SEG.brief], [255, SEG.grown]]);
  bar(x, 502, 'S5', [[90, SEG.start], [110, SEG.brief], [248, SEG.grown]]);
  text(x, 546, 'two neighbours due together, small remainders', { fs: 14 });
  bar(x, 566, 'S6', [[90, SEG.start], [124, SEG.brief]]);
  text(x, 610, 'one successor with both briefs: about 100K at its start', { fs: 14 });
  lineAt(x + 260 * K, 462, 534); lineAt(x + 260 * K, 560, 598, false);
  elbow(x + 248 * K, 515, x + 350, 579, x + 124 * K + 5);
  text(P[2] + 20, 640, 'A small session is never merged for being small.', { fs: 14, fw: 600 });
}

// ---- between sessions and the record
arrow(250, 662, 250, 704); text(262, 688, 'entries, at every place boundary', { fs: 13.5, fill: C.mute });
arrow(830, 704, 830, 662); text(842, 688, 'a start: fixed start, a prefix or one batched read, a brief', { fs: 13.5, fill: C.mute });

// ---- row 4: the record, and the background programs
box(60, 706, 1340, 200, 'rec', 'The record on disk: every start is made from it, so nothing depends on a session\'s last act');
const rec = [['Site records and loaded prefixes', 'the loader keeps starts ready,', 'between a low and a high mark'],
  ['Entries', 'one per place, in a fixed form,', 'written at every place boundary', '(the write-ahead rule)'],
  ['Briefs', 'made by a program from the ledger', 'at any moment: range, open places,', 'what binds, pointers'],
  ['Transcripts and ghost lists', 'old exact text, found by search;', 'what a start left out, so that', 'a miss can be counted']];
rec.forEach(([t, ...ls], i) => box(80 + i * 326, 746, 312, 140, 'cell', t, ls, { ts: 15, fs: 13.5, lh: 20, sw: 1.2 }));
box(1420, 706, 360, 200, 'prog', 'Background programs', ['checkpoint the ledger', 'vacuum: close, free, let lapse', 'merge entries into one current note', 'prepare starts ahead', 'keep the figures per kind']);

// ---- foot
text(60, 934, 'The line: a session is replaced at W* = F + sqrt(2·R·g), where F is its window at its first work call, g its growth per call, and R the cost of changing session.', { fs: 15.5, w: 1700 });
text(60, 958, 'A cheaper start lowers W*. Kit v2\'s short worker is the case where a start is nearly free; the tree keeps the sessions whose start is dear: lane 1, a chain, a planner, the conversation.', { fs: 15.5, w: 1700 });
text(60, 982, 'No compaction by the platform: idle compaction is off, and an automatic one is blocked while the keeper lives. Source: CONTEXT-TREE-HYPOTHESIS-2026-12-02.md', { fs: 14, fill: C.mute, w: 1700 });

const out = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Segoe UI, Arial, sans-serif">
<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="${C.mute}"/></marker></defs>
<rect width="${W}" height="${H}" fill="#ffffff"/>
${svg.join('\n')}
</svg>
`;
fs.writeFileSync(join(here, 'context-tree.svg'), out);
const drawio = `<mxfile host="app.diagrams.net"><diagram name="The session tree in kit v2" id="context-tree"><mxGraphModel dx="${W}" dy="${H}" grid="0" page="1" pageWidth="${W}" pageHeight="${H}"><root><mxCell id="0"/><mxCell id="1" parent="0"/>
${cells.join('\n')}
</root></mxGraphModel></diagram></mxfile>
`;
fs.writeFileSync(join(here, 'context-tree.drawio'), drawio);
console.log(`context-tree.svg ${out.length} bytes, context-tree.drawio ${drawio.length} bytes, ${cells.length} cells`);
