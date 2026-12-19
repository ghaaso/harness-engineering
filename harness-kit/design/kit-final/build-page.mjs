// Builds the page of the final design (content only) and its local preview.
// Usage: node build-page.mjs   (reads kit-final.svg; writes kit-final-design.html and preview-kit-final-design.html)
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { STEPS, FLOWS, LOOPS, QUEUES, STAGES, LIMITS, PACE } from './steps-data.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const svg = readFileSync(join(here, 'kit-final.svg'), 'utf8').replace(/<\?xml[^>]*>\s*/, '').trim();
const step = (n) => STEPS.find((s) => s.n === n);
const cap = (t) => t.charAt(0).toUpperCase() + t.slice(1);

const CHIP = {
  design: '<span class="chip k-design">design: not built or run</span>',
  derived: '<span class="chip k-derived">derived on paper</span>',
  unknown: '<span class="chip k-unknown">not known</span>',
  measured: '<span class="chip k-measured">measured on running work</span>',
};

// ---- step blocks
const loopsOf = (n) => LOOPS.filter((l) => ({ A: [12, 13, 14], B: [11], C: [10], D: [15], E: [17], F: [20], G: [19] }[l.id] || []).includes(n));
const queuesOf = (n) => QUEUES.filter((q) => ({ 'before step 5': [5], 'before step 11': [11], 'before step 13': [13], 'beside step 15': [15], 'before step 17': [17], 'under step 10': [10] }[q.at] || []).includes(n));
function stepBlock(n) {
  const s = step(n), f = FLOWS[n];
  const loops = loopsOf(n).map((l) => `<p class="note loop"><span class="mk-loop" aria-hidden="true"></span><span><b>Goes round again (loop ${l.id}):</b> ${esc(l.text)}. How fast: ${esc(l.pace)}.</span></p>`).join('');
  const queues = queuesOf(n).map((q) => `<p class="note queue"><span class="mk-queue" aria-hidden="true"><i></i><i></i><i></i></span><span><b>Where work waits (${esc(q.at)}):</b> ${esc(q.text)}.${q.first ? ' The first queue to form.' : ''}</span></p>`).join('');
  return `<article class="step">
  <h4><span class="sq ${s.kind}">${n}</span>${esc(s.label)}</h4>
  <p class="does">${esc(cap(s.small))}.</p>
  <dl class="io">
    ${f.takes.length ? `<dt>Takes</dt><dd>${f.takes.map(esc).join('; ')}</dd>` : '<dt>Takes</dt><dd>the person’s words and the code</dd>'}
    ${f.gives.length ? `<dt>Gives</dt><dd>${f.gives.map(esc).join('; ')}</dd>` : '<dt>Gives</dt><dd>the end of the job; the counted results go on to the next job’s plan</dd>'}
    <dt>Idea from</dt><dd>${s.from ? esc(s.from) : 'no field named for this step'}</dd>
  </dl>
  ${loops}${queues}
</article>`;
}
const kindName = { program: 'a program', model: 'a model request', person: 'the person' };
const rangeText = (ids) => (ids.length === 1 ? `step ${ids[0]}` : `steps ${ids[0]} to ${ids[ids.length - 1]}`);

const stageBtns = STAGES.map((st, i) => `<li class="cell"><button type="button" class="stage" data-stage="${st.id}" aria-expanded="${i === 0}" aria-controls="p-${st.id}">
  <span class="sname">${esc(st.name)}</span><span class="ssub">${rangeText(st.steps)}</span>
  <span class="sqs" aria-label="who does each step">${st.steps.map((n) => `<span class="sq ${step(n).kind}" title="${esc(kindName[step(n).kind])}">${n}</span>`).join('')}</span></button></li>${i < STAGES.length - 1 ? '<li class="arr" aria-hidden="true"><svg width="26" height="14" viewBox="0 0 26 14"><path d="M1 7h21M16 2l6 5-6 5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg></li>' : ''}`).join('\n');

const stagePanels = STAGES.map((st, i) => `<section class="panel" id="p-${st.id}" aria-label="${esc(st.name)}"${i === 0 ? '' : ' hidden'}>
  <header class="phead"><h3>${esc(st.name)}</h3>${CHIP.design}</header>
  ${st.words ? `<p class="words">${esc(st.words)}</p>` : ''}
  <div class="steps">${st.steps.map(stepBlock).join('\n')}</div>
</section>`).join('\n');

