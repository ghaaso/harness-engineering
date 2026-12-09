// Draws the redesign's pipeline once, as an SVG picture and as a draw.io file with the same layout.
// Usage: node build-diagram.mjs   (writes kit-redesign.svg and kit-redesign.drawio beside this file)
// The PNG is a headless-browser screenshot of the SVG. Text only; no project paths or labels.
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const W = 1840, H = 900, TOP = 150, BH = 430;
const PROG = { fill: '#e8f1fb', stroke: '#2f6fb3' }, MODEL = { fill: '#fdf1dc', stroke: '#b9770e' }, BOTH = { fill: '#edf4e4', stroke: '#5b7f2a' };
const INK = '#1f2933', SOFT = '#52606d', FIELD = '#7a3e9d';
const xe = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const BW = 245, GAP = 15, X0 = 18;
const steps = [
  { id: 's1', k: PROG, name: '1. Before the job: map and licences', tag: 'programs · no model reads anything',
    parts: ['a map of the code: what is defined where, and who uses it', 'a licence for every place: its exact text, the signatures around it, the tests that reach it', 'made in excess: most are never used and cost nothing'],
    from: 'from genetics: starts prepared in excess, a minority used' },
  { id: 's2', k: MODEL, name: '2. Scan', tag: 'many small requests · the cheapest model',
    parts: ['one small request per candidate place, all at once', 'a fixed answer: touched? how? what else?', 'over-reports on purpose'],
    from: 'from screening pipelines: a cheap wide stage first' },
  { id: 's3', k: MODEL, name: '3. Template', tag: 'one head · the strongest model',
    parts: ['everything more than one place must agree on, and nothing else', 'checked by a program: built as stubs', 'closed while a round runs', "the job's floors are computed here: least fresh text, least strong-model text, least time"],
    from: 'from genome pipelines: what spans is settled first · from chemistry: a target before design' },
  { id: 's4', k: MODEL, name: '4. Write', tag: 'one request per place · no tools · nothing held',
    parts: ['all places at once, on one fixed copy of the code', 'answers: a change, or "I need X"', 'several different attempts where passing is rare', 'a late worker gets a second start by itself'],
    from: 'from large screens: no talk between workers · from genetics: spare starts with a lap' },
  { id: 's5', k: BOTH, name: '5. Looks', tag: 'programs, tests, one model that never saw the writer',
    parts: ['programs first: it builds, every name exists, nothing outside the template', 'then the tests that reach the place', 'then one independent model look', "how many looks: counted from the job's size; each tested with planted faults", 'a failed change is thrown away, twice at most'],
    from: 'from proofreading and plant safety: independent looks multiply' },
  { id: 's6', k: PROG, name: '6. Assemble, whole check', tag: 'a program',
    parts: ['accepted changes put together in any order', 'the whole check is the only join', 'a fault: split to find the place, swap in a spare, then remake', 'one look at the whole change'],
    from: 'from genome pipelines: no merge step' },
  { id: 's7', k: PROG, name: '7. Hand back', tag: 'a program',
    parts: ["the account printed from kept facts, against the job's floors", "the person's files change once, in one step", 'the earlier state is kept'],
    from: '' },
].map((b, i) => ({ ...b, x: X0 + i * (BW + GAP), y: TOP, w: BW, h: BH }));
const bar = { id: 'ctl', x: X0, y: 690, w: W - 2 * X0, h: 96, k: PROG, name: 'One program outside every session',
  line: "starts and stops everything · sets the pace at the limit that is active: the plan's token meter, the machine's check slots, or the one head · at a limit: no new areas are opened, and things are given up in a fixed order · keeps the facts of the work, so no worker has to remember anything",
  from: 'from plant control: the rate is set at the bottleneck' };
