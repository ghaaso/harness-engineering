// The plan view's oracle (FM-01): runs the approved second drawing's own page script (poc.html, owner: r58-0039) on its
// data.json, one screen per address, and writes what it drew as plain data: the breadcrumb, the zoom links, every line,
// path and label of its line layer, and every placed box with its class, link and the step numbers it shows.
// The Rust layout of `planview` is compared with this file (planview/tests.rs); nothing here is computed by new code.
//
// Run from anywhere, with the drawing's folder:  node <this folder>/gen.mjs C:/planview-poc/v2
// Writes, next to this file: input.json (data.json with only the fields the layout reads) and expected.json.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const src = process.argv[2];
if (!src) { console.error('usage: node gen.mjs <folder of poc.html and data.json>'); process.exit(2); }
const html = readFileSync(join(src, 'poc.html'), 'utf8');
const data = JSON.parse(readFileSync(join(src, 'data.json'), 'utf8'));
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
if (scripts.length !== 1) throw new Error('expected one inline script in poc.html, found ' + scripts.length);
const page = new Function('window', 'document', 'location', scripts[0]);

function render(search) {
  let out = '';
  const app = { set innerHTML(v) { out = v; }, textContent: '' };
  page({ DATA: data }, { getElementById: () => app }, { search });
  return out;
}

