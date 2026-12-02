// Page break-it tests of step 0.4 (second helper, FM-01.breakit for the page checks): for each page check of page.mjs, one
// made-up broken page (a script put into today's page through ctx.inject, drive.mjs setInject, run before the page's own
// scripts) that breaks one thing the check holds; the check must fail on it. A check whose floor is "no worse than today"
// first takes its clean measure on the same machine (ctx.baselineMode), so it fails because of the break, not for want of
// a baseline. The clean pass of every check on today's tool is the run of README.md, "Written by step 0.4 (second helper)".
//   node --test docs/program/monitor/round9/migration/checks/pages.test.mjs        (about 20 minutes: run it in the background)
// Not here: C-001 to C-004 and C-024 run tool/src/shoot.mjs unchanged, which has no place for an injected script.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { PAGE, c062build } from './page.mjs';
import { closeAll } from './drive.mjs';
import { makeSample } from './make-fixture.mjs';
import { CannotRun } from './lib.mjs';

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-pages-')), FX = path.join(TMP, 'fx'), FA = path.join(TMP, 'after');
makeSample({ out: FX }); makeSample({ out: FA, now: Date.UTC(2026, 10, 25, 10) });
after(async () => { await closeAll(); fs.rmSync(TMP, { recursive: true, force: true }); });

const NEEDS_BASE = ['C-005', 'C-017', 'C-019', 'C-021', 'C-026', 'C-027', 'C-028'];
const ctxOf = (inject, more = {}) => ({ opts: { fixture: FX, 'fixture-after': FA, minutes: 0.5 }, target: 'today', level: 1, inject, testRuns: 1, walkStates: ['v0'], ...more });
async function broken(id, inject, more) {
  const ctx = ctxOf(inject, more), body = id === 'C-062' ? c062build : PAGE[id];
  if (NEEDS_BASE.includes(id)) { const m = await body({ ...ctxOf(null, more), baselineMode: true }); ctx.baseline = { values: { [id]: m.measure } }; }
  let r; try { r = await body(ctx); } catch (e) { if (e instanceof CannotRun) r = { value: 'did not run (' + e.message + ')', pass: false }; else throw e; }
  console.log('  ' + id + ' on the broken page: ' + (r.pass ? 'HOLDS' : 'fails') + ': ' + String(r.value).slice(0, 300));
  return r;
}
// step 0.4 (folded): a live check that failed because the live page never got data proved nothing about its break (C-027,
// C-029, C-042 and C-043 "failed" that way on 24 Nov while the session was locked); such a failure fails the test
async function wantFail(id, inject, more) {
  const r = await broken(id, inject, more);
  assert.ok(!/^did not run/.test(String(r.value)), id + ' did not run on the broken page: ' + r.value);
  assert.ok(!/showed no data|a run did not finish|drew no frame/.test(String(r.value)), id + ' failed without its break being tried: ' + r.value);
  assert.equal(r.pass, false, id + ' held on a broken page: ' + r.value);
}

// ---- the breaks (page scripts)
const css = (rule) => String.raw`(function(){function add(){var s=document.createElement("style");s.textContent=${JSON.stringify(rule)};(document.head||document.documentElement).appendChild(s)}if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",add);else add()})();`;
const swallow = (sel) => String.raw`(function(){["pointerdown","pointerup","mousedown","mouseup","click","dblclick"].forEach(function(t){window.addEventListener(t,function(e){var x=e.target&&e.target.closest?e.target.closest(${JSON.stringify(sel)}):null;if(x){e.stopImmediatePropagation();e.preventDefault()}},{capture:true,passive:false})})})();`;
const keyOff = (test) => String.raw`(function(){["keydown","keyup","keypress"].forEach(function(t){window.addEventListener(t,function(e){if(${test}){e.stopImmediatePropagation();e.preventDefault()}},true)})})();`;
const onTool = (body) => String.raw`(function(){var v;Object.defineProperty(window,"__tool",{configurable:true,get:function(){return v},set:function(T){v=T;${body}}})})();`;
const observe = (fn) => String.raw`(function(){var f=${fn};new MutationObserver(f).observe(document,{childList:true,subtree:true,characterData:true})})();`;
const BUSY_FRAMES = String.raw`(function(){var r=window.requestAnimationFrame.bind(window);window.requestAnimationFrame=function(cb){return r(function(t){var e=performance.now()+60;while(performance.now()<e){}cb(t)})}})();`;
const WIDE = css('#stage::after{content:"";display:block;flex:none;width:3000px;min-width:3000px;height:1px}');
const TALL = css('#stage::after{content:"";display:block;flex:none;height:1500px;min-height:1500px;width:1px}');