const strip = { x: steps[3].x, y: 104, w: steps[4].x + BW - steps[3].x, text: 'paid once, read by all: the conventions, the template, one list per area', from: 'from the tree code: one list for a whole group of neighbours' };
const TITLE = 'The kit, designed again: one job, from the request to the hand-back';
const SUB = 'Design of 8 December 2026. A hypothesis: nothing shown here is built or tested.';
const LEGEND = 'blue: a program, no model in it · amber: model requests · green: both · purple: the field a step comes from';
const back = [
  { from: 4, to: 3, y: 610, label: 'thrown away: made again from its licence' },
  { from: 3, to: 2, y: 640, label: 'the template is silent or wrong: held to the round\'s end, then the next generation' },
  { from: 5, to: 3, y: 665, label: 'a fault traced to its place' },
];
const wrap = (t, n) => { const out = []; let cur = ''; for (const w of t.split(' ')) { if ((cur + ' ' + w).trim().length > n) { out.push(cur); cur = w; } else cur = (cur + ' ' + w).trim(); } if (cur) out.push(cur); return out; };

// ---- SVG
const s = [];
s.push(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Segoe UI, Arial, sans-serif">`);
s.push(`<defs><marker id="a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="${SOFT}"/></marker></defs>`);
s.push(`<rect width="${W}" height="${H}" fill="#ffffff"/>`);
s.push(`<text x="${X0}" y="42" font-size="25" font-weight="700" fill="${INK}">${xe(TITLE)}</text><text x="${X0}" y="68" font-size="14" fill="${SOFT}">${xe(SUB)}</text><text x="${X0}" y="88" font-size="12.5" fill="${SOFT}">${xe(LEGEND)}</text>`);
s.push(`<rect x="${strip.x}" y="${strip.y}" width="${strip.w}" height="38" rx="5" fill="#f3eaf8" stroke="${FIELD}"/><text x="${strip.x + strip.w / 2}" y="${strip.y + 16}" font-size="13" font-weight="600" text-anchor="middle" fill="${INK}">${xe(strip.text)}</text><text x="${strip.x + strip.w / 2}" y="${strip.y + 31}" font-size="11.5" text-anchor="middle" fill="${FIELD}">${xe(strip.from)}</text>`);
for (const b of steps) {
  s.push(`<rect x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}" rx="8" fill="${b.k.fill}" stroke="${b.k.stroke}" stroke-width="1.5"/>`);
  let y = b.y + 26;
  for (const l of wrap(b.name, 25)) { s.push(`<text x="${b.x + 12}" y="${y}" font-size="17" font-weight="700" fill="${INK}">${xe(l)}</text>`); y += 21; }
  for (const l of wrap(b.tag, 36)) { s.push(`<text x="${b.x + 12}" y="${y - 2}" font-size="12" fill="${b.k.stroke}">${xe(l)}</text>`); y += 15; }
  y += 10;
  for (const p of b.parts) { const ls = wrap(p, 33); ls.forEach((l, i) => { s.push(`<text x="${b.x + (i ? 24 : 12)}" y="${y}" font-size="13.5" fill="${INK}">${xe((i ? '' : '• ') + l)}</text>`); y += 17; }); y += 6; }
  let fy = b.y + b.h - 12 - 14 * (wrap(b.from, 38).length - 1);
  for (const l of wrap(b.from, 38)) { s.push(`<text x="${b.x + 12}" y="${fy}" font-size="11.5" font-style="italic" fill="${FIELD}">${xe(l)}</text>`); fy += 14; }
}
for (let i = 0; i < steps.length - 1; i++) { const a = steps[i], b = steps[i + 1]; s.push(`<line x1="${a.x + a.w}" y1="${TOP + 60}" x2="${b.x - 1}" y2="${TOP + 60}" stroke="${SOFT}" stroke-width="2" marker-end="url(#a)"/>`); }
for (const r of back) { const a = steps[r.from], b = steps[r.to]; const x1 = a.x + a.w / 2, x2 = b.x + b.w / 2;
  s.push(`<path d="M${x1},${TOP + BH} L${x1},${r.y} L${x2},${r.y} L${x2},${TOP + BH + 2}" fill="none" stroke="${SOFT}" stroke-width="1.5" stroke-dasharray="6 4" marker-end="url(#a)"/>`);
  const tw = r.label.length * 6.1 + 12;
  s.push(`<rect x="${(x1 + x2) / 2 - tw / 2}" y="${r.y - 18}" width="${tw}" height="17" fill="#ffffff"/>`);
  s.push(`<text x="${(x1 + x2) / 2}" y="${r.y - 5}" font-size="12" text-anchor="middle" fill="${SOFT}">${xe(r.label)}</text>`); }
s.push(`<rect x="${bar.x}" y="${bar.y}" width="${bar.w}" height="${bar.h}" rx="8" fill="${bar.k.fill}" stroke="${bar.k.stroke}" stroke-width="1.5"/><text x="${bar.x + 12}" y="${bar.y + 25}" font-size="17" font-weight="700" fill="${INK}">${xe(bar.name)}</text>`);
wrap(bar.line, 250).forEach((l, i) => s.push(`<text x="${bar.x + 12}" y="${bar.y + 47 + i * 17}" font-size="13.5" fill="${INK}">${xe(l)}</text>`));
s.push(`<text x="${bar.x + 12}" y="${bar.y + bar.h - 8}" font-size="11.5" font-style="italic" fill="${FIELD}">${xe(bar.from)}</text>`);
s.push(`<text x="${X0}" y="${H - 70}" font-size="13.5" fill="${INK}">${xe('What is expected, as derivations and not results: the count of tokens falls because no window grows; the charge falls because what is shared is read from the cache and the strongest model writes only what needs it;')}</text>`);
s.push(`<text x="${X0}" y="${H - 52}" font-size="13.5" fill="${INK}">${xe('the time falls because nothing is joined one at a time; faults fall with each independent look. All of it hangs on how often one request writes a place right, which nobody has measured.')}</text>`);
s.push('</svg>');
writeFileSync(join(here, 'kit-redesign.svg'), s.join('\n') + '\n');

// ---- draw.io
const c = []; let n = 2;
const cell = (id, x, y, w, h, k, html) => c.push(`<mxCell id="${id}" value="${xe(html)}" style="rounded=1;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacing=8;fillColor=${k.fill};strokeColor=${k.stroke};fontColor=${INK};fontSize=12;arcSize=4;" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
const edge = (src, dst, label, style) => c.push(`<mxCell id="e${n++}" value="${xe(label)}" style="edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor=${SOFT};fontColor=${SOFT};fontSize=11;endArrow=block;${style}" edge="1" parent="1" source="${src}" target="${dst}"><mxGeometry relative="1" as="geometry"/></mxCell>`);
c.push(`<mxCell id="t" value="${xe(`<b style="font-size:20px">${TITLE}</b><br>${SUB}<br><span style="font-size:11px">${LEGEND}</span>`)}" style="text;html=1;align=left;verticalAlign=top;fontColor=${INK};fontSize=13;" vertex="1" parent="1"><mxGeometry x="${X0}" y="14" width="1500" height="80" as="geometry"/></mxCell>`);
cell('strip', strip.x, strip.y, strip.w, 38, { fill: '#f3eaf8', stroke: FIELD }, `<b>${strip.text}</b><br><i>${strip.from}</i>`);
for (const b of steps) cell(b.id, b.x, b.y, b.w, b.h, b.k, `<b style="font-size:15px">${b.name}</b><br><span style="color:${b.k.stroke}">${b.tag}</span><ul style="margin:6px 0 6px 0;padding-left:16px">${b.parts.map((p) => `<li>${p}</li>`).join('')}</ul><i style="color:${FIELD}">${b.from}</i>`);
cell(bar.id, bar.x, bar.y, bar.w, bar.h, bar.k, `<b style="font-size:15px">${bar.name}</b><br>${bar.line}<br><i style="color:${FIELD}">${bar.from}</i>`);
for (let i = 0; i < steps.length - 1; i++) edge(steps[i].id, steps[i + 1].id, '', '');
for (const r of back) edge(steps[r.from].id, steps[r.to].id, r.label, 'dashed=1;exitX=0.5;exitY=1;entryX=0.5;entryY=1;');
const xml = `<mxfile host="app.diagrams.net"><diagram name="The kit, designed again"><mxGraphModel dx="1400" dy="900" grid="0" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="${W}" pageHeight="${H}" math="0" shadow="0"><root><mxCell id="0"/><mxCell id="1" parent="0"/>${c.join('')}</root></mxGraphModel></diagram></mxfile>\n`;
writeFileSync(join(here, 'kit-redesign.drawio'), xml);
console.log('written: kit-redesign.svg, kit-redesign.drawio');