const ctlPanel = `<section class="panel" id="p-ctl" aria-label="The controller and the record" hidden>
  <header class="phead"><h3>The controller and the record</h3>${CHIP.design}</header>
  <p class="words">6. One controller program decides every start, counts every token where it is spent, and keeps each job inside a budget set beforehand.</p>
  <div class="steps">
    ${stepBlock(20)}
    <article class="step"><h4>The record</h4>
      <p class="does">Written first, every request is made from it. Every change of state is one line, and every step writes it.</p>
      <p class="note"><span><b>What sets the pace.</b> ${esc(PACE)}</span></p></article>
    <article class="step"><h4>Never traded</h4>
      <ul class="plain">${LIMITS.map((l) => `<li>${esc(cap(l))}.</li>`).join('')}</ul></article>
  </div>
</section>`;

const fields = [
  ['Compilers and build systems', 'the test for which pieces are independent; doing again only what was given a changed text.'],
  ['Genome pipelines', 'borders fixed before the work, and the law for how much width can buy.'],
  ['The cell', 'workers that hold nothing; second starts that fire by themselves; a gate that stays closed until told to open.'],
  ['Chemical plants and their safety practice', 'accuracy counted layer by layer for each kind of fault, a layer counting only if independent and proved with planted faults; one objective inside limits.'],
  ['The tree code of astrophysics', 'one shared list for neighbours, and when a far summary must be opened.'],
  ['Laboratory workflow engines', 'the record written before the work; the recipe apart from the equipment.'],
  ['The immune system and memory research', 'how variants are selected; when a stored habit may act.'],
  ['Agent systems built by others', 'measured cases of what fails: helpers that talk, merging at the end.'],
];
const designItems = [
  'A model names the places your request touches. One stronger request writes down what those places must agree on.',
  'A program cuts the job into places and proves which are independent. What it cannot prove stays in one hand.',
  'Many requests write one place each, at once, from shared text kept in the cache.',
  'Programs check every answer; a model looks only where no program can test. A failed attempt is thrown away and made again, never mended.',
  'Accepted changes go onto one copy, your codebase’s own checks run on it, and your files change once, at the end.',
  'One controller program decides every start, counts every token where it is spent, and keeps each job inside a budget set beforehand.',
];
const expected = [
  ['derived', 'One place costs about 8 to 26 thousand tokens. A helper session spends 56 to 59 thousand before it starts work.'],
  ['derived', 'Time is bounded by the share of a job that cannot be spread. With the two values the genome field measured, four at once are 3.4 to 3.9 times as fast as one line.'],
  ['unknown', 'Your codebases’ own value is not known.'],
  ['unknown', 'No ratio against the vendor’s session can be given yet: neither side has been measured on the same job.'],
];
const weak = [
  ['unknown', 'Everything hangs on two shares nobody has measured: how often one request writes a place right, and how much of a job a program can prove independent. If the second is small, most work goes by the side roads.'],
  ['unknown', 'Accuracy is bound where no program can test. In the design’s own worked case, nine tenths of the faults that land are misreadings of the request, and a model’s check may claim little against them.'],
  ['unknown', 'Several facts of the platform were read on its pages and never tried, among them whether small requests share the cache and how many run at once.'],
  [null, 'One model wrote all of it, in seven sessions. Nobody outside has checked it.'],
];
const notRead = [
  'The join opened no source text. It read the frame, the five parts and their hand-backs whole.',
  'The parts opened their sources at chosen lines, not whole. About a third of the mechanisms rest on an earlier account only.',
  'The texts behind eight accounts were never read: the platform’s safety check stopped their readers.',
];