const unesc = s => s.replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
const text = s => unesc(s.replace(/<[^>]*>/g, ''));
function hrefOf(h) {
  if (!h) return null;
  const q = new URLSearchParams(unesc(h).replace(/^\?/, ''));
  return { view: q.get('view'), s: q.get('s') || '', part: +(q.get('part') || 0), step: +(q.get('step') || 0), whole: q.get('whole') === '1' };
}
function attrs(s) { const a = {}; for (const m of s.matchAll(/([a-z0-9-]+)="([^"]*)"/g)) a[m[1]] = m[2]; return a; }
function pen(a) {
  return { stroke: a.stroke, width: +a['stroke-width'], dash: a['stroke-dasharray'] || '', head: a['marker-end'] ? a['marker-end'].replace(/^url\(#|\)$/g, '') : '' };
}
function pathOf(d) {
  const out = [];
  for (const m of d.matchAll(/([MLHVCmlhvcz])([^MLHVCmlhvcz]*)/g)) out.push([m[1], ...m[2].trim().split(/[\s,]+/).filter(Boolean).map(Number)]);
  return out;
}
function wires(page) {
  const i = page.indexOf('<svg class="wires"');
  const body = page.slice(i, page.indexOf('</svg>', i)).replace(/<defs>[\s\S]*?<\/defs>/, '');
  const lines = [], labels = [];
  for (const m of body.matchAll(/<(line|path|text)\b([^>]*?)\/?>(?:([^<]*)<\/text>)?/g)) {
    const a = attrs(m[2]);
    if (m[1] === 'line') lines.push({ line: [+a.x1, +a.y1, +a.x2, +a.y2], ...pen(a) });
    else if (m[1] === 'path') lines.push({ path: pathOf(a.d), ...pen(a) });
    else labels.push({ x: +a.x, y: +a.y, size: +a['font-size'], anchor: a['text-anchor'], text: unesc(m[3] || '') });
  }
  return { lines, labels };
}
// sq(): a step square's state from its fill and stroke
const SQ = { '#3d4a5c|': 'done', '#fff|#3d4a5c': 'doneOnly', '#178f60|': 'now', '#fff|#c97a00': 'open', '#fff4dc|#c97a00': 'dropped', '#fff|#8a95a3': 'pending' };
function squares(s) { return [...s.matchAll(/<rect x="1\.5" y="1\.5"[^>]*?fill="([^"]*)"(?: stroke="([^"]*)")?/g)].map(m => SQ[m[1] + '|' + (m[2] || '')] || '?' + m[1]); }
function listNums(s) { return s.replace(/ and /g, ', ').split(', ').map(Number); }

function blocks(page) {
  const re = /<(a|div) class="([^"]*)"(?: href="([^"]*)")? style="([^"]*left:[^"]*)">/g, found = [];
  for (const m of page.matchAll(re)) found.push({ at: m.index, end: m.index + m[0].length, cls: m[2], href: m[3], style: m[4] });
  const stop = page.indexOf('<div class="legend">');
  return found.map((f, k) => {
    const inner = page.slice(f.end, k + 1 < found.length ? found[k + 1].at : stop);
    const px = n => { const m = new RegExp('(?:^|;)' + n + ':([-0-9.e]+)px').exec(f.style); return m ? +m[1] : null; };
    const b = { cls: f.cls, target: hrefOf(f.href), x: px('left'), y: px('top'), w: px('width'), h: px('height') };
    const c = f.cls.split(' ');
    if (c[0] === 'bx' && inner.includes('class="strip"')) {
      b.strip = [...inner.matchAll(/<span class="pg">([\s\S]*?)<\/span>/g)].map(m => squares(m[1]));
      b.picks = [...inner.matchAll(/<div class="f(?: cur)?"><span class="l[^"]*">([^<]*)<\/span><span class="clamp2">([\s\S]*?)<\/span><\/div>/g)].map(m => [m[1], text(m[2])]);
      b.leftBehind = inner.includes('<div class="flag g">');
    } else if (c[0] === 'bx' && inner.includes('Go into its steps')) {
      b.own = [...inner.matchAll(/<div class="sr"><svg[\s\S]*?<span class="n">(\d+)<\/span>/g)].map(m => +m[1]);
      b.ghosts = [...inner.matchAll(/<div class="sr ghost"><svg[\s\S]*?<span class="n">(\d+)<\/span>/g)].map(m => +m[1]);
      const kd = /<i>the list also kept done steps? ([^<]*)<\/i>/.exec(inner);
      b.keptDone = kd ? listNums(kd[1]) : [];
    } else if (c[0] === 'pn') {
      b.cells = [...inner.matchAll(/<a href="([^"]*)" title="[^"]*"( style="box-shadow[^"]*")?><svg width="24" height="24"( opacity="\.6")?>/g)]
        .map(m => ({ step: hrefOf(m[1]).step, marked: !!m[2], ghost: !!m[3] }));
    } else if (c[0] === 'ext') {
      b.text = text(inner);
    } else if (c[0] === 'pill') {
      b.text = text(inner).replace(/\d\d:\d\d/g, ''); // the clock time is the draw's to write, in the reader's zone
    }
    return b;
  });
}
function frame(page) {
  const cr = /<div class="crumb">([\s\S]*?)<\/div>/.exec(page)[1];
  const crumbs = [...cr.matchAll(/<a href="([^"]*)">([^<]*)<\/a>|<b>([^<]*)<\/b>/g)].map(m => ({ label: unesc(m[2] ?? m[3]), target: hrefOf(m[1]) }));
  const up = /<a class="up" href="([^"]*)">/.exec(page);
  const zoom = /<div class="zoom"><a class="[^"]*" href="([^"]*)">[^<]*<\/a><a class="[^"]*" href="([^"]*)">/.exec(page);
  return { crumbs, up: up ? hrefOf(up[1]) : null, zoom: [hrefOf(zoom[1]), hrefOf(zoom[2])] };
}

// the addresses: every level of every session, each part, each step; everything at once from each level of each session
const qs = ['view=group', 'view=group&whole=1'];
for (const s of data.sessions) {
  qs.push('view=session&s=' + s.short, 'view=session&s=' + s.short + '&whole=1');
  for (const P of s.struct.parts) {
    qs.push('view=part&s=' + s.short + '&part=' + P.n);
    for (const n of P.steps) qs.push('view=step&s=' + s.short + '&part=' + P.n + '&step=' + n);
  }
  const P = s.struct.parts[s.struct.parts.length - 1];
  qs.push('view=part&s=' + s.short + '&part=' + P.n + '&whole=1', 'view=step&s=' + s.short + '&part=' + P.n + '&step=' + P.steps[0] + '&whole=1');
}
const screens = qs.map(q => { const p = render('?' + q); if (!p) throw new Error('nothing drawn for ' + q); return { query: hrefOf('?' + q), ...frame(p), ...wires(p), blocks: blocks(p) }; });

// the input, with only what the layout reads
const keepStep = p => ({ n: p.n, text: p.text, ver: p.ver, state: p.state, flags: p.flags, wasOpen: p.wasOpen, addedAt: p.addedAt, spans: p.spans, doneAt: p.doneAt, droppedAt: p.droppedAt, ms: p.ms });
const input = {
  made: data.made, group: data.group,
  structure: { nodes: data.structure.nodes, links: data.structure.links, twoParents: data.structure.twoParents, roots: data.structure.roots, leaving: data.structure.leaving },
  sessions: data.sessions.map(s => ({ id: s.id, short: s.short, title: s.title, start: s.start, end: s.end, live: s.live, afterPlan: s.afterPlan,
    plan: { lastChange: s.plan.lastChange, steps: s.plan.steps.map(keepStep) }, struct: s.struct })),
};
writeFileSync(join(here, 'input.json'), JSON.stringify(input));
writeFileSync(join(here, 'expected.json'), JSON.stringify({ from: 'C:/planview-poc/v2/poc.html on its data.json (owner: r58-0039)', screens }));
console.log(screens.length + ' screens; ' + screens.reduce((a, s) => a + s.lines.length, 0) + ' lines, ' + screens.reduce((a, s) => a + s.labels.length, 0) + ' labels, ' + screens.reduce((a, s) => a + s.blocks.length, 0) + ' boxes');
