// Builds the comparison page (content only) and its local preview.
// Usage: node build-compare.mjs   (writes kit-versions-compared.html and preview-kit-versions-compared.html)
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

const KITS = [
  { id: 'k1', name: 'First kit (v1)', short: 'First kit', badge: 'ran', badgeText: 'RAN (measured)', under: 'rules and programs around ordinary sessions',
    what: 'The first kit is rules and programs around ordinary sessions: the right model per job, token limits, hand-overs, tests side by side. It has run. Its biggest measured gain is on a part of the work: the test suite ran about five times faster. No whole job was measured.' },
  { id: 'k2', name: 'Second kit (v2)', short: 'Second kit', badge: 'design', badgeText: 'DESIGN', under: '2 Dec',
    what: 'The second kit was the first design for running a whole job. You found it generic; the review agreed: the research was flattened, with no numbers.' },
  { id: 'k3', name: 'Third kit (v3)', short: 'Third kit', badge: 'design', badgeText: 'DESIGN', under: '8 Dec',
    what: 'The third kit changed the core: each piece of code is written by one small model request with no tools, a program splits the job, one strong model writes down what the pieces must agree on, and everything is checked once at the end. It traced about one in eight of the research’s mechanisms. Only 5 of 876 kept their rule, conditions and numbers.' },
  { id: 'k4', name: 'Final design', short: 'Final design', badge: 'design', badgeText: 'DESIGN', under: '10 Dec',
    what: 'The final design keeps that core and writes out every part. It uses about seven in ten of the 558 research blocks. Up to four in ten come with rule, conditions and numbers. Not checked part by part.' },
];
const ARROWS = [
  'from rules around sessions to a design for running a whole job',
  'one small request with no tools per piece; a program splits the job',
  'every part written out; seven times more of the research used',
];

// kind: m measured, d derived, u not known
const BANDS = [
  ['Time taken', [['m', 'Test suite about 5 times faster (596 s to 120 s); no whole job timed.'], ['d', 'A formula only; no figure given.'], ['d', 'About 12 minutes against 2 hours for one example job; ceiling about 17 times.'], ['d', '3.4 to 3.9 times at four at once (this PC’s test slots); 13 to 40 times at fifty, untried.']]],
  ['Throughput', [['m', '7 writers at once instead of 3; the app refuses a 21st helper.'], ['u', 'Bounded by the token windows; no figure.'], ['u', 'Jobs per window; no figure.'], ['d', 'A 100-piece job about 0.4 to 3.7 points of the weekly meter, by model.']]],
  ['Efficiency', [['m', 'One build used 2.3 times the tokens planned.'], ['u', 'Defined as work kept over work paid; no figure.'], ['u', 'Defined against the least each job could cost; no figure.'], ['u', 'Same, with the gap split into named parts; no figure.']]],
  ['Token count', [['m', '97 % of tokens are re-reads; a fresh helper carries 56 to 60 thousand before any work.'], ['u', 'Its own words: not known which way the sum goes.'], ['d', 'About 100 to 240 thousand per piece; falls only by a small factor.'], ['u', 'Says it rises with shared text; no figure.']]],
  ['Token cost', [['m', 'On the meter a cheap-model token weighs 0.15 to 0.8 of a top-model token; a cached re-read about 1 %.'], ['u', 'Reported only.'], ['d', 'About 14 thousand fresh-token equivalents per piece.'], ['d', '8 to 26 thousand per piece, depending on what output costs, which nobody has measured.']]],
  ['Quality', [['m', 'In the work it watched, 7 of 20 “done” claims were later contradicted (not a gain of the kit).'], ['u', 'Expected not lower; no figure.'], ['d', 'Three good checks would meet the target, by its formula.'], ['d', 'One extra check still leaves errors 65 times over target; misreadings of the request dominate.']]],
  ['Hallucinations', [['m', '46 % of helper “done” reports had no passing check behind them (in the work it watched).'], ['u', 'Counted at its gates; no figure.'], ['d', 'Made-up names caught by a program; zero for those, by design.'], ['d', 'Same, sharper; anything a program cannot check is not known.']]],
];
const KN = { m: ['measured', 'measured'], d: ['derived', 'derived'], u: ['unknown', 'not known'] };