const css = `
:root{--bg:#f6f8fb;--surface:#ffffff;--ink:#1b2430;--ink2:#3f4a58;--ink3:#566170;--line:#d3dbe5;--line2:#e4e9f0;--accent:#2f5f9e;--accent-ink:#1f4672;--accent-tint:#e6eef8;--model:#9a6208;--model-ink:#6b4305;--model-tint:#fcecc8;--person:#3d7d4f;--person-ink:#245234;--person-tint:#e2f1e5;--queue:#c2185b;--loop:#6a3d9a;--grey-tint:#eceff3;
--font:"Segoe UI",system-ui,-apple-system,Roboto,"Helvetica Neue",Arial,sans-serif;
--t-sm:13px;--t-base:16px;--t-md:18px;--t-lead:21px;--t-lg:26px;--t-xl:40px;
--s1:4px;--s2:8px;--s3:12px;--s4:16px;--s5:24px;--s6:32px;--s7:48px;--s8:72px;--r:8px}
body{background:var(--bg);color:var(--ink)}
.kf{background:var(--bg);color:var(--ink);font:var(--t-base)/1.55 var(--font);padding-block:var(--s6) var(--s8);padding-left:max(16px,env(safe-area-inset-left,0px));padding-right:max(16px,env(safe-area-inset-right,0px));-webkit-text-size-adjust:100%}
.kf *{box-sizing:border-box}
.in{max-width:1560px;margin-inline:auto}
.kf h1{font-size:var(--t-xl);line-height:1.12;margin:0 0 var(--s3);font-weight:700;letter-spacing:-.01em;text-wrap:balance}
.kf h2{font-size:var(--t-lg);line-height:1.2;margin:var(--s8) 0 var(--s4);font-weight:700;text-wrap:balance}
.kf h3{font-size:var(--t-md);line-height:1.25;margin:0;font-weight:700;text-wrap:balance}
.kf h4{font-size:var(--t-base);line-height:1.3;margin:0 0 var(--s2);font-weight:700;display:flex;gap:var(--s2);align-items:flex-start}
.kf p{margin:0 0 var(--s3);max-width:65ch}
.lead{font-size:var(--t-lead);line-height:1.4;max-width:46ch;margin-bottom:var(--s4)!important;color:var(--ink)}
.standing{display:flex;gap:var(--s3);align-items:flex-start;flex-wrap:wrap;background:var(--surface);border:1.5px solid var(--ink3);border-radius:var(--r);padding:var(--s3) var(--s4);max-width:82ch}
.standing p{margin:0;max-width:66ch}
.chip{display:inline-block;font-size:var(--t-sm);line-height:1.2;font-weight:600;padding:3px 10px;border-radius:999px;border:1.5px solid;white-space:nowrap}
.k-design{background:var(--grey-tint);border-color:#8a94a0;color:#2c3642}
.k-derived{background:#fff;border-color:var(--accent);color:var(--accent-ink)}
.k-unknown{background:#fff;border:1.5px dashed #5b6673;color:#36404c}
.k-measured{background:var(--ink);border-color:var(--ink);color:#fff}
.kf .legend{display:grid;gap:var(--s2);margin:var(--s5) 0 0;font-size:var(--t-sm);color:var(--ink2)}
.kf .legend .lg{max-width:none;margin:0;display:flex;flex-wrap:wrap;gap:var(--s2) var(--s3);align-items:center}
.row{display:flex;align-items:stretch;list-style:none;padding:0;margin:var(--s5) 0 var(--s2)}
.row .cell{flex:1 1 0;min-width:0;display:flex}
.row .arr{flex:0 0 30px;display:grid;place-items:center;color:var(--ink3)}
.stage{appearance:none;font:inherit;color:var(--ink);text-align:left;width:100%;background:var(--surface);border:1.5px solid var(--line);border-radius:var(--r);padding:var(--s3) var(--s3) var(--s3);cursor:pointer;display:flex;flex-direction:column;gap:var(--s1);min-width:0}
.stage:hover{border-color:var(--accent)}
.stage[aria-expanded="true"]{border-color:var(--accent);background:var(--accent-tint);box-shadow:inset 0 0 0 1px var(--accent)}
.stage:focus-visible,.band:focus-visible,.fit:focus-visible,.pic:focus-visible{outline:3px solid var(--accent);outline-offset:2px}
.sname{font-weight:700;font-size:var(--t-base);line-height:1.25;text-wrap:balance}
.ssub{font-size:var(--t-sm);color:var(--ink3)}
.sqs{display:flex;gap:var(--s1);margin-top:var(--s1);flex-wrap:wrap}
.sq{display:inline-grid;place-items:center;min-width:22px;height:22px;padding:0 4px;border-radius:4px;font-size:12px;font-weight:700;border:1.5px solid;flex:none;line-height:1}
.sq.program{background:var(--accent-tint);border-color:var(--accent);color:var(--accent-ink)}
.sq.model{background:var(--model-tint);border-color:var(--model);color:var(--model-ink)}
.sq.person{background:var(--person-tint);border-color:var(--person);color:var(--person-ink)}
.stage[aria-expanded="true"] .sq.program{background:#fff}
.band{appearance:none;font:inherit;color:var(--ink2);text-align:left;width:100%;background:transparent;border:1px dashed var(--line);border-radius:var(--r);padding:var(--s2) var(--s3);cursor:pointer;display:flex;gap:var(--s3);flex-wrap:wrap;align-items:baseline;font-size:14px}
.band b{color:var(--ink);font-weight:600}
.band:hover{border-color:var(--accent)}
.band[aria-expanded="true"]{background:var(--accent-tint);border-style:solid;border-color:var(--accent)}
.panel{background:var(--surface);border:1px solid var(--line);border-radius:var(--r);padding:var(--s5);margin-top:var(--s3)}
.phead{display:flex;gap:var(--s3);align-items:center;flex-wrap:wrap;margin-bottom:var(--s3)}
.words{font-size:var(--t-md);color:var(--ink);max-width:70ch!important;margin-bottom:var(--s4)!important}
.steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,330px),1fr));gap:var(--s5) var(--s6)}
.step{min-width:0}
.does{color:var(--ink);margin-bottom:var(--s2)!important}
.io{display:grid;grid-template-columns:max-content 1fr;gap:var(--s1) var(--s3);margin:0 0 var(--s2);font-size:14px;color:var(--ink2)}
.io dt{font-weight:600;color:var(--ink3)}
.io dd{margin:0;min-width:0}
.note{display:flex;gap:var(--s2);align-items:flex-start;font-size:14px;color:var(--ink2);margin:0 0 var(--s2)!important}
.note>span:last-child{min-width:0}
.mk-loop{flex:none;width:24px;height:0;margin-top:10px;border-top:2.5px dashed var(--loop)}
.mk-queue{flex:none;display:flex;gap:2px;margin-top:3px}
.mk-queue i{display:block;width:5px;height:15px;background:var(--queue)}
.plain{margin:0;padding-left:1.1em;max-width:60ch}
.plain li{margin-bottom:var(--s1)}
.fields{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--s4);margin:0}
.fields div{min-width:0}
.fields dt{font-weight:700;margin-bottom:2px}
.fields dd{margin:0;color:var(--ink2);max-width:60ch}
.kn{list-style:none;margin:0;padding:0;display:grid;gap:var(--s4)}
.kn li{display:grid;grid-template-columns:175px minmax(0,1fr);gap:var(--s4);align-items:start}
.kn li p{margin:0}
.kn .chipcol{padding-top:2px}
.plainlist{margin:0;padding-left:1.2em;max-width:65ch}
.plainlist li{margin-bottom:var(--s3)}
.cols{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:var(--s7)}
.cols>div{min-width:0}
.cols h2{margin-top:var(--s8)}
.picbar{display:flex;gap:var(--s3);align-items:center;flex-wrap:wrap;margin-bottom:var(--s3)}
.picbar p{margin:0}
.fit{appearance:none;font:inherit;font-size:14px;font-weight:600;color:var(--accent-ink);background:var(--surface);border:1.5px solid var(--accent);border-radius:var(--r);padding:var(--s2) var(--s4);cursor:pointer;min-height:36px}
.fit:hover{background:var(--accent-tint)}
.pic{overflow-x:auto;background:#fff;border:1px solid var(--line);border-radius:var(--r)}
.pic svg{display:block}
.pic.fitted svg{width:100%;height:auto}
@media (max-width:1100px){.row{flex-wrap:wrap;gap:var(--s2)}.row .cell{flex:1 1 200px}.row .arr{display:none}.cols{grid-template-columns:1fr;gap:0}}
@media (max-width:700px){.row .cell{flex:1 1 150px}.kf h1{font-size:30px}.lead{font-size:var(--t-md)}.kn li{grid-template-columns:1fr;gap:var(--s2)}.panel{padding:var(--s4)}.kf h2{margin-top:var(--s7)}}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important;scroll-behavior:auto!important}}
`.replace(/\n\s*/g, '\n').trim();

