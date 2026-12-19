// draw.mjs: version 3 of the first-page picture (2026-12-01), after Impeccable's critique rubric and distill were
// applied to version 2. Same facts (facts.json, read at 20:02). Run: node draw.mjs, then shoot page.html at 1870 x 660.
// What the critique changed: one box carries the weight (the one that waits for him), finished boxes recede, no count
// badges, no state key (each box says its state in a word), no frame around opened children (a plain second level),
// no side bars or hard offset shadows (Impeccable's quality floor), one view control instead of six buttons.
// Truth repairs after the skills run of 2026-12-01 (SKILLS-RUN.md; the approved drawing is first-page-v3-approved.png):
// every drawn statement carries the provenance mark of the weakest fact it rests on (status words, the notes about what
// is inside a box, the count of sessions that wait); a box that waits still says when sessions inside it wait; the
// "began yesterday" note is gone (it marked one of four boxes that began yesterday); the hooks block says when it was read.
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const HERE = dirname(fileURLToPath(import.meta.url));
const F = JSON.parse(readFileSync(join(HERE, 'facts.json'), 'utf8'));
const D = JSON.parse(readFileSync(join(HERE, 'data.json'), 'utf8'));
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const cls = w => 's-' + w.split(' ')[0];
const kids = new Map(); for (const s of F.sessions) if (s.starter.kind === 'session') (kids.get(s.starter.by) || kids.set(s.starter.by, []).get(s.starter.by)).push(s);
const takenBy = new Map(); for (const s of F.sessions) if (s.tookOverFrom && !takenBy.has(s.tookOverFrom.from)) takenBy.set(s.tookOverFrom.from, s);
const key = s => (/[A-Za-z]/.test(s.started) ? '0' : '1') + s.started.slice(-5);
const weakest = list => list.some(s => s.status.how === 'not known') ? 'not known' : list.some(s => s.status.how === 'worked out') ? 'worked out' : 'recorded';
const dash = how => how === 'worked out' ? ' class="dw"' : '';
const members = r => { const out = []; (function go(s) { out.push(s); (kids.get(s.id) || []).forEach(go); })(r); return out; };
const boxOf = r => { const mem = members(r); let h = r; while (takenBy.has(h.id) && mem.includes(takenBy.get(h.id))) h = takenBy.get(h.id);
  const rest = mem.filter(s => s !== h && s.today); const wW = rest.filter(s => s.status.word === 'working'), wA = rest.filter(s => s.status.word === 'waits for you');
  return { r, mem, h, has: mem.length > 1, inW: wW.length > 0, inA: wA.length > 0, inWhow: weakest(wW), inAhow: weakest(wA) }; };
let boxes = F.sessions.filter(s => s.starter.kind !== 'session').sort((a, b) => key(a) < key(b) ? -1 : 1).map(boxOf);
for (const b of boxes.slice()) { const t = b.r.tookOverFrom; const from = t && boxes.find(o => o !== b && o.mem.some(s => s.id === t.from)); if (from) { boxes = boxes.filter(x => x !== b); boxes.splice(boxes.indexOf(from) + 1, 0, b); b.after = from; } }

const W = 1870, H = 660, NW = 240, NH = 78, NY = 196, GAP = 40, TG = 130;
const CHEV = '<svg class="chev" width="14" height="14" viewBox="0 0 14 14"><path d="M5 3l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>';
function node(b, x, y, open) { const st = b.h.status, w = st.word; const tone = w === 'waits for you' ? ' attn' : w === 'finished' ? ' mute' : '';
  const inside = b.inA ? `<span class="in s-waitst">· <span${dash(b.inAhow)}>waits inside</span></span>` : b.inW ? `<span class="in s-workingt">· <span${dash(b.inWhow)}>work inside</span></span>` : '';
  return `<div class="node${tone}${open ? ' open' : ''}" style="left:${x}px;top:${y}px"><div class="nm">${esc(b.r.title)}</div>
<div class="stt"><i class="d ${cls(w)}"></i><span class="w ${cls(w)}t${st.how === 'worked out' ? ' wo' : ''}">${esc(w)}</span>${inside}</div>${b.has ? CHEV : ''}</div>`; }
const took = (x1, x2, y) => `<path class="ln wo arrow" d="M${x1 + 6} ${y} H${x2 - 9}"/><rect x="${(x1 + x2) / 2 - 40}" y="${y - 32}" width="80" height="22" rx="11" class="tag"/><text x="${(x1 + x2) / 2}" y="${y - 16.5}" class="tagt">took over</text>`;

let x = Math.round((W - (boxes.length * NW + (boxes.length - 1) * GAP + boxes.filter(b => b.after).length * (TG - GAP))) / 2), html = '', svg = '';
const youX = W / 2, youY = 98, busY = 162;
const o = boxes.filter(b => b.h === b.r && b.has).sort((a, b) => b.mem.length - a.mem.length)[0];   // the box shown opened
for (const b of boxes) { if (b.after) x += TG - GAP; b.x = x; html += node(b, x, NY, b === o); const cx = x + NW / 2;
  svg += b.r.starter.kind === 'you' ? `<path class="ln" d="M${youX} ${youY + 32} V${busY} H${cx} V${NY}"/>` : `<path class="ln nk" d="M${cx} ${NY - 24} V${NY}"/><text x="${cx + 8}" y="${NY - 10}" class="q">?</text>`;
  if (b.after) svg += took(b.after.x + NW, x, NY + NH / 2); x += NW + GAP; }