// bars: used share, dark share of own total (fractions), kind
const BARS = [
  { kit: 'First kit', used: 0, dark: 0, total: 'not counted', kind: 'r', text: 'None of the later research fields (its own engineering research); one rule with a measured size.', know: 'a reading' },
  { kit: 'Second kit', used: 30 / 32, dark: 0, total: '32 principles traced', kind: 'r', text: 'About 30 principles of 2 fields, all flattened; none with its rule, conditions and numbers.', know: 'a reading' },
  { kit: 'Third kit', used: 103 / 876, dark: 5 / 876, total: '876 mechanisms', kind: 'c', text: '103 used (12 %); 5 with rule, conditions and numbers.', know: 'counted' },
  { kit: 'Final design', used: 397 / 558, dark: 246 / 558, total: '558 blocks', kind: 'c', text: '397 used (71 %); at most 246 (44 %) with rule, conditions and numbers. The 246 were not checked at each decision.', know: 'counted' },
];

const STEPS = [
  ['Programs only, no tokens: how much of real past jobs can be proven independent.', 'can end the design', 'Programs only, no tokens. Run the splitting program over past changes in a few real codebases: how much of each job can be proven independent? If most jobs are one piece, the approach falls back to ordinary sessions.'],
  ['A few dozen requests, under a million tokens: shared loading, how many at once, what tokens cost.', null, 'A few dozen requests, under a million tokens. Can small requests share what is already loaded? How many run at once? What does each kind of token cost?'],
  ['How often one small request writes its piece right; what each check misses.', null, 'Real pieces of code. How often does one small request get its piece right, and what does each check miss?'],
  ['One job at widths 1, 2, 4 and 8: the real speed curve.', null, 'One job at widths 1, 2, 4 and 8. The real speed curve.'],
  ['Paired against plain Claude Code, each job twice: the real answer.', null, 'Paired against plain Claude Code, same jobs, twice each. The only step that answers your question for real.'],
];

const cellHtml = (kit, [k, t]) => `<div class="cell2 ${KN[k][0]}"><div class="ch"><span class="ck">${esc(kit.short)}</span><span class="kn-tag">${KN[k][1]}</span></div><p>${esc(t)}</p></div>`;
const bandHtml = ([name, cells]) => `<section class="bandrow" aria-label="${esc(name)}"><h3>${esc(name)}</h3><div class="cells">${cells.map((c, i) => cellHtml(KITS[i], c)).join('')}</div></section>`;

