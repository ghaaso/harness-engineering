// Draws the kit's pipeline once, as an SVG picture and as a draw.io file with the same layout.
// Usage: node build-diagram.mjs   (writes kit-pipeline.svg and kit-pipeline.drawio beside this file)
// The PNG is a headless-browser screenshot of the SVG (see README.md here). Text only; no project paths or labels.
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const W = 1840, H = 730, M = 28, BW = 236, GAP = 22, TOP = 170, BH = 300;
const PROG = { fill: '#e8f1fb', stroke: '#2f6fb3' }, SESS = { fill: '#fdf1dc', stroke: '#b9770e' };
const INK = '#1f2933', SOFT = '#52606d';

const steps = [
  { id: 's0', name: 'Code map', tag: 'a program · before the job', kind: PROG, parts: [
    'what is defined where', 'who uses it', 'which tests touch it', 'kept between jobs'] },
  { id: 's1', name: 'Size gate', tag: 'a program · first turn', kind: PROG, parts: [
    'small job: stays in one session', 'larger job: goes on', 'looked at again after the shared decisions'] },
  { id: 's2', name: 'Shared decisions', tag: 'one planner · the only serial step', kind: SESS, parts: [
    'the places to change', 'what each place must do', 'the exact form of every seam',
    'the check each piece must pass', 'checked by a program and one fresh reader',
    'a place is given away when its borders are fixed'] },
  { id: 's3', name: 'Writing', tag: 'many sessions · each in its own copy', kind: SESS, parts: [
    'each takes a run of nearby places', 'an idle writer takes unstarted places',
    'a repeated edit is written once and applied by script', 'long commands run beside the work'] },
  { id: 's4', name: 'Check at every write', tag: 'a program', kind: PROG, parts: [
    'syntax', 'build or types', "the place's tests", "the seam's check",
    'after repeated failures: a fresh session, then the planner'] },
  { id: 's5', name: 'Joining', tag: 'a program · one check slot', kind: PROG, parts: [
    'passed pieces wait here', 'joined in batches', 'whole check on exactly the joined result',
    'a failed batch is split to name the piece', 'its backlog slows new starts'] },
  { id: 's6', name: 'Hand-back', tag: 'facts only', kind: PROG, parts: [
    'what is done and what is not', 'one fresh reader against the request', 'a marker left in the code fails it'] },
];
steps.forEach((s, i) => { s.x = M + i * (BW + GAP); s.y = TOP; });
const X = (i) => steps[i].x, CX = (i) => steps[i].x + BW / 2;

const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
function wrap(text, max) {
  const out = []; let line = '';
  for (const w of text.split(' ')) {
    if ((line + ' ' + w).trim().length > max) { out.push(line); line = w; } else line = (line + ' ' + w).trim();
  }
  if (line) out.push(line);
  return out;
}