test('C-005: Esc swallowed by a window listener fails', () => wantFail('C-005', keyOff('e.key==="Escape"')));
test('C-006: a busy loop in each animation frame fails', () => wantFail('C-006', BUSY_FRAMES));
test('C-007: clicks on Undo swallowed fail', () => wantFail('C-007', swallow('[data-undo]')));
test('C-008: clicks on Keep swallowed fail', () => wantFail('C-008', swallow('[data-keep]')));
test('C-009: clicks on the Plan gate swallowed fail', () => wantFail('C-009', swallow('[data-k="h:hook:plan-gate"]')));
test('C-010: "what it failed on" emptied fails', () => wantFail('C-010', observe('function(){document.querySelectorAll(".evw").forEach(function(e){if(e.textContent)e.textContent=""})}')));
test('C-011: a busy loop in each animation frame with a pane open fails', () => wantFail('C-011', BUSY_FRAMES));
test('C-012: the wheel swallowed fails', () => wantFail('C-012', String.raw`(function(){["wheel","mousewheel"].forEach(function(t){window.addEventListener(t,function(e){e.stopImmediatePropagation();e.preventDefault()},{capture:true,passive:false})})})();`));
test('C-013: a busy loop in each animation frame with every session open fails', () => wantFail('C-013', BUSY_FRAMES));
test('C-014: a page error on the mouse release fails', () => wantFail('C-014', String.raw`(function(){["mouseup","pointerup"].forEach(function(t){window.addEventListener(t,function(){setTimeout(function(){var e=document.getElementById("err");if(e)e.textContent="broken on release"},0)})})})();`));
test('C-015: a 3000 px wide stage fails', () => wantFail('C-015', WIDE));
test('C-016: the Plan gate hidden while a pane is open fails', () => wantFail('C-016', css('body:has(#side .pane) .n[data-k="h:hook:plan-gate"]{opacity:0 !important}')));
test('C-017: "refused" taken out of the arrow labels fails', () => wantFail('C-017', observe(String.raw`function(){document.querySelectorAll("rect.al").forEach(function(r){var t=r.parentNode.querySelector("text");if(t&&/refus/i.test(t.textContent))t.textContent=t.textContent.replace(/refus\w*/ig,"held")})}`)));
test('C-018: the link lines of the picked file hidden fails', () => wantFail('C-018', css('#over path[marker-end]{opacity:0 !important}')));
test('C-019: Enter in the jump box swallowed fails', () => wantFail('C-019', keyOff('e.key==="Enter"&&e.target&&e.target.id==="jumpin"')));
// step 0.4 (folded): a session's node is .n[data-k="s:<session id>"]; its tag is on data-a (the selector of 24 Nov hid nothing)
test('C-021: BR1 at opacity 0 fails', () => wantFail('C-021', css('.n[data-a="s:BR1"]{opacity:0 !important}')));
test('C-022: the picture\'s text at 8 px fails', () => wantFail('C-022', css('#pic text{font-size:8px !important}')));
test('C-023: a 3000 px wide stage in the states walk fails', () => wantFail('C-023', WIDE));
test('C-025: ten extra arrows in the air fail', () => wantFail('C-025', String.raw`(function(){var NS="http://www.w3.org/2000/svg",gs=[],x=0;setInterval(function(){var a=document.getElementById("arrows");if(!a)return;if(!gs.length)for(var i=0;i<10;i++){var g=document.createElementNS(NS,"g"),r=document.createElementNS(NS,"rect");r.setAttribute("width","8");r.setAttribute("height","8");r.setAttribute("y",String(20*i));g.appendChild(r);gs.push(g)}x=(x+3)%400;gs.forEach(function(g){if(g.parentNode!==a)a.appendChild(g);g.firstChild.setAttribute("x",String(x))})},16)})();`));
test('C-026: half the flights dropped from schedule() fails', () => wantFail('C-026', onTool('var o=T.schedule;T.schedule=function(){var s=o.apply(this,arguments);return Object.assign({},s,{flights:s.flights.slice(Math.ceil(s.flights.length/2))})};')));
test('C-027: a 1500 px high stage on the live page fails', () => wantFail('C-027', TALL));
test('C-028: an extra line in #lines fails', () => wantFail('C-028', String.raw`(function(){var NS="http://www.w3.org/2000/svg";setInterval(function(){var l=document.getElementById("lines");if(l&&!l.querySelector("path[data-break]")){var p=document.createElementNS(NS,"path");p.setAttribute("d","M0,0 L80,80");p.setAttribute("stroke","#000");p.setAttribute("data-break","1");l.appendChild(p)}},20)})();`));
test('C-029: the nodes moved 3 px on every data event fails', () => wantFail('C-029', String.raw`(function(){var E=window.EventSource,n=0,st=null;function bump(){n+=3;if(!st){st=document.createElement("style");document.head.appendChild(st)}st.textContent=".n{translate:"+n+"px 0 !important}"}window.EventSource=class extends E{constructor(u,o){super(u,o);this.addEventListener("data",bump)}}})();`));
test('C-034: the day on the clock rewritten fails', () => wantFail('C-034', observe(String.raw`function(){var c=document.getElementById("clock");if(c&&/(Sun|Mon|Tue|Wed|Thu|Fri|Sat) \d/.test(c.textContent))c.textContent=c.textContent.replace(/(Sun|Mon|Tue|Wed|Thu|Fri|Sat) \d+ [A-Z][a-z]{2}/,"Day 0 Xxx")}`)));
test('C-041: a call shown on the page 400 ms late fails', () => wantFail('C-041', onTool('var o=T.state,seen={};T.state=function(){var s=o.apply(this,arguments),now=performance.now(),k=s.calls;if(seen[k]===undefined)seen[k]=now;var r=k;while(r>0&&seen[r]!==undefined&&now-seen[r]<400)r--;s.calls=r;delete s.lastCallAt;return s};')));
// step 0.4 (folded): the first data event passes (the page gets its data), every later one is dropped: the new helper is not shown
test('C-042: the data events after the first dropped fail', () => wantFail('C-042', String.raw`(function(){var E=window.EventSource,seen=0;window.EventSource=class extends E{addEventListener(t,f,o){if(t!=="data")return super.addEventListener(t,f,o);return super.addEventListener(t,function(e){if(seen++<1)return f.call(this,e)},o)}}})();`));
test('C-043: the page live 3 s late fails', () => wantFail('C-043', onTool('var o=T.state,t0=performance.now();T.state=function(){var s=o.apply(this,arguments);if(performance.now()-t0<3000)s.live=false;return s};')));
test('C-044: 300 MB more held by the page fails', () => wantFail('C-044', String.raw`(function(){var a=new Uint8Array(300*1048576);for(var i=0;i<a.length;i+=4096)a[i]=1;window.__held=a})();`));
test('C-062 (the build part): a table in the page fails', () => wantFail('C-062', String.raw`(function(){function add(){document.body.appendChild(document.createElement("table"))}if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",add);else add()})();`));