const js = `(function(){
var btns=[].slice.call(document.querySelectorAll('[data-stage]'));
var panels=[].slice.call(document.querySelectorAll('.panel'));
function openStage(id){btns.forEach(function(b){b.setAttribute('aria-expanded',String(b.getAttribute('data-stage')===id));});panels.forEach(function(p){p.hidden=(p.id!=='p-'+id);});}
btns.forEach(function(b){b.addEventListener('click',function(){openStage(b.getAttribute('data-stage'));});});
var fit=document.getElementById('fit'),pic=document.getElementById('pic');
if(fit&&pic){fit.addEventListener('click',function(){var on=pic.classList.toggle('fitted');fit.textContent=on?'Show at full size':'Fit the picture to the page width';fit.setAttribute('aria-pressed',String(on));});}
})();`;

const html = `<title>Kit Final Design</title>
<meta name="claude:viewport-fit-sides" content="cover">
<style>
${css}
</style>
<div class="kf"><div class="in">
<header>
<h1>The kit’s final design</h1>
<p class="lead">Programs do the deciding and the checking. A model is asked only in small single requests with no tools, on text a program prepared, and whatever it writes is a proposal.</p>
<div class="standing">${CHIP.design}<p><b>This is a design and a hypothesis.</b> Nothing of it is built, run or tested, and you have not yet passed it. The final design is finished as a design.</p></div>
</header>

<nav aria-label="The stages of one job">
<ol class="row">
${stageBtns}
</ol>
<button type="button" class="band" data-stage="ctl" aria-expanded="false" aria-controls="p-ctl"><b>One controller and one record, under every stage</b><span>It decides every start, counts every token (step 20), and keeps the record of every change.</span></button>
</nav>
<main>
${stagePanels}
${ctlPanel}
<div class="legend" aria-label="How each statement is known, and who does each step"><p class="lg"><b>How a statement is known:</b> ${CHIP.design} ${CHIP.derived} ${CHIP.unknown} ${CHIP.measured} <span>(none of this design is measured)</span></p>
<p class="lg"><b>Who does a step:</b> <span class="sq program">n</span> a program <span class="sq model">n</span> a model request <span class="sq person">n</span> the person</p></div>

<div class="cols"><div>
<h2>The answer first</h2>
<p>The final design is finished as a design. Nothing has been built or run. It asks the question of the design before it (the third version) again, with everything the fields hold: each of the 558 mechanisms from the fifteen fields now has a verdict, and 397 of them carry one of the thirty decisions. It can be built whole and then tested backwards from one real job, as you ruled.</p>

<h2>What the design is</h2>
<p>Programs do the deciding and the checking. A model is asked only in small single requests with no tools, on text a program prepared, and whatever it writes is a proposal.</p>
<ol class="plainlist">${designItems.map((t) => `<li>${esc(t)}</li>`).join('')}</ol>

</div><div>
<h2>What each field gave</h2>
<dl class="fields">${fields.map(([a, b]) => `<div><dt>${esc(a)}</dt><dd>${esc(cap(b))}</dd></div>`).join('')}</dl>

</div></div>
<div class="cols"><div>
<h2>What changed from the design before</h2>
<p>The kind of worker and “the agreed text first” stay, each with the law that puts it there. New: the test behind the cut; accuracy counted per kind of fault; a budget for every job; a controller that names which limit binds; rules held by how the kit is made, not by asking the model; a record from which any step can be made again; side roads for work that cannot be cut; a report that says where every token and second above the floor went. Gone: five of its mechanisms, each replaced by one with a stated law.</p>
<p>The five parts did not fit each other in sixteen places. Each is settled, and twenty decisions were changed to match.</p>

</div><div>
<h2>What is expected, and how that is known</h2>
<p>Nothing was measured. What stands is arithmetic on laws, with assumed sizes:</p>
<ul class="kn">${expected.map(([k, t]) => `<li><span class="chipcol">${CHIP[k]}</span><p>${esc(t)}</p></li>`).join('')}</ul>

</div></div>
<div class="cols"><div>
<h2>The weakest points</h2>
<ul class="kn">${weak.map(([k, t]) => `<li><span class="chipcol">${k ? CHIP[k] : ''}</span><p>${esc(t)}</p></li>`).join('')}</ul>
</div><div>
<h2>What was not read</h2>
<ul class="plainlist">${notRead.map((t) => `<li>${esc(t)}</li>`).join('')}</ul>
<h2>What needs your word</h2>
<p>Every run: first a sitting of a few tens of requests on the platform’s facts, then one real job.</p>
</div></div>

<h2>The whole picture</h2>
<div class="picbar"><p>One job from the request to the hand-back: twenty steps in six lanes, seven loops, six places where work waits. It is drawn wide; scroll sideways, or fit it to the page.</p><button type="button" class="fit" id="fit" aria-pressed="false">Fit the picture to the page width</button></div>
<div class="pic" id="pic" tabindex="0" role="group" aria-label="The whole picture of the final pipeline, scrolls sideways">
${svg}
</div>
</main>
</div></div>
<script>${js}</script>
`;
writeFileSync(join(here, 'kit-final-design.html'), html);
const preview = `<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body{margin:0}body{font:14px system-ui,sans-serif}img{max-width:100%}[hidden]{display:none!important}</style></head><body>\n${html}</body></html>\n`;
writeFileSync(join(here, 'preview-kit-final-design.html'), preview);
console.log('bytes', html.length);
