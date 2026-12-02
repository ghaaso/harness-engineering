// Draws the harness kit v2 pipeline once, as an SVG picture and as a draw.io file with the same layout.
// Usage: node build-diagram.mjs   (writes harness-kit-v2.svg and harness-kit-v2.drawio beside this file)
// The PNG is a headless-browser screenshot of the SVG (see ../README.md). Text only; no project paths or labels.
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const W = 1840, H = 720, TOP = 120, BOT = 480, MID = 250;
const PROG = { fill: '#e8f1fb', stroke: '#2f6fb3' }, SESS = { fill: '#fdf1dc', stroke: '#b9770e' }, BOTH = { fill: '#edf4e4', stroke: '#5b7f2a' };
const INK = '#1f2933', SOFT = '#52606d';
const xe = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

const boxes = [
  { id: 'map', x: 20, y: TOP, w: 220, h: 360, k: PROG, name: '1. Code map and memory', tag: 'a program · before the job',
    parts: ['what is defined where, and who uses it', 'which tests touch which code', 'what changed together in the past', 'what earlier jobs here left behind'] },
  { id: 'gate', x: 260, y: TOP, w: 210, h: 360, k: PROG, name: '2. Gate: size and kind', tag: 'a program and the first turn',
    parts: ['small job, or a job of judgment: one session', 'target not yet known, with a failing case: search by variants', 'otherwise: the pipeline to the right', 'looked at again as the plan grows'] },
  { id: 'plan', x: 490, y: TOP, w: 270, h: 175, k: SESS, gate: 1, name: '3. Plan by levels', tag: 'model sessions · the strongest model',
    parts: ['all areas and their borders first', 'its own planner for a large area', 'places from rules, by a program', 'doubtful decisions tried first'] },
  { id: 'load', x: 490, y: 305, w: 270, h: 175, k: BOTH, name: 'Load the sites ahead', tag: 'programs and short sessions',
    parts: ['every area that may be needed', 'more of them than will be used', "a worker's reading done once", 'kept alive by a clock; spares'] },
  { id: 'write', x: 780, y: TOP, w: 240, h: 360, k: SESS, name: '4. Write', tag: 'model sessions · short workers',
    parts: ['one place per worker, started by a switch', 'a worker proposes a change and holds nothing afterwards', 'a chain of dependent steps stays in one hand', 'idle slots: a second attempt, or an early start', 'a faster model where the decisions are fixed'] },
  { id: 'check', x: 1040, y: TOP, w: 230, h: 360, k: PROG, name: '5. Check each proposal', tag: 'a program',
    parts: ["applied in the kit's own copies, never in the user's files", 'cheap checks, in order', 'the first attempt that passes is kept', 'a failure goes back in a few lines'] },
  { id: 'land', x: 1290, y: TOP, w: 280, h: 175, k: PROG, gate: 2, name: '6. Land', tag: "a program · the kit's own line",
    parts: ['passed places are joined in batches', 'checks sized to what the change can reach', 'whoever read a changed part is told at once'] },
  { id: 'whole', x: 1290, y: 305, w: 280, h: 82, k: PROG, name: 'Whole check beside the work', tag: 'programs · as many at once as the machine carries', parts: [] },
  { id: 'lens', x: 1290, y: 398, w: 280, h: 82, k: SESS, name: 'Fresh reviewers', tag: 'sessions · findings go to the planner', parts: [] },
  { id: 'back', x: 1590, y: TOP, w: 230, h: 360, k: PROG, gate: 3, name: '7. Hand back', tag: 'a program',
    parts: ['the whole check on exactly the result', 'states facts only', "the user's code is changed once, in one step", 'the earlier state is kept, so it can be put back'] },
];
const disp = { id: 'disp', x: 490, y: 545, w: 1080, h: 92, k: PROG, name: "The work's own record, and the dispatcher", tag: 'a program outside the sessions',
  line: 'the state of the work is kept on the work: places, claims, what was read, changes, results · every free slot is used · a stopped place goes back with its account · the pace is set where work piles up' };
const TITLE = 'Harness kit v2: one job, from the request to the result';
const SUB = 'Design of 2 December 2026. Nothing shown here is built or tested.';
const STRIP_A = 'before a gate: may be started in excess, raced, or thrown away';
const STRIP_B = 'kept: checked before anyone inherits it';
const LANE = 'a small job, or a job whose worth is judgment: one session does it, with commands running beside the work';
const BACK_A = 'a failure goes back to its worker', BACK_B = 'the whole check finds a fault: that place is opened again';
const GATES = "Three gates: the shared decisions (step 3), the kit's own line (step 6), the user's code (step 7).";