const nodes = KITS.map((k, i) => `<li class="cellk"><button type="button" class="node ${k.badge}" data-kit="${k.id}" aria-expanded="${i === 0}" aria-controls="p-${k.id}"><span class="nname">${esc(k.name)}</span><span class="badge b-${k.badge}">${esc(k.badgeText)}</span><span class="nunder">${esc(k.under)}</span></button></li>${i < 3 ? `<li class="arrk" aria-hidden="true"><span class="aline"><svg width="34" height="14" viewBox="0 0 34 14"><path d="M1 7h29M24 2l6 5-6 5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg></span><span class="aphrase">${esc(ARROWS[i])}</span></li>` : ''}`).join('\n');
const panels = KITS.map((k, i) => `<section class="kpanel" id="p-${k.id}" aria-label="${esc(k.name)}"${i === 0 ? '' : ' hidden'}><h3>${esc(k.name)}</h3><p>${esc(k.what)}</p></section>`).join('\n');

const bars = BARS.map((b) => {
  const pct = (x) => (x * 100).toFixed(2) + '%';
  const dark = b.dark > 0 ? `<span class="seg dark" style="width:${pct(b.dark)};min-width:3px"></span>` : '';
  const light = b.used > 0 ? `<span class="seg light" style="width:${pct(b.used)}"></span>` : '';
  const empty = b.used === 0 ? '<span class="empty">not counted</span>' : '';
  return `<div class="bar ${b.kind === 'c' ? 'counted' : 'reading'}"><div class="bn">${esc(b.kit)}</div><div class="track" role="img" aria-label="${esc(b.kit + ': ' + b.text)}">${light}${dark}${empty}</div><div class="bt"><b>${esc(b.total)}</b><span class="kn-tag">${esc(b.know)}</span></div><p class="bx">${esc(b.text)}</p></div>`;
}).join('\n');

const strip = STEPS.map(([a, tag, longer], i) => `<li class="ms"><span class="mn">${i + 1}</span><div><p class="mshort"><b>${esc(a)}</b></p>${tag ? `<span class="chip k-end">${esc(tag)}</span>` : ''}<p class="mlong">${esc(longer)}</p></div></li>`).join('');

const css = `
:root{--bg:#f6f8fb;--surface:#ffffff;--ink:#1b2430;--ink2:#3f4a58;--ink3:#566170;--line:#d3dbe5;--line2:#e4e9f0;--accent:#2f5f9e;--accent-ink:#1f4672;--accent-tint:#e6eef8;--accent-mid:#b9cde6;--grey-tint:#eceff3;--end:#8a2d2d;--end-tint:#f9e6e6;
--font:"Segoe UI",system-ui,-apple-system,Roboto,"Helvetica Neue",Arial,sans-serif;
--t-sm:13px;--t-base:16px;--t-md:18px;--t-lead:21px;--t-lg:26px;--t-xl:40px;
--s1:4px;--s2:8px;--s3:12px;--s4:16px;--s5:24px;--s6:32px;--s7:48px;--s8:72px;--r:8px}
body{background:var(--bg);color:var(--ink)}
.kc{background:var(--bg);color:var(--ink);font:var(--t-base)/1.55 var(--font);padding-block:var(--s6) var(--s8);padding-left:max(16px,env(safe-area-inset-left,0px));padding-right:max(16px,env(safe-area-inset-right,0px));-webkit-text-size-adjust:100%}
.kc *{box-sizing:border-box}
.in{max-width:1560px;margin-inline:auto}
.kc h1{font-size:var(--t-xl);line-height:1.12;margin:0 0 var(--s3);font-weight:700;letter-spacing:-.01em;text-wrap:balance}
.kc h2{font-size:var(--t-lg);line-height:1.2;margin:var(--s8) 0 var(--s4);font-weight:700;text-wrap:balance}
.kc h3{font-size:var(--t-md);line-height:1.25;margin:0 0 var(--s2);font-weight:700;text-wrap:balance}
.kc p{margin:0 0 var(--s3);max-width:65ch}
.ask{font-size:var(--t-md);color:var(--ink2);margin-bottom:var(--s4)!important}
.verdict{font-size:var(--t-lg);line-height:1.3;font-weight:700;max-width:40ch!important;margin-bottom:var(--s3)!important;text-wrap:balance}
.sub{font-size:var(--t-md);color:var(--ink2);max-width:60ch!important}
.chip{display:inline-block;font-size:var(--t-sm);line-height:1.2;font-weight:600;padding:3px 10px;border-radius:999px;border:1.5px solid;white-space:nowrap}
.k-end{background:var(--end-tint);border-color:var(--end);color:var(--end)}
.legend{display:flex;flex-wrap:wrap;gap:var(--s2) var(--s5);align-items:center;font-size:var(--t-sm);color:var(--ink2);margin:var(--s5) 0 0}
.legend .lg{display:flex;gap:var(--s2);align-items:center;margin:0;max-width:none}
.sw{display:inline-block;width:34px;height:18px;border-radius:4px;flex:none}
.sw.measured,.cell2.measured{background:var(--accent-mid);border:2px solid var(--accent)}
.sw.derived,.cell2.derived{background:repeating-linear-gradient(135deg,#fff 0 6px,var(--accent-tint) 6px 9px);border:1.5px solid var(--accent)}
.sw.unknown,.cell2.unknown{background:var(--grey-tint);border:1.5px dashed #5b6673}
.row{display:flex;align-items:stretch;list-style:none;padding:0;margin:var(--s6) 0 var(--s2)}
.row .cellk{flex:0 0 220px;display:flex}
.row .arrk{flex:1 1 0;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:0 var(--s3);color:var(--ink3);text-align:center}
.aphrase{font-size:var(--t-sm);line-height:1.35;margin-top:var(--s1);max-width:24ch}
.node{appearance:none;font:inherit;color:var(--ink);text-align:left;width:100%;background:var(--surface);border:1.5px solid var(--line);border-radius:var(--r);padding:var(--s3) var(--s4);cursor:pointer;display:flex;flex-direction:column;gap:var(--s2);min-width:0;align-items:flex-start}
.node:hover{border-color:var(--accent)}
.node[aria-expanded="true"]{border-color:var(--accent);background:var(--accent-tint);box-shadow:inset 0 0 0 1px var(--accent)}
.node:focus-visible,.fit:focus-visible{outline:3px solid var(--accent);outline-offset:2px}
.nname{font-weight:700;font-size:var(--t-md);line-height:1.2}
.nunder{font-size:var(--t-sm);color:var(--ink2);line-height:1.35}
.badge{font-size:12px;font-weight:700;letter-spacing:.04em;padding:3px 8px;border-radius:4px;line-height:1}
.b-ran{background:var(--ink);color:#fff;border:1.5px solid var(--ink)}
.b-design{background:#fff;color:#2c3642;border:1.5px dashed #5b6673}
.kpanel{background:var(--surface);border:1px solid var(--line);border-radius:var(--r);padding:var(--s5);margin-top:var(--s3)}
.kpanel p{margin:0;font-size:var(--t-md);max-width:70ch}
.cols{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:var(--s7)}
.cols>div{min-width:0}
.cols h2{margin-top:var(--s7)}
.plainlist{margin:0;padding-left:1.2em;max-width:65ch}
.plainlist li{margin-bottom:var(--s3)}
.bandrow{display:grid;grid-template-columns:150px minmax(0,1fr);gap:var(--s4);align-items:start;padding-block:var(--s3);border-top:1px solid var(--line2)}
.bandrow h3{margin:var(--s2) 0 0;font-size:var(--t-md)}
.cells{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:var(--s3)}
.cell2{border-radius:var(--r);padding:var(--s3);min-width:0;display:flex;flex-direction:column;gap:var(--s2)}
.cell2 p{margin:0;font-size:15px;line-height:1.45}
.cell2.unknown p{color:var(--ink3)}
.ch{display:flex;justify-content:space-between;gap:var(--s2);align-items:baseline;flex-wrap:wrap}
.ck{font-size:var(--t-sm);font-weight:700;color:var(--ink2)}
.kn-tag{font-size:12px;font-weight:600;color:var(--ink2)}
.cell2.measured .kn-tag{color:var(--accent-ink)}
.colhead{display:grid;grid-template-columns:150px minmax(0,1fr);gap:var(--s4);margin-bottom:var(--s2)}
.colhead .cells{font-size:var(--t-sm);font-weight:700;color:var(--ink2)}
.sectionnote{font-size:var(--t-sm);color:var(--ink2);margin-top:var(--s3)!important}
.bar{display:grid;grid-template-columns:130px minmax(0,1fr) 230px;gap:var(--s1) var(--s4);align-items:center;margin-bottom:var(--s4)}
.bn{font-weight:700}
.blegend{display:flex;flex-wrap:wrap;gap:var(--s2) var(--s5);font-size:var(--t-sm);color:var(--ink2);margin:0 0 var(--s4)}
.blegend span{display:flex;gap:var(--s2);align-items:center}
.blegend i{display:inline-block;width:34px;height:14px;border:1.5px solid var(--line);border-radius:3px}
.blegend .l{background:var(--accent-mid)}.blegend .d{background:var(--accent-ink)}.blegend .h{background:repeating-linear-gradient(135deg,#fff 0 4px,var(--accent-mid) 4px 7px)}
.track{position:relative;height:26px;background:#fff;border:1.5px solid var(--line);border-radius:4px;overflow:hidden;display:flex;align-items:stretch}
.seg{position:absolute;left:0;top:0;bottom:0;display:block}
.counted .seg.light{background:var(--accent-mid)}
.counted .seg.dark{background:var(--accent-ink)}
.reading .seg.light{background:repeating-linear-gradient(135deg,#fff 0 4px,var(--accent-mid) 4px 7px);border-right:1.5px solid var(--accent)}
.reading .seg.dark{background:var(--accent-ink)}
.empty{position:absolute;inset:0;display:grid;align-items:center;padding-left:var(--s3);font-size:var(--t-sm);color:var(--ink3);border:0;background:var(--grey-tint);border-radius:2px;outline:1.5px dashed #5b6673;outline-offset:-1.5px}
.bt{display:flex;gap:var(--s2);align-items:baseline;flex-wrap:wrap}
.bx{grid-column:2/4;margin:0!important;font-size:14px;color:var(--ink2);max-width:80ch!important}
.mstrip{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:var(--s4);counter-reset:none}
.ms{display:flex;gap:var(--s3);align-items:flex-start;min-width:0;position:relative}
.mn{flex:none;display:grid;place-items:center;width:30px;height:30px;border-radius:50%;background:var(--ink);color:#fff;font-weight:700;font-size:15px}
.ms>div{min-width:0}
.mshort{font-size:15px;line-height:1.4;margin:0 0 var(--s2)!important}
.mlong{font-size:14px;color:var(--ink2);margin:var(--s2) 0 0!important}
.endsbox{background:var(--end-tint);border:1.5px solid var(--end);border-radius:var(--r);padding:var(--s3) var(--s4);max-width:75ch;margin-top:var(--s5)}
.endsbox p{margin:0;color:#4d1a1a}
.small{font-size:14px;color:var(--ink2);max-width:75ch!important}
@media (max-width:1300px){.cells{grid-template-columns:repeat(2,minmax(0,1fr))}.mstrip{grid-template-columns:repeat(2,minmax(0,1fr))}.cols{grid-template-columns:1fr;gap:0}}
@media (max-width:1100px){.row{flex-wrap:wrap;gap:var(--s3)}.row .cellk{flex:1 1 200px}.row .arrk{flex:1 1 100%;flex-direction:row;gap:var(--s3);padding:0}.aphrase{max-width:none;margin:0}.bandrow,.colhead{grid-template-columns:1fr}.colhead{display:none}.bar{grid-template-columns:110px minmax(0,1fr)}.bt{grid-column:1/3}.bx{grid-column:1/3}}
@media (max-width:700px){.kc h1{font-size:30px}.verdict{font-size:22px}.cells,.mstrip{grid-template-columns:1fr}.kpanel{padding:var(--s4)}.kc h2{margin-top:var(--s7)}.bar{grid-template-columns:1fr}.bt,.bx{grid-column:1}.row .cellk{flex:1 1 100%}}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important;scroll-behavior:auto!important}}
`.replace(/\n\s*/g, '\n').trim();

const js = `(function(){
var btns=[].slice.call(document.querySelectorAll('[data-kit]'));
var panels=[].slice.call(document.querySelectorAll('.kpanel'));
function openKit(id){btns.forEach(function(b){b.setAttribute('aria-expanded',String(b.getAttribute('data-kit')===id));});panels.forEach(function(p){p.hidden=(p.id!=='p-'+id);});}
btns.forEach(function(b){b.addEventListener('click',function(){openKit(b.getAttribute('data-kit'));});});
})();`;

const html = `<title>Kit Versions Compared</title>
<meta name="claude:viewport-fit-sides" content="cover">
<style>
${css}
</style>
<div class="kc"><div class="in">
<header>
<h1>The four kits side by side</h1>
<p class="ask">Are we improving, and are we on pace?</p>
<p class="verdict">Improving on paper, not yet in results: only the first kit has run, and the speed ceiling all three designs derive is the same.</p>
<p class="sub">Nothing after the first kit has been built or tried. Every measured number is from November.</p>
</header>

<nav aria-label="The four kits, left to right">
<ol class="row">
${nodes}
</ol>
</nav>
<div id="kitpanels">
${panels}
</div>
<div class="legend" aria-label="How each statement is known"><span><b>How a statement is known:</b></span>
<p class="lg"><span class="sw measured"></span>measured on a real run on this PC</p>
<p class="lg"><span class="sw derived"></span>derived: a design’s own arithmetic with assumed inputs; nothing ran</p>
<p class="lg"><span class="sw unknown"></span>not known: nobody has stated or measured it</p></div>

<main>
<div class="cols"><div>
<h2>Are we improving?</h2>
<p>On paper, yes. In results, nobody knows yet. Only the first kit has ever run. The other three are designs. Each takes in more of the research and is more honest about its limits, but none has been tried, so none has shown it beats the first kit or plain Claude Code.</p>
<h2>Are we on pace for extreme gains?</h2>
<p>Not yet. Every measured number we have is from November, from the first kit. Three designs in eight days changed what we expect, not what we know. And by the final design’s own arithmetic, extreme speed on this PC depends on two things nobody has tried.</p>
</div><div>
<h2>Better on paper</h2>
<p>Far more of the research, with its numbers. Every measure is set against the least each job could cost. Safety checks that prove themselves at the start of every job. Memory from job to job is back.</p>
<h2>Worse, or still weak</h2>
<ul class="plainlist">
<li>The speed ceiling has not moved. All three designs use the same formula and give about the same figure. On this PC four test slots limit what runs at once, so the final design’s ceiling is about 3.4 to 3.9 times faster than one line of work. That is near the first kit’s best measured part. Its 13 to 40 times needs about fifty requests at once and tests that keep up. Nobody has tried that.</li>
<li>Accuracy: in the design’s own example, most errors that slip through are misreadings of the request, which no test catches. One check by a second model still leaves errors 65 times over target. Accuracy rests on how well the shared plan is written.</li>
<li>It has grown to thirty decisions and sixty measurements; the third kit’s smaller build was priced at about 265 million tokens.</li>
<li>One model wrote all three designs. Nobody outside it has checked them.</li>
</ul>
</div></div>

<h2>The seven measures</h2>
<p class="small">One band for each measure. In each band the four kits stand in the same order as above, and each statement shows how it is known. Only the first kit has any measured number.</p>
<div class="colhead" aria-hidden="true"><span></span><div class="cells"><span>First kit</span><span>Second kit</span><span>Third kit</span><span>Final design</span></div></div>
${BANDS.map(bandHtml).join('\n')}

<h2>What each kit carries of the research</h2>
<p class="small">Each bar is drawn against its own total, printed at its end. The totals are counted on different units, so the bars are not one scale. Light: used. Dark: used with its rule, conditions and numbers. Counts of the design’s text are a count of the design’s text, not a result.</p>
<div class="blegend"><span><i class="l"></i>used (counted)</span><span><i class="d"></i>used with its rule, conditions and numbers</span><span><i class="h"></i>used (a reading, not a count)</span></div>
<div class="bars">
${bars}
</div>

<h2>What would tell us, in order</h2>
<ol class="mstrip">${strip}</ol>
<div class="endsbox"><p>The design names what would end it: most jobs cannot be split; small requests cost no less than a session; more than half of a job must run step after step; or more errors after hand-back than plain Claude Code.</p></div>
<p class="sub" style="margin-top:24px"><b>Each step needs your word. The first two cost almost nothing.</b></p>

<p class="small" style="margin-top:48px">All measured numbers: one repository, one PC, October and November 2026, mostly one trial. Every design was written by one model; nobody outside it has checked them.</p>
</main>
</div></div>
<script>${js}</script>
`;
writeFileSync(join(here, 'kit-versions-compared.html'), html);
const preview = `<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body{margin:0}body{font:14px system-ui,sans-serif}img{max-width:100%}[hidden]{display:none!important}</style></head><body>\n${html}</body></html>\n`;
writeFileSync(join(here, 'preview-kit-versions-compared.html'), preview);
console.log('bytes', html.length);