// the opened box: what it started itself, as a plain second level
const ch = (kids.get(o.r.id) || []).slice().sort((a, b) => key(a) < key(b) ? -1 : 1).map(boxOf); const CY = NY + NH + 72, STEP = NW + 112, ocx = o.x + NW / 2;
ch.forEach((c, i) => { c.x = o.x - (ch.length - 1 - i) * STEP; html += node(c, c.x, CY, false); svg += `<path class="ln" d="M${ocx} ${NY + NH} V${NY + NH + 36} H${c.x + NW / 2} V${CY}"/>`; });
for (const c of ch) { const p = c.r.tookOverFrom && ch.find(q => q.r.id === c.r.tookOverFrom.from); if (p) svg += took(p.x + NW, c.x, CY + NH / 2); }

// detail on demand: the pop-up of the box that waits for him
const p = boxes.find(b => b.h.status.word === 'waits for you') || boxes[0]; const ps = p.h.status; const m = /^([\s\S]*?): "([\s\S]*)"$/.exec(ps.record); const PX = p.x - 170, PY = NY + NH + 18;
html += `<div class="pop" style="left:${PX}px;top:${PY}px"><i class="notch" style="left:${p.x - PX + 70}px"></i><div class="ph"><i class="d ${cls(ps.word)}"></i><span class="w ${cls(ps.word)}t${ps.how === 'worked out' ? ' wo' : ''}">${esc(ps.word)}</span> since ${esc(p.h.lastRecord)}</div>
${m ? `<div class="pq">“${esc(m[2])}”</div>` : ''}<div class="pf">${ps.how === 'recorded' ? 'Recorded' : 'Worked out'}: ${esc(m ? m[1] : ps.record)}.<br>Recorded: started by you, ${esc(p.r.started)}.</div></div>`;
svg += `<path d="M${p.x + 176} ${NY + 44} l0 19 l5 -4.5 l3.5 8 l3.2 -1.4 l-3.5 -8 l6.8 0 z" fill="#1b2230" stroke="#fff" stroke-width="1.3"/>`;