const wrap = (t, n) => { const out = []; let cur = ''; for (const w of t.split(' ')) { if ((cur + ' ' + w).trim().length > n) { out.push(cur); cur = w; } else cur = (cur + ' ' + w).trim(); } if (cur) out.push(cur); return out; };

// ---- SVG
const s = [];
s.push(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Segoe UI, Arial, sans-serif">`);
s.push(`<defs><marker id="a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="${SOFT}"/></marker></defs>`);
s.push(`<rect width="${W}" height="${H}" fill="#ffffff"/>`);
s.push(`<text x="20" y="42" font-size="24" font-weight="700" fill="${INK}">${xe(TITLE)}</text><text x="20" y="68" font-size="14" fill="${SOFT}">${xe(SUB)}</text>`);
s.push(`<rect x="490" y="90" width="780" height="22" rx="4" fill="#edf4e4" stroke="#5b7f2a"/><text x="880" y="106" font-size="13" text-anchor="middle" fill="#3d5a17">${xe(STRIP_A)}</text>`);
s.push(`<rect x="1290" y="90" width="530" height="22" rx="4" fill="#fbe9e7" stroke="#b3402e"/><text x="1555" y="106" font-size="13" text-anchor="middle" fill="#8a2f21">${xe(STRIP_B)}</text>`);
const draw = (b) => {
  s.push(`<rect x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}" rx="8" fill="${b.k.fill}" stroke="${b.k.stroke}" stroke-width="1.5"/>`);
  let y = b.y + 26;
  for (const l of wrap(b.name, Math.floor((b.w - 24) / 9.4))) { s.push(`<text x="${b.x + 12}" y="${y}" font-size="17" font-weight="700" fill="${INK}">${xe(l)}</text>`); y += 21; }
  for (const l of wrap(b.tag, Math.floor((b.w - 24) / 6.3))) { s.push(`<text x="${b.x + 12}" y="${y - 3}" font-size="12" fill="${b.k.stroke}">${xe(l)}</text>`); y += 15; }
  y += 8;
  for (const p of b.parts || []) {
    const ls = wrap(p, Math.floor((b.w - 40) / 6.7));
    s.push(`<circle cx="${b.x + 17}" cy="${y - 4}" r="2.4" fill="${INK}"/>`);
    for (const l of ls) { s.push(`<text x="${b.x + 26}" y="${y}" font-size="13.5" fill="${INK}">${xe(l)}</text>`); y += 17; }
    y += 6;
  }
};
boxes.forEach(draw);
for (const b of boxes.filter((x) => x.gate)) {
  const bx = b.x + b.w - 74, by = b.y + 9;
  s.push(`<rect x="${bx}" y="${by}" width="64" height="22" rx="11" fill="#fbe9e7" stroke="#b3402e"/><text x="${bx + 32}" y="${by + 15.5}" font-size="12.5" font-weight="700" text-anchor="middle" fill="#8a2f21">gate ${b.gate}</text>`);
}
draw({ ...disp, parts: [] });
wrap(disp.line, 150).forEach((l, i) => s.push(`<text x="${disp.x + 12}" y="${disp.y + 64 + i * 17}" font-size="13.5" fill="${INK}">${xe(l)}</text>`));
for (const [x1, x2] of [[240, 258], [470, 488], [760, 778], [1020, 1038], [1270, 1288], [1570, 1588]]) s.push(`<path d="M${x1},${MID} H${x2}" stroke="${SOFT}" stroke-width="1.6" marker-end="url(#a)"/>`);
const dash = `stroke="${SOFT}" stroke-width="1.5" stroke-dasharray="6 4" fill="none" marker-end="url(#a)"`;
s.push(`<path d="M780,180 H762" ${dash}/>`);
s.push(`<path d="M1155,${BOT} V506 H930 V${BOT + 2}" ${dash}/><text x="1042" y="498" font-size="12.5" text-anchor="middle" fill="${SOFT}">${xe(BACK_A)}</text>`);
s.push(`<path d="M1430,${BOT} V534 H870 V${BOT + 2}" ${dash}/><text x="1150" y="526" font-size="12.5" text-anchor="middle" fill="${SOFT}">${xe(BACK_B)}</text>`);
s.push(`<path d="M365,${BOT} V660 H1705 V${BOT + 2}" stroke="${SESS.stroke}" stroke-width="1.6" fill="none" marker-end="url(#a)"/><text x="1035" y="652" font-size="13.5" text-anchor="middle" fill="${SESS.stroke}">${xe(LANE)}</text>`);
let lx = 20; const ly = 698;
for (const [k, t] of [[PROG, 'a program, no model in it'], [SESS, 'model sessions'], [BOTH, 'both']]) { s.push(`<rect x="${lx}" y="${ly - 12}" width="18" height="14" rx="3" fill="${k.fill}" stroke="${k.stroke}"/><text x="${lx + 25}" y="${ly}" font-size="13" fill="${SOFT}">${xe(t)}</text>`); lx += 45 + t.length * 7; }
s.push(`<path d="M${lx},${ly - 5} H${lx + 34}" ${dash}/><text x="${lx + 42}" y="${ly}" font-size="13" fill="${SOFT}">work going back</text>`);
s.push(`<text x="${lx + 170}" y="${ly}" font-size="13" fill="${SOFT}">${xe(GATES)}</text>`);
s.push('</svg>');
writeFileSync(join(here, 'harness-kit-v2.svg'), s.join('\n') + '\n');

// ---- draw.io (same cells; arrows are routed by draw.io)
const c = [];
const vertex = (b, html) => c.push(`<mxCell id="${b.id}" value="${xe(html)}" style="rounded=1;arcSize=4;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacing=10;fillColor=${b.k.fill};strokeColor=${b.k.stroke};fontColor=${INK};fontSize=13;" vertex="1" parent="1"><mxGeometry x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}" as="geometry"/></mxCell>`);
let n = 0;
const edge = (src, dst, label, style) => c.push(`<mxCell id="e${n++}" value="${xe(label)}" style="edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor=${SOFT};fontColor=${SOFT};fontSize=12;endArrow=block;${style}" edge="1" parent="1" source="${src}" target="${dst}"><mxGeometry relative="1" as="geometry"/></mxCell>`);
c.push(`<mxCell id="title" value="${xe(`<b style="font-size:24px">${TITLE}</b><br><span style="font-size:14px;color:#52606d">${SUB} ${GATES}</span>`)}" style="text;html=1;align=left;verticalAlign=top;" vertex="1" parent="1"><mxGeometry x="20" y="14" width="1500" height="60" as="geometry"/></mxCell>`);
const html = (b) => `<b style="font-size:17px">${b.name}</b>${b.gate ? ` <b style="font-size:12px;color:#8a2f21">[gate ${b.gate}]</b>` : ''}<br><span style="font-size:12px;color:${b.k.stroke}">${b.tag}</span>` + ((b.parts || []).length ? `<ul style="margin:6px 0 0 0;padding-left:18px">${b.parts.map((p) => `<li>${p}</li>`).join('')}</ul>` : '') + (b.line ? `<br>${b.line}` : '');
boxes.forEach((b) => vertex(b, html(b)));
vertex(disp, html(disp));
[['map', 'gate'], ['gate', 'plan'], ['gate', 'load'], ['plan', 'write'], ['load', 'write'], ['write', 'check'], ['check', 'land'], ['land', 'back']].forEach(([a, b]) => edge(a, b, '', ''));
edge('check', 'write', BACK_A, 'dashed=1;');
edge('whole', 'write', BACK_B, 'dashed=1;');
edge('write', 'plan', 'a finding that touches a shared decision', 'dashed=1;');
edge('gate', 'back', LANE, `strokeColor=${SESS.stroke};fontColor=${SESS.stroke};`);
const xml = `<mxfile host="app.diagrams.net"><diagram name="Harness kit v2" id="harness-kit-v2"><mxGraphModel dx="1200" dy="800" grid="0" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="0" pageScale="1" pageWidth="${W}" pageHeight="${H}" math="0" shadow="0"><root><mxCell id="0"/><mxCell id="1" parent="0"/>${c.join('')}</root></mxGraphModel></diagram></mxfile>\n`;
writeFileSync(join(here, 'harness-kit-v2.drawio'), xml);
console.log('written: harness-kit-v2.svg, harness-kit-v2.drawio');
