// Builds the picture of the positions solution as a pipeline: positions.drawio, positions.svg, shot.html (for a PNG
// by headless Edge) and page.html (the owner's page: picture first, few words). Run: node build-picture.mjs
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url));
const W = 1500, H = 760;
const C = { prog: '#e8f1fb', model: '#fdeccf', store: '#eaf5e6', out: '#f4f4f4' };
// id, x, y, w, h, fill, title, lines
const N = [
  ['code', 30, 60, 190, 90, C.out, 'The codebase', ['at one fixed version']],
  ['index', 270, 60, 230, 90, C.prog, '1. Index, file by file', ['an indexer where one exists,', 'else names from syntax']],
  ['graph', 550, 40, 300, 130, C.store, '2. The map of places', ['outline, body, field, list entry, key', 'links: who uses whose outline,', 'who writes what; how each is known']],
  ['tree', 900, 40, 250, 60, C.store, 'Folder and type tree', ['the index over the map']],
  ['tests', 900, 110, 250, 60, C.store, 'Which test runs what', ['recorded once per codebase']],
  ['job', 30, 250, 190, 90, C.out, 'A job arrives', ['the person’s words']],
  ['locate', 270, 250, 230, 90, C.model, '3. Name the places', ['a model names; the map adds', 'the users of what changes']],
  ['template', 550, 250, 300, 90, C.model, '4. Written first: what spans', ['changed outlines and promises,', 'shared lists, new names']],
  ['cut', 900, 250, 250, 90, C.prog, '5. The cut', ['a piece depends on outlines,', 'not on insides']],
  ['pieces', 1200, 230, 270, 130, C.out, 'Pieces', ['most: independent, one wave', 'one-way need: ordered', 'a circle: one hand']],
  ['write', 270, 450, 230, 90, C.model, '6. Write all pieces at once', ['one request a piece']],
  ['accept', 550, 450, 300, 90, C.prog, '7. Accept', ['outline unchanged? own text only?', 'else: back to step 4, once more']],
  ['check', 900, 450, 250, 90, C.prog, '8. Check', ['only the tests that reach a piece;', 'disjoint pieces share one run']],
  ['land', 1200, 450, 270, 90, C.prog, '9. Whole check once, then land', ['names resolved again;', 'the person’s files change once']],
];
const E = [['code', 'index'], ['index', 'graph'], ['graph', 'tree'], ['graph', 'tests'], ['job', 'locate'], ['graph', 'locate'],
  ['locate', 'template'], ['template', 'cut'], ['graph', 'cut'], ['cut', 'pieces'], ['pieces', 'write'], ['write', 'accept'],
  ['accept', 'check'], ['tests', 'check'], ['check', 'land']];
const by = Object.fromEntries(N.map(n => [n[0], n]));
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const mid = n => [n[1] + n[3] / 2, n[2] + n[4] / 2];
function edgePath(a, b) {
  const [ax, ay] = mid(a), [bx, by2] = mid(b);
  if (Math.abs(ay - by2) < 60) { const x1 = ax < bx ? a[1] + a[3] : a[1], x2 = ax < bx ? b[1] : b[1] + b[3]; return `M${x1},${ay} L${x2},${by2}`; }
  const y1 = ay < by2 ? a[2] + a[4] : a[2], y2 = ay < by2 ? b[2] : b[2] + b[4];
  const ym = (y1 + y2) / 2;
  return `M${ax},${y1} L${ax},${ym} L${bx},${ym} L${bx},${y2}`;
}
let svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" font-family="Segoe UI, Arial, sans-serif">
<defs><marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="#555"/></marker></defs>
<rect width="${W}" height="${H}" fill="#ffffff"/>
<text x="30" y="30" font-size="17" font-weight="600" fill="#222">Before any job: the map is built by programs</text>
<text x="30" y="220" font-size="17" font-weight="600" fill="#222">For each job</text>\n`;
for (const [s, t] of E) svg += `<path d="${edgePath(by[s], by[t])}" fill="none" stroke="#555" stroke-width="1.6" marker-end="url(#a)"/>\n`;
for (const [, x, y, w, h, fill, title, lines] of N) {
  svg += `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${fill}" stroke="#777"/>\n<text x="${x + 12}" y="${y + 24}" font-size="15" font-weight="600" fill="#111">${esc(title)}</text>\n`;
  lines.forEach((l, i) => { svg += `<text x="${x + 12}" y="${y + 46 + i * 19}" font-size="13" fill="#333">${esc(l)}</text>\n`; });
}
const key = [[C.prog, 'a program'], [C.model, 'a model, one request'], [C.store, 'kept between jobs']];
key.forEach(([f, l], i) => { svg += `<rect x="${30 + i * 230}" y="600" width="22" height="16" fill="${f}" stroke="#777"/><text x="${60 + i * 230}" y="613" font-size="13" fill="#333">${l}</text>\n`; });
svg += `<text x="30" y="660" font-size="14" fill="#222">The outline of a piece (its name, inputs, outputs, stated promise) plays the part of a genome region’s margin:</text>
<text x="30" y="682" font-size="14" fill="#222">neighbours read it, and it is fixed before the writing. What changes an outline goes into step 4.</text>
<text x="30" y="722" font-size="13" fill="#666">A design on paper. Nothing in this picture has been built or run.</text>\n</svg>\n`;
writeFileSync(join(here, 'positions.svg'), svg);
// draw.io file with the same boxes and arrows
let cells = '<mxCell id="0"/><mxCell id="1" parent="0"/>';
for (const [id, x, y, w, h, fill, title, lines] of N)
  cells += `<mxCell id="${id}" value="${esc(`<b>${title}</b><br>${lines.join('<br>')}`).replace(/"/g, '&quot;')}" style="rounded=1;whiteSpace=wrap;html=1;align=left;spacingLeft=8;fillColor=${fill};strokeColor=#777777;" vertex="1" parent="1"><mxGeometry x="${x}" y="${y}" width="${w}" height="${h}" as="geometry"/></mxCell>`;