const hk = { refused: 0, failed: 0 }; for (const e of D.events) if (e.t >= D.replayStart && /^hook:/.test(e.part) && e.result in hk) hk[e.result] += e.n || 1;
const n = F.counts.status.words; const waiting = F.sessions.filter(s => s.today && s.status.word === 'waits for you');
const hooksAt = new Date(Date.parse(D.generated) + 5 * 3600000).toISOString().slice(11, 16); const at = new Date(Date.parse(F.asOf) + 5 * 3600000).toISOString().slice(11, 16);
const page = `<!doctype html><html><head><meta charset="utf-8"><title>Session tool: first page, version 3</title><style>
*{box-sizing:border-box}body{margin:0;width:${W}px;height:${H}px;position:relative;overflow:hidden;font-family:"Segoe UI",system-ui,sans-serif;color:#1b2230;background:#f4f5f7 radial-gradient(#dfe3ea 1px,transparent 1.1px) 0 0/24px 24px}
.top{position:absolute;left:0;top:0;width:100%;height:60px;background:#fff;border-bottom:1px solid #d9dde5;display:flex;align-items:center;padding:0 ${boxes[0].x}px;gap:16px}
.app{font-size:19px;font-weight:650}.when{font-size:14px;color:#4b5565;margin-right:30px}
.seg{display:flex;border:1px solid #2b3345;border-radius:8px;overflow:hidden;font-size:15px;font-weight:600}.seg span{padding:8px 16px}.seg span+span{border-left:1px solid #2b3345}.seg .on{background:#1f2a44;color:#fff}
.step{display:flex;align-items:center;gap:6px;font:inherit;font-size:15px;font-weight:600;border:1px solid #2b3345;background:#fff;border-radius:8px;padding:8px 12px;color:#1b2230}.step small{font-size:13.5px;font-weight:400;color:#4b5565}.step .chev{position:static}
.hint{font-size:14px;color:#4b5565;margin-left:8px}.tot{margin-left:auto;font-size:15.5px;font-weight:600;color:#9a3a06}.tot .d{margin-right:8px}
.d{display:inline-block;width:9px;height:9px;border-radius:50%}
.you{position:absolute;left:${youX - 44}px;top:${youY}px;width:88px;height:32px;border-radius:16px;background:#1f2a44;color:#fff;font-size:16px;font-weight:650;text-align:center;line-height:32px}
.node{position:absolute;width:${NW}px;height:${NH}px;background:#fff;border:1px solid #c5cbd6;border-radius:10px;padding:10px 12px 0 16px;box-shadow:0 1px 3px rgba(20,30,50,.10);color:#1b2230}
.node.mute{background:#fbfbfc;border-color:#dde1e8;box-shadow:none}.node.mute .nm{color:#4b5565;font-weight:550}
.node.attn{background:#fff6e8;border:2px solid #e07b00;padding:9px 11px 0 15px;box-shadow:0 2px 7px rgba(160,90,0,.20)}.node.attn .stt{left:15px;bottom:8px}.node.attn .chev{right:9px;bottom:9px}
.node.open{border-color:#3a4458;border-width:1.5px}.node.open .chev{transform:rotate(90deg)}
.nm{font-size:15px;font-weight:600;line-height:1.26}.stt{position:absolute;left:16px;bottom:9px;font-size:13px;white-space:nowrap}.stt .d{margin-right:6px}
.w{font-weight:650}.w.wo,.dw{border-bottom:1.5px dashed currentColor;padding-bottom:1px}.in{margin-left:5px}.yd{color:#4b5565}
.chev{position:absolute;right:10px;bottom:10px;color:#3a4458}
.s-working{background:#2f6bea}.s-waits{background:#e07b00}.s-quiet{background:#98a3b5}.s-finished{background:#58b77b}.s-abandoned{background:#c22626}
.s-workingt{color:#1848c4}.s-waitst{color:#9a3a06}.s-quiett{color:#465166}.s-finishedt{color:#17653a}.s-abandonedt{color:#8a1c1c}.s-nott{color:#555}
svg.ov{position:absolute;left:0;top:0;pointer-events:none}.ln{fill:none;stroke:#3a4458;stroke-width:1.6}.ln.wo{stroke-dasharray:6 5}.ln.nk{stroke:#777;stroke-dasharray:2 4}.arrow{marker-end:url(#ah)}
.tag{fill:#fff;stroke:#3a4458;stroke-width:1.3;stroke-dasharray:4 3}.tagt{font-size:12.5px;font-weight:600;text-anchor:middle;fill:#1b2230}.q{font-size:14px;fill:#555;font-weight:700}
.pop{position:absolute;width:310px;background:#fff;border:1px solid #aeb6c3;border-radius:10px;padding:12px 15px 11px;box-shadow:0 8px 22px rgba(20,30,50,.16);font-size:14px;line-height:1.4}
.notch{position:absolute;top:-7px;width:12px;height:12px;background:#fff;border-left:1px solid #aeb6c3;border-top:1px solid #aeb6c3;transform:rotate(45deg)}.ph{font-size:15px}.ph .d{margin-right:7px}.pq{margin-top:6px}.pf{margin-top:8px;font-size:13px;color:#4b5565}
.hooks{position:absolute;left:${boxes[0].x}px;top:${H - 104}px;width:${NW}px;height:62px;background:#fff;border:1px solid #c5cbd6;border-radius:10px;padding:9px 16px;box-shadow:0 1px 3px rgba(20,30,50,.10)}.hooks b{font-size:15px;font-weight:600}.hooks .hat{font-size:13px;color:#4b5565;margin-left:8px}.hooks div{font-size:13px;color:#4b5565;margin-top:3px}
.key{position:absolute;right:${W - boxes[boxes.length - 1].x - NW}px;top:${H - 66}px;font-size:13.5px;color:#4b5565}.key span{margin-left:22px;white-space:nowrap}.key svg{vertical-align:middle;margin-right:7px}
</style></head><body>
<div class="top"><span class="app">Session tool</span><span class="when">1 Dec · read ${at}</span>
<div class="seg"><span class="on">All sessions</span><span>Hooks</span></div><button class="step">Narrower <small>to Hooks</small>${CHEV}</button><span class="hint">One session and Its files open from a box</span>
<div class="tot"><i class="d s-waits"></i><span${dash(weakest(waiting))}>${n['waits for you']} sessions wait for you</span></div></div>
<div class="you">You</div>${html}
<div class="hooks"><b>Hooks</b><span class="hat">read ${hooksAt}</span><div>${hk.refused} refused · ${hk.failed} failed today</div>${CHEV}</div>
<div class="key"><span><svg width="34" height="10"><path d="M1 5 H33" class="ln"/></svg>recorded</span><span><svg width="34" height="10"><path d="M1 5 H33" class="ln wo"/></svg>worked out</span><span><b>?</b>&nbsp; not known</span></div>
<svg class="ov" width="${W}" height="${H}"><defs><marker id="ah" markerWidth="10" markerHeight="10" refX="8" refY="5" orient="auto"><path d="M1 1 L9 5 L1 9" fill="none" stroke="#3a4458" stroke-width="1.6"/></marker></defs>${svg}</svg>
</body></html>`;
writeFileSync(join(HERE, 'page.html'), page);
console.log(boxes.map(b => b.r.title.slice(0, 22) + '|' + b.h.status.word + (b.inW ? ' w' : '') + (b.inA ? ' a' : '')).join(' ; '), '| opened:', o.r.title.slice(0, 20), ch.length);