// ---- SVG -------------------------------------------------------------------------------------------------------
const o = [];
o.push(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="Arial, Helvetica, sans-serif">`);
o.push(`<defs><marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="${SOFT}"/></marker></defs>`);
o.push(`<rect width="${W}" height="${H}" fill="#ffffff"/>`);
o.push(`<text x="${M}" y="44" font-size="26" font-weight="bold" fill="${INK}">Kit pipeline: one job, from the request to the result</text>`);
o.push(`<text x="${M}" y="70" font-size="15" fill="${SOFT}">Design of 2 December 2026. Nothing shown here is built or tested.</text>`);
// legend
o.push(`<rect x="${W - M - 470}" y="26" width="18" height="18" rx="3" fill="${PROG.fill}" stroke="${PROG.stroke}"/><text x="${W - M - 444}" y="40" font-size="14" fill="${INK}">a program, no model</text>`);
o.push(`<rect x="${W - M - 270}" y="26" width="18" height="18" rx="3" fill="${SESS.fill}" stroke="${SESS.stroke}"/><text x="${W - M - 244}" y="40" font-size="14" fill="${INK}">model sessions</text>`);
// back arrows above the row
const back = [
  { from: 4, to: 3, y: 142, label: 'not passed: back to the same writer' },
  { from: 5, to: 3, y: 116, label: 'the piece at fault goes back' },
  { from: 3, to: 2, y: 142, label: 'a join must change, or a new place is found' },
];
for (const b of back) {
  // the two arrows into "Writing" enter at different points so that no line crosses a label
  const x1 = CX(b.from) - (b.from === 5 ? 40 : 0), x2 = CX(b.to) + (b.from === 5 ? 34 : (b.to === 2 ? 0 : 74));
  o.push(`<path d="M${x1},${TOP} V${b.y} H${x2} V${TOP - 2}" fill="none" stroke="${SOFT}" stroke-width="1.6" stroke-dasharray="6 4" marker-end="url(#a)"/>`);
  if (b.from === 4) o.push(`<text x="${x2 + 10}" y="${b.y - 7}" font-size="13" fill="${SOFT}">${esc(b.label)}</text>`);
  else o.push(`<text x="${(x1 + x2) / 2}" y="${b.y - 7}" font-size="13" fill="${SOFT}" text-anchor="middle">${esc(b.label)}</text>`);
}
// steps
steps.forEach((s, i) => {
  o.push(`<rect x="${s.x}" y="${s.y}" width="${BW}" height="${BH}" rx="10" fill="${s.kind.fill}" stroke="${s.kind.stroke}" stroke-width="1.8"/>`);
  o.push(`<text x="${s.x + 14}" y="${s.y + 32}" font-size="19" font-weight="bold" fill="${INK}">${i < 1 ? '' : i + '. '}${esc(s.name)}</text>`);
  o.push(`<text x="${s.x + 14}" y="${s.y + 53}" font-size="13" fill="${s.kind.stroke}">${esc(s.tag)}</text>`);
  o.push(`<line x1="${s.x + 14}" y1="${s.y + 64}" x2="${s.x + BW - 14}" y2="${s.y + 64}" stroke="${s.kind.stroke}" stroke-opacity="0.35"/>`);
  let y = s.y + 88;
  for (const p of s.parts) {
    const lines = wrap(p, 29);
    o.push(`<circle cx="${s.x + 19}" cy="${y - 5}" r="2.6" fill="${SOFT}"/>`);
    lines.forEach((ln, k) => o.push(`<text x="${s.x + 30}" y="${y + k * 19}" font-size="14.5" fill="${INK}">${esc(ln)}</text>`));
    y += lines.length * 19 + 9;
  }
  if (i < steps.length - 1) o.push(`<line x1="${s.x + BW + 2}" y1="${s.y + BH / 2}" x2="${s.x + BW + GAP - 3}" y2="${s.y + BH / 2}" stroke="${SOFT}" stroke-width="2" marker-end="url(#a)"/>`);
});
// dispatcher band under steps 2..5
const dx = X(2), dw = X(5) + BW - X(2), dy = TOP + BH + 46, dh = 86;
o.push(`<rect x="${dx}" y="${dy}" width="${dw}" height="${dh}" rx="10" fill="${PROG.fill}" stroke="${PROG.stroke}" stroke-width="1.8"/>`);
o.push(`<text x="${dx + 14}" y="${dy + 30}" font-size="20" font-weight="bold" fill="${INK}">Dispatcher</text>`);
o.push(`<text x="${dx + 128}" y="${dy + 30}" font-size="13" fill="${PROG.stroke}">a program · decides what starts next</text>`);
o.push(`<text x="${dx + 14}" y="${dy + 58}" font-size="14.5" fill="${INK}">starts the next writer when a place is ready  ·  keeps claims and done-state from observed facts  ·  wakes on every result  ·  stops a writer that loops or stalls</text>`);
for (const i of [2, 3, 4, 5]) o.push(`<line x1="${CX(i)}" y1="${dy - 2}" x2="${CX(i)}" y2="${TOP + BH + 4}" stroke="${SOFT}" stroke-width="1.6" marker-end="url(#a)" marker-start="url(#a)"/>`);
// small-job lane
const ly = dy + dh + 44, lh = 56, lx = X(1), lw = X(5) + BW - X(1);
o.push(`<path d="M${CX(1) - 60},${TOP + BH} V${ly + lh / 2} H${lx + 150}" fill="none" stroke="${SOFT}" stroke-width="2" marker-end="url(#a)"/>`);
o.push(`<text x="${CX(1) - 52}" y="${TOP + BH + 24}" font-size="13" fill="${SOFT}">small job</text>`);
o.push(`<rect x="${lx + 152}" y="${ly}" width="${lw - 152}" height="${lh}" rx="10" fill="${SESS.fill}" stroke="${SESS.stroke}" stroke-width="1.8"/>`);
o.push(`<text x="${lx + 168}" y="${ly + 34}" font-size="20" font-weight="bold" fill="${INK}">One session</text>`);
o.push(`<text x="${lx + 300}" y="${ly + 34}" font-size="14.5" fill="${INK}">does the whole job, with the code map at hand and long commands running beside the work</text>`);
o.push(`<path d="M${lx + lw},${ly + lh / 2} H${CX(6)} V${TOP + BH + 4}" fill="none" stroke="${SOFT}" stroke-width="2" marker-end="url(#a)"/>`);
o.push('</svg>');
writeFileSync(join(here, 'kit-pipeline.svg'), o.join('\n'));

// ---- draw.io ---------------------------------------------------------------------------------------------------
const xe = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const c = [];
let n = 2;
const vertex = (id, html, x, y, w, h, k, extra = '') => c.push(`<mxCell id="${id}" value="${xe(html)}" style="rounded=1;arcSize=4;whiteSpace=wrap;html=1;align=left;verticalAlign=top;spacing=10;fillColor=${k.fill};strokeColor=${k.stroke};fontColor=${INK};fontSize=14;${extra}" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`);
const edge = (src, dst, label, style) => c.push(`<mxCell id="e${n++}" value="${xe(label)}" style="edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor=${SOFT};fontColor=${SOFT};fontSize=12;endArrow=block;${style}" edge="1" parent="1" source="${src}" target="${dst}"><mxGeometry relative="1" as="geometry"/></mxCell>`);
c.push(`<mxCell id="title" value="${xe('<b style="font-size:24px">Kit pipeline: one job, from the request to the result</b><br><span style="font-size:14px;color:#52606d">Design of 2 December 2026. Nothing shown here is built or tested. Blue: a program, no model. Amber: model sessions.</span>')}" style="text;html=1;align=left;verticalAlign=top;" vertex="1" parent="1"><mxGeometry x="${M}" y="16" width="1200" height="60" as="geometry"/></mxCell>`);
steps.forEach((s, i) => {
  const html = `<b style="font-size:19px">${i < 1 ? '' : i + '. '}${s.name}</b><br><span style="font-size:12px;color:${s.kind.stroke}">${s.tag}</span><hr><ul style="margin:4px 0 0 0;padding-left:18px">${s.parts.map((p) => `<li>${p}</li>`).join('')}</ul>`;
  vertex(s.id, html, s.x, s.y, BW, BH, s.kind);
});
for (let i = 0; i < steps.length - 1; i++) edge(steps[i].id, steps[i + 1].id, '', 'exitX=1;exitY=0.5;entryX=0;entryY=0.5;strokeWidth=2;');
edge('s4', 's3', 'not passed: back to the same writer', 'dashed=1;exitX=0.5;exitY=0;entryX=0.6;entryY=0;');
edge('s5', 's3', 'the piece at fault goes back', 'dashed=1;exitX=0.35;exitY=0;entryX=0.75;entryY=0;');
edge('s3', 's2', 'a join must change, or a new place is found', 'dashed=1;exitX=0.4;exitY=0;entryX=0.5;entryY=0;');
vertex('disp', '<b style="font-size:19px">Dispatcher</b> <span style="font-size:12px;color:#2f6fb3">a program · decides what starts next</span><br>starts the next writer when a place is ready · keeps claims and done-state from observed facts · wakes on every result · stops a writer that loops or stalls', dx, dy, dw, dh, PROG);
for (const i of [2, 3, 4, 5]) edge('disp', steps[i].id, '', `startArrow=block;exitX=${((CX(i) - dx) / dw).toFixed(3)};exitY=0;entryX=0.5;entryY=1;`);
vertex('one', '<b style="font-size:19px">One session</b> does the whole job, with the code map at hand and long commands running beside the work', lx + 152, ly, lw - 152, lh, SESS);
edge('s1', 'one', 'small job', 'exitX=0.25;exitY=1;entryX=0;entryY=0.5;strokeWidth=2;');
edge('one', 's6', '', 'exitX=1;exitY=0.5;entryX=0.5;entryY=1;strokeWidth=2;');
const xml = `<mxfile host="app.diagrams.net"><diagram name="Kit pipeline" id="kit-pipeline"><mxGraphModel dx="1200" dy="800" grid="0" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="0" pageScale="1" pageWidth="${W}" pageHeight="${H}" math="0" shadow="0"><root><mxCell id="0"/><mxCell id="1" parent="0"/>${c.join('')}</root></mxGraphModel></diagram></mxfile>`;
writeFileSync(join(here, 'kit-pipeline.drawio'), xml);
console.log(`wrote kit-pipeline.svg (${W} x ${H}) and kit-pipeline.drawio: ${steps.length} steps, ${steps.reduce((a, s) => a + s.parts.length, 0)} parts, dispatcher, one-session lane`);