E.forEach(([s, t], i) => { cells += `<mxCell id="e${i}" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;endArrow=block;strokeColor=#555555;" edge="1" parent="1" source="${s}" target="${t}"><mxGeometry relative="1" as="geometry"/></mxCell>`; });
writeFileSync(join(here, 'positions.drawio'), `<mxfile host="app.diagrams.net"><diagram name="positions"><mxGraphModel dx="${W}" dy="${H}" grid="0" page="0"><root>${cells}</root></mxGraphModel></diagram></mxfile>\n`);
writeFileSync(join(here, 'shot.html'), `<!doctype html><html><head><meta charset="utf-8"><title>positions</title><style>body{margin:0;background:#fff}</style></head><body>${svg}</body></html>\n`);
const page = `<title>Positions for code</title>
<style>
  body{background:#fff;color:#1c1c1c}
  .pg .fig{overflow-x:auto}
  .pg{font-family:Segoe UI,Arial,sans-serif;color:#1c1c1c;max-width:1500px;margin:0 auto;padding:20px;background:#fff}
  .pg h1{font-size:24px;margin:0 0 4px} .pg .st{color:#8a4b00;font-size:14px;margin:0 0 14px}
  .pg svg{width:100%;min-width:900px;height:auto;border:1px solid #ddd;border-radius:8px}
  .pg .g{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:14px;margin-top:16px}
  .pg .c{border:1px solid #ddd;border-radius:8px;padding:12px 14px;font-size:14.5px;line-height:1.45}
  .pg .c h2{font-size:15px;margin:0 0 6px} .pg table{border-collapse:collapse;font-size:14px} .pg td,.pg th{border:1px solid #ddd;padding:4px 9px;text-align:left}
</style>
<div class="pg">
<h1>Positions for code: the proposed solution</h1>
<p class="st">A design on paper. Nothing was built, run or counted for it. Every figure below comes from a formula with assumed inputs.</p>
<div class="fig">${svg}</div>
<div class="g">
<div class="c"><h2>Is a graph the best carrier?</h2>Yes, and one particular graph: a map of who uses whose outline and who writes what, with the folder tree as its index. A line cannot carry it. A genome’s links lie in a band along one ordering; code has hubs that are used from everywhere.</div>
<div class="c"><h2>What makes it work like the genome</h2>A piece depends on its neighbour’s outline, not on its inside. Two pieces that keep their outlines are independent by default. What changes an outline is written first. The earlier design tested on everything a piece can reach and so chained jobs into islands.</div>
<div class="c"><h2>The graph is made for this use</h2>Nodes are the places a writer can own. Every link says what it touches and how it is known. Five fixed questions, each answered by a look-up. Sorted tables in memory, about 100 MB per million lines; no graph database.</div>
<div class="c"><h2>Speed against one line of the same work</h2><table><tr><th>job</th><th>4 lanes</th><th>50 lanes</th></tr><tr><td>100 pieces</td><td>3.5 times</td><td>12 to 15 times</td></tr><tr><td>20 pieces</td><td>2.5 times</td><td>3.6 times</td></tr><tr><td>5 pieces</td><td>1.4 times</td><td>1.4 times</td></tr></table>Four lanes never pass four. Small jobs are held by the start and the final check.</div>
<div class="c"><h2>Speed against the shipped session</h2>The two gains multiply. If a session spends three requests a piece and the kit about one and a third: 7 to 10 times at four lanes on 100 pieces, about 6 times on 20. If the kit needs three requests a piece, this gain is gone.</div>
<div class="c"><h2>Tests</h2>Only the tests that reach a piece run for it, and pieces whose tests do not overlap share one run. Four test slots then carry 12 to 48 pieces per request, not 4.</div>
<div class="c"><h2>Not known</h2>How often real changes keep their outlines (the count now running says). How many links a program cannot resolve in code without types. Whether one request writes a piece right (the model test).</div>
<div class="c"><h2>Not read</h2>The reading stopped at this session’s window line. Left unread: the textbook chapters on call graphs in code without types, a tutorial on effect systems, and three of the eight learning files (none of the three bears on this design).</div>
</div></div>\n`;
writeFileSync(join(here, 'page.html'), page);
console.log('wrote positions.svg, positions.drawio, shot.html, page.html in', here);
