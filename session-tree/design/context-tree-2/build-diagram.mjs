// The session tree, second design: one layout, written out as SVG and as draw.io.
// Run: node docs/program/hypotheses/context-tree-2/build-diagram.mjs
// PNG: bash docs/program/pipeline-diagram/build/shoot.sh <this folder>/context-tree-2.svg <this folder>/context-tree-2.png
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const here = dirname(fileURLToPath(import.meta.url));
const W = 1840, H = 1090;
const C = { prog: ['#dbeafe', '#1d4ed8'], sess: ['#fffbeb', '#b45309'], rec: ['#f3f4f6', '#4b5563'], kit: ['#ffffff', '#9ca3af'], ink: '#111827', mute: '#4b5563' };
const SEG = [['catalog', 110, '#f59e0b'], ['site prefix', 100, '#fbbf24'], ['packet', 60, '#fcd34d'], ['delivered', 80, '#bfdbfe'], ['fetched', 60, '#dbeafe'], ['child results', 100, '#e5e7eb'], ['free', 130, '#ffffff']];
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const svg = [], cells = []; let id = 2;

function box(x, y, w, h, kind, title, lines = [], o = {}) {
  const [fill, stroke] = C[kind];
  svg.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${fill}" stroke="${stroke}" stroke-width="1.6"/>`);
  let ty = y + 25;
  if (title) { svg.push(`<text x="${x + 14}" y="${ty}" font-size="${o.ts ?? 16.5}" font-weight="600" fill="${C.ink}">${esc(title)}</text>`); ty += 24; }
  for (const l of lines) { svg.push(`<text x="${x + 14}" y="${ty}" font-size="${o.fs ?? 14.5}" fill="${C.ink}">${esc(l)}</text>`); ty += 21; }
  const label = (title ? `<b>${esc(title)}</b>` + (lines.length ? '<br>' : '') : '') + lines.map(esc).join('<br>');
  cells.push(`<mxCell id="${id++}" value="${esc(label)}" style="rounded=1;arcSize=5;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacingLeft=10;spacingTop=6;fillColor=${fill};strokeColor=${stroke};fontSize=13;" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
}
function text(x, y, s, o = {}) {
  svg.push(`<text x="${x}" y="${y}" font-size="${o.fs ?? 14.5}" font-weight="${o.fw ?? 400}" fill="${o.fill || C.ink}">${esc(s)}</text>`);
  const w = Math.max(60, Math.round(s.length * (o.fs ?? 14.5) * 0.54));
  cells.push(`<mxCell id="${id++}" value="${esc(esc(s))}" style="text;html=1;align=left;verticalAlign=middle;fontSize=${Math.round((o.fs ?? 14.5) - 1)};${o.fw ? 'fontStyle=1;' : ''}fontColor=${o.fill || C.ink};" vertex="1" parent="1"><mxGeometry x="${x}" y="${y - 16}" width="${w}" height="22" as="geometry"/></mxCell>`);
}
// a line through the given points, with an arrow head at its end
function flow(pts) {
  svg.push(`<path d="M ${pts.map((p) => p.join(' ')).join(' L ')}" fill="none" stroke="${C.mute}" stroke-width="2" marker-end="url(#ah)"/>`);
  const a = pts[0], b = pts[pts.length - 1], mid = pts.slice(1, -1);
  cells.push(`<mxCell id="${id++}" style="endArrow=block;html=1;rounded=0;strokeColor=${C.mute};strokeWidth=2;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="${a[0]}" y="${a[1]}" as="sourcePoint"/><mxPoint x="${b[0]}" y="${b[1]}" as="targetPoint"/>${mid.length ? `<Array as="points">${mid.map((p) => `<mxPoint x="${p[0]}" y="${p[1]}"/>`).join('')}</Array>` : ''}</mxGeometry></mxCell>`);
}
function bar(x, y) {
  let xx = x;
  for (const [name, w, fill] of SEG) {
    const dash = name === 'free';
    svg.push(`<rect x="${xx}" y="${y}" width="${w}" height="26" fill="${fill}" stroke="${C.sess[1]}" stroke-width="1.2"${dash ? ' stroke-dasharray="5 4"' : ''}/>`);
    svg.push(`<text x="${xx + 4}" y="${y + 43}" font-size="12.5" fill="${C.ink}">${esc(name)}</text>`);
    cells.push(`<mxCell id="${id++}" value="${esc(name)}" style="rounded=0;fillColor=${fill};strokeColor=${C.sess[1]};fontSize=10;verticalAlign=top;labelPosition=center;verticalLabelPosition=bottom;${dash ? 'dashed=1;' : ''}" vertex="1" parent="1"><mxGeometry x="${xx}" y="${y}" width="${w}" height="26" as="geometry"/></mxCell>`);
    xx += w;
  }
}
function swatch(x, y, kind, label) {
  svg.push(`<rect x="${x}" y="${y - 12}" width="20" height="14" rx="3" fill="${C[kind][0]}" stroke="${C[kind][1]}" stroke-width="1.3"/>`);
  cells.push(`<mxCell id="${id++}" value="" style="rounded=1;fillColor=${C[kind][0]};strokeColor=${C[kind][1]};" vertex="1" parent="1"><mxGeometry x="${x}" y="${y - 12}" width="20" height="14" as="geometry"/></mxCell>`);
  text(x + 28, y, label, { fs: 13.5 });
}

// ---- title
text(60, 40, 'The session tree, second design: what is in a window is steered', { fs: 22, fw: 600 });
text(60, 64, 'A design. Nothing in this picture is built or tested. It is a part of harness kit v2, which is not built either.', { fs: 14, fill: C.mute });
swatch(1260, 40, 'prog', 'a program'); swatch(1400, 40, 'sess', 'a session'); swatch(1540, 40, 'rec', 'the record'); swatch(1680, 40, 'kit', 'given');

// ---- row 1: the store, its index, its upkeep
box(60, 86, 560, 170, 'rec', 'The store, outside every window', [
  'What happened: transcripts, acts as logged, entries as written (exact)',
  'What is known: joins, rules, conventions, the map, settled views (derived)',
  'An entry is one claim; programs attach its reads, hashes and checks',
  'State is a mark on the entry: open, unconfirmed, settled, contested, stale']);
box(660, 86, 560, 170, 'prog', 'The index: several keys, none on top', [
  'place path, identifiers it names, kind, state, episode',
  'a list of entries per key value; an insert appends, nothing is split',
  'inner nodes: a filter, counts by kind and state, the widest reach below',
  'summaries are made from the children\'s; a skip is exact']);
box(1260, 86, 520, 170, 'prog', 'Upkeep, in idle time only', [
  'views brought up to date for keys in demand, in order of worth',
  'the catalog: settled entries only, under a budget, by what they earn',
  'unused and unconfirmed: cold, never deleted',
  'stale by hash; the longest unchecked are checked again']);
flow([[620, 150], [660, 150]]);
flow([[1260, 200], [1220, 200]]);

// ---- row 2: the access path, one act
const R2 = 300;
box(60, R2, 320, 150, 'sess', '1. A session is about to act', ['a tool call on a place', 'the hook sees it before it runs']);
box(410, R2, 320, 150, 'prog', '2. The act\'s features', ['path, range, symbols (from the map)', 'a command\'s words, an error\'s text', 'the joins of the place']);
box(760, R2, 320, 150, 'prog', '3. Candidates', ['by reach: the map\'s users of a name', 'by shared rare identifiers', 'nodes that cannot bear are skipped']);
box(1110, R2, 320, 150, 'prog', '4. Each one is checked', ['hash against the code now: stale?', 'state: superseded, contested?', 'witness: settled, or only a hint']);
box(1460, R2, 320, 150, 'prog', '5. Delivered at the act', ['what binds the act, whole', 'headlines of the rest, to a budget', '"met before", before it is redone', 'a name that does not exist: flagged']);
flow([[380, R2 + 75], [410, R2 + 75]]); flow([[730, R2 + 75], [760, R2 + 75]]); flow([[1080, R2 + 75], [1110, R2 + 75]]); flow([[1430, R2 + 75], [1460, R2 + 75]]);
flow([[920, 256], [920, R2]]);

// ---- row 3: the gate, the window, the routing
const R3 = 500;
box(60, R3, 320, 170, 'prog', 'The gate on what enters', ['a read is cut to the place', 'large output stays in the record', 'bulk reading: in a child window', 'a second read of the same: refused']);
box(420, R3, 680, 170, 'sess', 'A session\'s window: nothing leaves it', ['so every item costs its size × the calls it stays']);
bar(440, R3 + 66);
text(434, R3 + 142, 'front: the same bytes for every session of a kind, read from cache', { fs: 13.5, fill: C.mute });
text(434, R3 + 160, 'tail: appended at the act, never rewritten', { fs: 13.5, fill: C.mute });
box(1140, R3, 640, 170, 'prog', 'Routing: which window gets which work', [
  'before work is handed out: its dead weight in a window × its calls,',
  'against a fresh start. One test gives continue, split and merge.',
  'no large window is parked',
  'backstop: the first design\'s line, with compaction blocked']);
flow([[380, R3 + 85], [420, R3 + 85]]);
flow([[1140, R3 + 85], [1100, R3 + 85]]);
flow([[460, R3], [460, 475], [220, 475], [220, R2 + 150]]);
flow([[1620, R2 + 150], [1620, 475], [1040, 475], [1040, R3]]);

// ---- row 4: the write path, right to left, back into the store
const R4 = 720;
box(1260, R4, 520, 140, 'sess', '6. The session acts, and files an entry', ['at every place boundary; one claim per entry, as written', 'programs attach the reads, the hashes and the checks']);
box(660, R4, 560, 140, 'prog', '7. The entry is tested when it is filed', ['its form; every pointer and name in it resolves', 'a repeat counts as a confirmation, not as a new entry', 'what it may contradict is put in front of the writer']);
box(60, R4, 560, 140, 'prog', '8. Trusted only after a witness', ['a check that passes, or use followed by a pass', 'a delivery that goes wrong counts against the entry', 'originals stay; settled wins, contested is shown as contested']);
flow([[760, R3 + 170], [760, 695], [1520, 695], [1520, R4]]);
flow([[1260, R4 + 70], [1220, R4 + 70]]); flow([[660, R4 + 70], [620, R4 + 70]]);
flow([[60, R4 + 70], [30, R4 + 70], [30, 170], [60, 170]]);

// ---- row 5: around the loop
const R5 = 900;
box(60, R5, 560, 150, 'prog', 'Set points held by feedback', ['unused deliveries against misses', 'extracts too small against tokens never used again', 'the catalog\'s size against mistakes in a session\'s first calls', 'moved slowly, between jobs; nothing is asked of a model']);
box(660, R5, 560, 150, 'kit', 'What it is plugged into: harness kit v2', ['the map gives the identifiers and the reach', 'the site record and its loaded prefix are two of the tiers', 'the ledger holds entries, lists, marks and what each window holds', 'checks and lenses are the witnesses']);
box(1260, R5, 520, 150, 'kit', 'Kept from the first design', ['ranges and owners in the ledger; one writer; epochs', 'a commit before any session is told', 'an entry forced at every place boundary', 'the line, held by a hook, as the backstop']);
text(60, 1076, 'Steps 1 to 5 bring what a session needs to the act. The gate and the routing keep what it does not need out. Steps 6 to 8 take in what it learned.', { fs: 14, fill: C.mute });

const out = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Segoe UI, Arial, sans-serif">
<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="${C.mute}"/></marker></defs>
<rect width="${W}" height="${H}" fill="#ffffff"/>
${svg.join('\n')}
</svg>
`;
fs.writeFileSync(join(here, 'context-tree-2.svg'), out);
const drawio = `<mxfile host="app.diagrams.net"><diagram name="The session tree, second design" id="context-tree-2"><mxGraphModel dx="${W}" dy="${H}" grid="0" page="1" pageWidth="${W}" pageHeight="${H}"><root><mxCell id="0"/><mxCell id="1" parent="0"/>
${cells.join('\n')}
</root></mxGraphModel></diagram></mxfile>
`;
fs.writeFileSync(join(here, 'context-tree-2.drawio'), drawio);
console.log(`context-tree-2.svg ${out.length} bytes, context-tree-2.drawio ${drawio.length} bytes, ${cells.length} cells`);
