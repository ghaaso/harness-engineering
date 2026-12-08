// The page checks of CHECKS.md 3.A, 3.B and the live ones of 3.C and 3.D, written by RCHK2. Each drives the page through
// drive.mjs (headless Edge, real mouse and key events, 1870 x 1050 unless said) and judges its floor. A check whose floor is
// "no worse than today" (baseline) reads ctx.baseline and fails with "no baseline" when it is missing; in a --baseline run
// it returns its measure instead (run.mjs writes them).
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE, sleep, cannot } from './lib.mjs';
import { replay, live, target, stopTarget, openEdge, until, untilLive, feed } from './drive.mjs';
import { fixtureOf } from './data.mjs';
import { ORACLE, verifyFixture } from './make-fixture.mjs';
import { sides, runsOf, framesFloor, timesFloor, memoryFloor, lineFloor } from './floors.mjs';

const W = (s) => s.level + '|' + (s.group && s.group.length ? [...s.group].sort().join('+') : s.open);
const median = (a) => { const b = [...a].sort((x, y) => x - y); return b.length ? (b.length % 2 ? b[(b.length - 1) / 2] : (b[b.length / 2 - 1] + b[b.length / 2]) / 2) : NaN; };
export function base(ctx, id) {
  if (ctx.baselineMode) return null;
  const v = ctx.baseline && ctx.baseline.values ? ctx.baseline.values[id] : undefined;
  if (v === undefined) cannot('no baseline: ' + id + ' has no value in ' + (ctx.baselineFile || 'checks/baseline.json') + " (run --baseline on today's tool first, CHECKS.md 2.6)");
  return v;
}
const res = (ctx, value, pass, measure) => (ctx.baselineMode ? { value: 'measured: ' + value, pass: true, measure } : { value, pass });
// effective opacity of an element (its own and its parents'), in the page
const OP = 'function op(e){var o=1;for(var x=e;x&&x.nodeType===1;x=x.parentNode){var s=getComputedStyle(x);if(s.display==="none"||s.visibility==="hidden")return 0;o*=+s.opacity}return o}';
const panesOf = (s) => s.panes || [];
const errs = [];
async function errCheck(d, label) { const e = await d.err(); if (e) errs.push(label + ': ' + e); return e; }

// ---- C-005 Clicks and keys
async function c005(ctx) {
  const d = await replay(ctx), out = [], bad = [], rec = {};
  const lv = async () => { const s = await d.state(); return { s, k: s.page + ' ' + W(s) + (s.sel ? ' sel ' + s.sel : '') + (s.playing ? ' playing' : '') }; };
  const ok = (n, cond, what) => { out.push(n + (cond ? ' ok' : ' WRONG ' + what)); if (!cond) bad.push(n); };
  await d.home();
  await d.clickAt('[data-a="s:BR2"]'); let x = await lv(); ok(1, W(x.s) === '2|BR2', x.k);
  await d.clickAt('[data-a="s:BR2"]'); x = await lv(); ok(2, W(x.s) === '3|BR2', x.k);
  await d.clickAt('[data-a="f:doc:briefs"]', { wait: 700 }); x = await lv(); ok(3, x.s.sel === 'doc:briefs', x.k); rec[3] = x.k;
  await d.clickAt('[data-k="p:doc:briefs"]', { twice: true, wait: 900 }); x = await lv(); ok(4, panesOf(x.s).length === 1 && !/^hook/i.test(panesOf(x.s)[0]), JSON.stringify(panesOf(x.s)));
  await d.key('Escape', 500); x = await lv(); ok(5, panesOf(x.s).length === 0, JSON.stringify(panesOf(x.s)));
  await d.key('Escape', 1000); x = await lv(); ok(6, x.s.level === 2, x.k); rec[6] = x.k;
  await d.set({ level: 1 }); await d.clickAt('[data-k="h:hook:tier-hook"]', { top: true, wait: 600 }); x = await lv(); ok(7, panesOf(x.s).length === 1 && /tier/i.test(panesOf(x.s)[0]), JSON.stringify(panesOf(x.s)));
  await d.set({ panes: 0 }, 300);
  await d.clickAt('#pages [data-p="history"]', { wait: 1300 }); x = await lv(); ok(8, x.s.page === 'history', x.k); rec[8] = x.k;
  await d.clickAt('[data-a^="t:"]', { wait: 150 }); x = await lv(); ok(9, x.s.page === 'history' && x.s.playing, x.k); rec[9] = x.k + ' from ' + x.s.clock;
  await d.clickAt('#pages [data-p="now"]', { wait: 1000 }); x = await lv(); ok(10, x.s.page === 'now' && x.s.clock === '03:29', x.k + ' at ' + x.s.clock);
  const e = await errCheck(d, 'C-005'); if (e) bad.push('page error');
  if (!ctx.baselineMode) {
    const b = base(ctx, 'C-005'), hm = (k) => { const m = / from (\d\d):(\d\d)$/.exec(k); return m ? +m[1] * 60 + +m[2] : null; };
    for (const n of [3, 6, 8]) if (rec[n] !== b[n]) bad.push(n + ' is "' + rec[n] + '", today "' + b[n] + '"');
    if (rec[9].split(' from ')[0] !== String(b[9]).split(' from ')[0] || Math.abs(hm(rec[9]) - hm(b[9])) > 2) bad.push('9 is "' + rec[9] + '", today "' + b[9] + '"');
  }
  return res(ctx, (10 - bad.filter((b) => typeof b === 'number').length) + ' of 10 as wanted' + (bad.length ? ' (' + bad.join('; ') + ')' : '') + (e ? ', page error ' + e : ''), bad.length === 0, rec);
}

// ---- C-006 and C-011 Frames
async function frames(d, start, moves, gap = 1800) {
  await d.set(start, 600); await d.js('window.__tool.perf(true)'); const t0 = await d.js('performance.now()');
  for (const mv of moves) { await sleep(gap); await d.set(mv, 0); }
  await sleep(gap); const p = await d.js('window.__tool.perf(true)'), t1 = await d.js('performance.now()');
  return { ...p, ms: Math.round(t1 - t0) };
}
// step 0.4 (r57-0083): at 1870 x 1050 the frames are judged against today's tool in the same run (framesSides, floors.mjs);
// the absolute floor left here is the one of 800 x 600: 0 frames over 34 ms
const frameFloor = (p) => p.frames > 0 && p.over34 === 0;   // second helper: a try that drew no frame measured nothing (it held with 0 frames)
const frameText = (l, p) => l + ' ' + p.frames + ' frames in ' + p.ms + ' ms, slowest ' + p.slowest + ', over 34 ms ' + p.over34;
// RCHK3: one dropped refresh on a busy machine fails today's tool too (slowest 33.4 ms, 539 frames where 539.4 are asked);
// a segment gets up to three tries and holds when one try meets the floor. Every try is in the value, so a build that
// stutters on each try still fails.
async function framesTries(d, start, moves) {
  const tries = []; for (let i = 0; i < 3; i++) { const p = await frames(d, start, moves); tries.push(p); if (frameFloor(p)) break; }
  const p = tries[tries.length - 1], busyNote = frameFloor(p) ? '' : ' [machine CPU load ' + cpuLoad() + '%: the floor is for a quiet machine]';
  return { ...p, note: busyNote + (tries.length > 1 ? ' (try ' + tries.length + ' of 3; before: ' + tries.slice(0, -1).map((t) => t.frames + ' frames in ' + t.ms + ' ms, ' + t.slowest + ' ms slowest, ' + t.over34 + ' over 34').join('; ') + ')' : '') };
}
export function cpuLoad() {
  const r = spawnSync('powershell', ['-NoProfile', '-Command', '(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average'], { encoding: 'utf8', timeout: 20e3, windowsHide: true });
  const n = Number(String(r.stdout || '').trim()); return Number.isFinite(n) ? n : '?';
}
// step 0.4 (r57-0083): one segment measured on both sides, today's tool first, runsOf(ctx, 3) tries each; setup(d) readies the
// page (it returns a reason when it cannot). The build holds when the median of its tries is no worse than the worst of today's.
export async function framesSides(ctx, label, measure, setup) {
  const { same, ref, cand } = sides(ctx), n = runsOf(ctx, 3), side = async (c, who) => {
    const d = await replay(c), why = setup ? await setup(d) : ''; if (why) return { why: who + ': ' + why };
    const t = []; for (let i = 0; i < n; i++) t.push(await measure(d)); return { t, e: await errCheck(d, label) };
  };
  const r = await side(ref, "today's tool"); if (r.why) { if (same) return { pass: false, text: r.why }; cannot(r.why); }
  const c = same ? r : await side(cand, 'the target'); if (c.why) return { pass: false, text: c.why };
  const blank = [...r.t, ...c.t].filter((p) => !(p.frames > 0)).length;   // second helper: 0 frames on both sides held "today against itself"
  if (blank) return { pass: false, text: label + ': ' + blank + ' tries drew no frame (today ' + r.t.map((p) => p.frames).join(', ') + '; target ' + c.t.map((p) => p.frames).join(', ') + '): the measure saw nothing' + (same ? " (today's tool against itself)" : '') };
  const f = framesFloor(c.t, r.t); return { ...f, text: label + ': ' + f.text + (same ? " (today's tool against itself)" : '') + (c.e ? '; page error ' + c.e : ''), pass: f.pass && !c.e };
}
const NOW_RUN = [{ page: 'now', t: '03:20', level: 0, paused: false, speed: 10, instant: true }, [{ level: 1 }, { level: 2, open: 'BR1' }, { level: 3 }, { level: 0 }]];
const HIST_RUN = [{ page: 'history', t: '10:30', level: 1, paused: false, speed: 60, instant: true }, [{ level: 0 }, { level: 1 }]];
async function c006(ctx) {
  const now = await framesSides(ctx, 'Now at 10x', (d) => frames(d, ...NOW_RUN)), hist = await framesSides(ctx, 'History at 60x', (d) => frames(d, ...HIST_RUN));
  // 800 x 600: the target alone, 0 frames over 34 ms (headless Edge makes no frame after a resize until asked, CHECKS.md C-006)
  const d = await replay(ctx); await d.size(800, 600);
  const p = await framesTries(d, { page: 'now', t: '03:20', level: 0, paused: false, speed: 10, instant: true }, [{ level: 1 }, { level: 2, open: 'BR1' }, { level: 0 }]);
  await d.size(1870, 1050); const e = await errCheck(d, 'C-006');
  return { value: now.text + '; ' + hist.text + '; ' + frameText('800 x 600', p) + p.note + (e ? '; page error ' + e : ''), pass: now.pass && hist.pass && frameFloor(p) && !e };
}
async function c011(ctx) {
  const setup = async (d) => { await d.set({ level: 1 }, 600); await d.set({ pane: 'doc:briefs' }, 1500); return panesOf(await d.state()).length ? '' : 'no pane opened (set pane doc:briefs)'; };
  const f = await framesSides(ctx, 'panel open, Now at 10x', (d) => frames(d, { t: '03:20', level: 0, paused: false, speed: 10, instant: true }, [{ level: 1 }, { level: 2, open: 'BR1' }, { level: 2, group: ['BR1', 'BR2', 'UX'] }, { level: 3, open: 'BR1' }, { level: 0 }]), setup);
  return { value: f.text, pass: f.pass };
}

// ---- C-007 Answer and stop in place
const COUNTS = '(function(){var c=document.getElementById("chips"),w=c.querySelector(".chip.wait"),k=/(\\d+) working/.exec(c.textContent);var t=document.getElementById("toast");return {waiting:w?w.textContent.replace(/^[^A-Za-z0-9]+/,"").split(/ waits? for/)[0].split(",").length:0,working:k?+k[1]:null,toast:t&&!t.hidden?t.textContent:"",undo:!!(t&&!t.hidden&&t.querySelector("[data-undo]"))}})()';
async function c007(ctx) {
  const d = await replay(ctx), bad = [];
  await d.set({ t: '03:29', level: 2, open: 'UX', paused: true, instant: true }, 900); const c0 = await d.js(COUNTS);
  await d.set({ answer: 'UX' }, 600); await d.clickAt('#sheet [data-q="Go on"]', { wait: 900 }); const c1 = await d.js(COUNTS);
  if (c1.waiting !== c0.waiting - 1) bad.push('a: waiting ' + c0.waiting + ' to ' + c1.waiting); if (!c1.toast.trim()) bad.push('d: no notice after the answer');
  await d.set({ level: 2, open: 'BR1' }, 900); const k0 = await d.js(COUNTS); await d.set({ stop: 'BR1' }, 500); await d.clickAt('#sheet [data-stop]', { wait: 900 }); const k1 = await d.js(COUNTS);
  if (k1.working !== k0.working - 1) bad.push('b: working ' + k0.working + ' to ' + k1.working); if (!k1.undo) bad.push('b: no Undo offered'); if (!k1.toast.trim()) bad.push('d: no notice after the stop');
  await d.clickAt('#toast [data-undo]', { wait: 800 }); const k2 = await d.js(COUNTS); if (k2.working !== k0.working) bad.push('c: working after Undo ' + k2.working + ', before ' + k0.working);
  const e = await errCheck(d, 'C-007');
  return { value: 'waiting ' + c0.waiting + ' to ' + c1.waiting + ', working ' + k0.working + ' to ' + k1.working + ' and back to ' + k2.working + (bad.length ? ' (' + bad.join('; ') + ')' : '') + (e ? ', page error ' + e : ''), pass: !bad.length && !e };
}

// ---- C-008 The side panel with files
const PANE = (q) => '(function(){var p=document.querySelectorAll("#side .pane");var e=p[p.length-1];if(!e)return null;' + q + '})()';
async function openFilePane(d, id, name, file) {
  // the build offers __tool.set({pane}) for its parts; a path with no part is added as one (today: window.TOOL_DATA), or set({panePath})
  if (file) await d.js('(function(){var D=window.TOOL_DATA;if(D&&D.partById&&!D.partById[' + JSON.stringify(id) + ']){var p={id:' + JSON.stringify(id) + ',name:' + JSON.stringify(name) + ',group:"Documents",file:' + JSON.stringify(file) + '};D.parts.push(p);D.partById[p.id]=p}})()');
  await d.set({ pane: id }, 300);
  if (file && !(await d.js(PANE('return e.textContent.indexOf(' + JSON.stringify(name) + ')>=0')))) await d.set({ panePath: file }, 300);
  await until(() => d.js(PANE('return !/Reading|Loading|…/.test(e.textContent)&&e.textContent.length>40')), 8000, 300);
}
async function c008(ctx) {
  const d = await replay(ctx), bad = [], notes = [];
  await d.set({ t: '03:29', level: 3, open: 'BR1', paused: true, instant: true }, 1200);
  const files = await d.js('Array.prototype.map.call(document.querySelectorAll(\'[data-a^="f:"]\'),function(e){return e.getAttribute("data-k")})');
  const others = files.filter((k) => k !== 'p:doc:briefs'); if (others.length < 4) return { value: 'only ' + others.length + ' other files in view 3 BR1', pass: false };
  await d.clickAt('[data-k="p:doc:briefs"]', { twice: true }); let s = await d.state(); if (!(panesOf(s).length === 1 && /brief/i.test(panesOf(s)[0]))) bad.push('a: ' + JSON.stringify(panesOf(s)));
  await d.clickAt('[data-k="' + others[0] + '"]'); s = await d.state(); if (!(panesOf(s).length === 1 && !/brief/i.test(panesOf(s)[0]))) bad.push('b: ' + JSON.stringify(panesOf(s)));
  await d.click('#side [data-keep]'); await d.clickAt('[data-k="' + others[2] + '"]'); await d.click('#side .pane:last-child [data-keep]'); await sleep(300);
  s = await d.state(); const kept = (x) => panesOf(x).filter((p) => /\(kept\)/.test(p)).length; if (!(panesOf(s).length === 2 && kept(s) === 2)) bad.push('c: ' + JSON.stringify(panesOf(s)));
  await d.clickAt('[data-k="' + others[3] + '"]'); s = await d.state(); if (!(panesOf(s).length === 3 && kept(s) === 2)) bad.push('c, a fourth: ' + JSON.stringify(panesOf(s)));
  // d: markdown, a script, a folder, the 13 MB links.json
  // RCHK3: d opens four fixed repository paths (not today's part list) and judges what the pane shows, not its classes:
  // a heading line of the markdown file shown without its "#" and bolder or larger than the text; numbers 1, 2, 3 down the
  // side of the script; the names of the folder; at least 300,000 bytes of links.json and a line saying it is cut.
  {
    const MD = 'docs/program/monitor/round9/migration/CHECKS.md', MJS = 'docs/program/monitor/round9/migration/checks/lib.mjs', DIR = 'docs/program/monitor/round9/migration/checks/', BIG = 'docs/program/monitor/round9/tool/data/links.json';
    const head = (fs.readFileSync(path.join(HERE, '..', 'CHECKS.md'), 'utf8').match(/^#{1,6}\s+(.+)$/m) || [])[1].trim();
    await d.set({ panes: 0 }, 300); await openFilePane(d, 'doc:check-md', 'CHECKS.md', MD);
    const hd = await d.js(PANE('var want=' + JSON.stringify(head) + ',bd=null,hit=null;e.querySelectorAll("*").forEach(function(x){var t=(x.textContent||"").trim();if(!hit&&t===want&&x.children.length===0)hit=x;if(!bd&&x.children.length===0&&t.length>40)bd=x});if(!hit)return {found:false};var s=getComputedStyle(hit),b=bd?getComputedStyle(bd):null;return {found:true,heavier:+s.fontWeight>=600||(b&&parseFloat(s.fontSize)>parseFloat(b.fontSize))}'));
    if (!hd || !hd.found || !hd.heavier) bad.push('d: markdown ' + MD + (hd && hd.found ? ': its heading is not shown as a heading' : ': its first heading "' + head + '" is not shown without "#"'));
    await d.set({ panes: 0 }, 300); await openFilePane(d, 'doc:check-mjs', 'lib.mjs', MJS);
    if (!(await d.js(PANE('var ok=false;e.querySelectorAll("*").forEach(function(x){if(/^\\s*1\\s*\\n\\s*2\\s*\\n\\s*3\\s*\\n/.test(x.innerText||""))ok=true});return ok')))) bad.push('d: ' + MJS + ' shows no line numbers');
    await d.set({ panes: 0 }, 300); await openFilePane(d, 'doc:check-dir', 'checks/', DIR);
    const names = fs.readdirSync(HERE).filter((n) => /\.mjs$/.test(n)).slice(0, 3);
    if (!(await d.js(PANE('var t=e.innerText||"";return ' + JSON.stringify(names) + '.every(function(n){return t.indexOf(n)>=0})')))) bad.push('d: folder ' + DIR + ' lists no names (wanted ' + names.join(', ') + ')');
    await d.set({ panes: 0 }, 300); await openFilePane(d, 'doc:check-links-json', 'links.json', BIG);
    const big = await d.js(PANE('var n=0;e.querySelectorAll("*").forEach(function(x){if(x.children.length===0){var b=new TextEncoder().encode(x.textContent||"").length;if(b>n)n=b}});return {n:n,cut:/first|cut|shown|of [\\d,.]+ ?[KM]B/i.test(e.innerText||"")}'));
    notes.push('links.json ' + (big ? big.n : 0) + ' bytes shown'); if (!big || big.n < 300000 || !big.cut) bad.push('d: links.json shows ' + (big ? big.n : 0) + ' bytes' + (big && !big.cut ? ', no line saying it is cut' : ''));
  }
  // e: keep panes until the next would not fit
  await d.set({ panes: 0 }, 300); let fit = 0;
  for (let i = 0; i < Math.min(8, others.length); i++) {
    await d.clickAt('[data-k="' + others[i] + '"]', { twice: i === 0, wait: 900 }); await d.click('#side .pane:last-child [data-keep]'); await sleep(250);
    const n = await d.js('(function(){var n=0;document.querySelectorAll("#side .pane").forEach(function(p){var b=p.getBoundingClientRect();if(b.width>40&&b.left>=-1&&b.right<=innerWidth+1)n++});return n})()');
    if (n <= fit) break; fit = n;
  }
  if (fit < 4) bad.push('e: ' + fit + ' panes fit');
  await d.set({ panes: 0 }, 300); const e = await errCheck(d, 'C-008');
  return { value: (bad.length ? bad.join('; ') : 'a to d as stated') + '; ' + fit + ' panes fit; ' + notes.join(', ') + (e ? '; page error ' + e : ''), pass: !bad.length && !e };
}

// ---- C-009 The side panel with a hook
async function c009(ctx) {
  const d = await replay(ctx), got = [];
  await d.set({ panes: 0, level: 1 }, 1000);
  await d.clickAt('[data-k="h:hook:tier-hook"]', { top: true }); let s = await d.state(); got.push(JSON.stringify(panesOf(s))); const a = panesOf(s).length === 1 && /tier/i.test(panesOf(s)[0]);
  await d.clickAt('[data-k="h:hook:plan-gate"]', { top: true }); s = await d.state(); got.push(JSON.stringify(panesOf(s))); const b = panesOf(s).length === 1 && /plan/i.test(panesOf(s)[0]);
  await d.set({ panes: 0 }, 300); const e = await errCheck(d, 'C-009');
  return { value: 'Tier hook ' + got[0] + ', Plan gate ' + got[1] + (e ? '; page error ' + e : ''), pass: a && b && !e };
}

// ---- C-010 A failure tag opens what failed
const EVW = PANE('var w=e.querySelectorAll(".evw");var t=Array.prototype.map.call(w,function(x){return x.textContent.trim()});return {n:w.length,empty:t.filter(function(x){return !x}).length,text:e.innerText.slice(0,600),words:t.join(" | ").slice(0,200)}');
async function c010(ctx) {
  const d = await replay(ctx), bad = [], seen = [];
  const look = async (label, tag) => {
    await until(async () => { const x = await d.js(EVW); return x && !/Reading its words/.test(x.text); }, 6000, 300);
    const x = await d.js(EVW), s = await d.state();
    if (!x || panesOf(s).length < 1) { bad.push(label + ': no pane'); return; }
    if (!x.n || x.empty) bad.push(label + ': "what it failed on" empty'); if (!/\d\d:\d\d/.test(x.text)) bad.push(label + ': no time named'); if (tag && x.text.indexOf(tag) < 0) bad.push(label + ': session ' + tag + ' not named');
    seen.push(label + ': ' + x.words.slice(0, 70));
  };
  await d.home(); if (!(await d.clickAt('[data-ev^="failed|UX|"]', { wait: 900 }))) bad.push('no failure tag for UX'); else await look('UX failure tag', 'UX');
  await d.set({ panes: 0 }, 300); if (!(await d.clickAt('#chips [data-evs]', { wait: 900 }))) bad.push('no red chip'); else await look('red chip');
  await d.set({ panes: 0, level: 1 }, 1000); const rt = await d.js('(function(){var e=document.querySelector(\'[data-ev^="refused|"]\');return e?e.getAttribute("data-ev").split("|")[1]:null})()');
  if (!rt || !(await d.clickAt('[data-ev^="refused|"]', { wait: 800 }))) bad.push('no refused tag in view 1'); else await look('refused tag', rt);
  await d.set({ panes: 0 }, 300); const e = await errCheck(d, 'C-010');
  return { value: (bad.length ? bad.join('; ') : 'each opens a pane with its words') + ' | ' + seen.join(' | ') + (e ? '; page error ' + e : ''), pass: !bad.length && !e };
}

// ---- C-012 The wheel goes where the cursor is
async function where(d) { const q = {}; for (const t of ['BR1', 'BR2', 'HAP', 'UX']) q[t] = await d.rect('[data-a="s:' + t + '"]'); q.sg = await d.rect('#stage'); return q; }
async function c012(ctx) {
  // Rewritten 2026-12-08 (CHECKS.md 3.J, r58-1012; ts-S7). (a) and the between-two rule (R-012) with a session's page open
  // (BR1); (b) to (d) on Now: the wheel changes Now's layer (in: one fewer; at 1 of N a reason) and never opens Hooks or two
  // sessions. The layer is read from the page's state (`view.layer`: {at, of}).
  const d = await replay(ctx), bad = [], got = [];
  const layerOf = (s) => { const l = s && (s.layer || (s.view && s.view.layer)); return l && l.at > 0 && l.of > 0 ? l : null; };
  const chk = async (label, wantW, extra) => { const s = await d.state(); got.push(label + ' ' + W(s)); if (W(s) !== wantW || (extra && !(await extra(s)))) bad.push(label + ': ' + W(s) + ' (wanted ' + wantW + ')'); };
  const open = async () => { await d.home(); await d.set({ level: 2, open: 'BR1' }, 1100); return where(d); };
  let q = await open();
  if (!q.BR2 || !q.HAP || !q.UX) return { value: 'BR2, HAP or UX not on the picture at 03:29 with BR1 open', pass: false };
  const near = [q.BR2[2] + 16, (q.BR2[1] + q.BR2[3]) / 2];
  await d.wheel(near); await chk('a', '2|BR2');
  q = await open(); const between2 = [(q.HAP[2] + q.UX[0]) / 2, (q.HAP[1] + q.HAP[3]) / 2];
  await d.wheel(between2); await chk('d0', '2|HAP+UX', (s) => s.rel && (Array.isArray(s.rel) ? s.rel.length : String(s.rel).length));
  await d.home(); q = await where(d); const sg = q.sg, farR = [sg[2] - 40, sg[1] + 90], far = [sg[0] + 170, sg[3] - 40];
  const fewer = (from) => (s) => { const l = layerOf(s); return !!l && !!from && l.at === Math.max(1, from.at - 1); };
  let from = layerOf(await d.state()); await d.wheel(farR); await chk('b', '0|', fewer(from));
  await d.home(); const hu = q.HAP && q.UX ? [(q.HAP[2] + q.UX[0]) / 2, (q.HAP[1] + q.HAP[3]) / 2] : farR;
  from = layerOf(await d.state()); await d.wheel(hu); await chk('c', '0|', fewer(from));
  await d.home(); from = layerOf(await d.state()); await d.wheel(far); await chk('d1', '0|', fewer(from));
  for (let k = 0; k < 8 && (layerOf(await d.state()) || { at: 1 }).at > 1; k++) await d.wheel(far);
  await d.wheel(far, 400); await chk('d2', '0|', async () => !!(await d.js('(function(){var t=document.getElementById("toast");return !t.hidden&&/layer/i.test(t.textContent)})()')));
  const e = await errCheck(d, 'C-012');
  return { value: (bad.length ? bad.join('; ') : 'a to d as stated') + ' (' + got.join(', ') + ')' + (e ? '; page error ' + e : ''), pass: !bad.length && !e };
}

// ---- C-013 The dragged box
// fp-B4 (FIRST-PAGE-ORCH.md (b) 6; R-013 as approved): a press on a box now moves the box, so the range box starts on empty
// space. A start on a box (or a control) is moved up and left in 4 px steps, which only widens the box, until the point is
// empty; after 12 steps the box is not drawn and its label says why (the part fails with it).
const ON_BOX = (p) => '(function(){var e=document.elementFromPoint(' + Math.round(p[0]) + ',' + Math.round(p[1]) + ');return !!(e&&e.closest(\'#stage [data-a], #stage .n[data-k], button, [role="button"]\'))})()';
export async function emptyStart(d, p) {
  const q = [p[0], p[1]];
  for (let i = 0; i <= 12; i++) { if (!(await d.js(ON_BOX(q)))) return q; q[0] -= 4; q[1] -= 4; }
  return null;
}
async function drag(d, p00, p1, hold = 400) {
  const p0 = await emptyStart(d, p00);
  if (!p0) return { label: 'no empty space to start the box near ' + p00.map(Math.round).join(','), release: async () => {} };
  await d.mouse('mouseMoved', p0[0], p0[1]); await d.mouse('mousePressed', p0[0], p0[1], { button: 'left', clickCount: 1 });
  for (let i = 1; i <= 6; i++) await d.mouse('mouseMoved', p0[0] + (p1[0] - p0[0]) * i / 6, p0[1] + (p1[1] - p0[1]) * i / 6, { button: 'left', buttons: 1 });
  await sleep(hold); const label = await d.js('(function(){var e=document.querySelector("#box span");return e?e.textContent:""})()');
  return { label, release: async (w = 1300) => { await d.mouse('mouseReleased', p1[0], p1[1], { button: 'left', clickCount: 1 }); await sleep(w); } };
}
async function c013(ctx) {
  const d = await replay(ctx), bad = [], got = [];
  await d.home(); let q = await where(d); const b1 = q.BR1, b2 = q.BR2, ux = q.UX, sg = q.sg;
  // step 0.4 (folded): a page without these boxes failed with a TypeError (break-it run of 24 Nov); now a failure with its reason
  const gone = ['BR1', 'BR2', 'UX'].filter((t) => !q[t]).concat(sg ? [] : ['#stage']); if (gone.length) return { value: 'a: not on the picture at 03:29: ' + gone.join(', '), pass: false };
  // a, b
  let g = await drag(d, [b1[0] - 24, b1[1] - 22], [ux[2] - 60, b2[3] + 18]); got.push('a "' + g.label + '"');
  const four = ['BR1', 'BR2', 'HAP', 'UX']; if (!(/4 sessions/.test(g.label) && four.every((t) => g.label.includes(t)))) bad.push('a: label "' + g.label + '"');
  await g.release(); let s = await d.state(); if (!(s.level === 2 && [...(s.group || [])].sort().join('+') === four.join('+') && s.rel && String(s.rel).length)) bad.push('b: ' + W(s) + ' rel ' + JSON.stringify(s.rel));
  const pk = await d.js('(function(){var e=document.querySelector(\'[data-k^="p:doc"],[data-k^="p:script"]\');return e?e.getAttribute("data-k"):""})()');
  if (!pk) bad.push('b: no doc or script part on show'); else { await d.clickAt('[data-k="' + pk + '"]'); s = await d.state(); if (panesOf(s).length !== 1) bad.push('b: a click on ' + pk + ' gave ' + panesOf(s).length + ' panes'); }
  // c
  await d.home(); g = await drag(d, [sg[0] + 30, sg[3] - 120], [sg[0] + 200, sg[3] - 30]); got.push('c "' + g.label + '"'); if (!/no session|none/i.test(g.label)) bad.push('c: label "' + g.label + '"');
  await g.release(600); s = await d.state(); if (W(s) !== '0|') bad.push('c: after release ' + W(s));
  // d: view 1, a box over two hooks side by side and nothing else
  await d.home(); await d.set({ level: 1 }, 1200);
  const pair = await d.js('(function(){function r(e){var b=e.getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]}var h=Array.prototype.map.call(document.querySelectorAll(\'.n[data-k^="h:"] .hit\'),function(e){return {k:e.closest(".n").getAttribute("data-k"),r:r(e)}}).filter(function(x){return x.r[2]-x.r[0]>4&&x.r[1]>0&&x.r[3]<innerHeight});h.sort(function(a,b){return a.r[1]-b.r[1]||a.r[0]-b.r[0]});' +
    'var all=Array.prototype.map.call(document.querySelectorAll(\'.n[data-k] .hit\'),function(e){return {k:e.closest(".n").getAttribute("data-k"),r:r(e)}});for(var i=0;i+1<h.length;i++){var a=h[i],b=h[i+1];if(Math.abs(a.r[1]-b.r[1])>2)continue;var box=[Math.min(a.r[0],b.r[0])-3,Math.min(a.r[1],b.r[1])-3,Math.max(a.r[2],b.r[2])+3,Math.max(a.r[3],b.r[3])+3];' +
    'var clash=all.some(function(x){return x.k!==a.k&&x.k!==b.k&&x.r[0]<box[2]&&x.r[2]>box[0]&&x.r[1]<box[3]&&x.r[3]>box[1]});if(!clash)return {a:a.k,b:b.k,box:box}}return null})()');
  if (!pair) bad.push('d: no two hooks side by side with nothing else between');
  else {
    g = await drag(d, [pair.box[0], pair.box[1]], [pair.box[2], pair.box[3]]); got.push('d "' + g.label + '"'); await g.release(); s = await d.state();
    const tags = (/sessions?: ([^·]*?)(?: and \d+ more)?$/.exec(g.label) || [0, ''])[1].split(',').map((x) => x.trim()).filter(Boolean), have = s.level === 2 ? (s.group && s.group.length ? s.group : [s.open]) : [];
    const m = await d.js('window.__tool.state().m'), marked = await d.js('(function(){var D=window.TOOL_DATA;if(!D)return null;var hs=' + JSON.stringify([pair.a.slice(2), pair.b.slice(2)]) + ',o={};D.events.forEach(function(e){if(hs.indexOf(e.part)>=0&&e.t<=' + (Number(m) + 1) + '&&D.sessionById[e.session])o[D.sessionById[e.session].tag]=1});return Object.keys(o)})()');
    if (!tags.length) { if (!/no session/i.test(g.label)) bad.push('d: label "' + g.label + '"'); }
    else if ([...have].sort().join('+') !== [...tags].sort().join('+')) bad.push('d: the box named ' + tags.join('+') + ', the view opened ' + have.join('+'));
    else if (marked && tags.some((t) => !marked.includes(t))) bad.push('d: ' + tags.filter((t) => !marked.includes(t)).join(',') + ' has no call on ' + pair.a + ' or ' + pair.b);
  }
  // e: a box over every session at the busiest minute
  const busy = await d.js('(function(){var D=window.TOOL_DATA;if(!D)return null;var per={},best=0,bm=0;D.events.forEach(function(e){if(!D.sessionById[e.session]||e.t<D.replayStart)return;var k=Math.floor(e.t);(per[k]=per[k]||{})[e.session]=1});Object.keys(per).forEach(function(k){var n=Object.keys(per[k]).length;if(n>best){best=n;bm=+k}});return bm})()');
  await d.home(); if (busy !== null) await d.set({ m: busy + 0.5, paused: true, instant: true }, 1200);
  const all = await d.js('(function(){var a=[];document.querySelectorAll(\'[data-a^="s:"]\').forEach(function(e){var b=e.getBoundingClientRect();if(b.width>2&&b.top>=0&&b.bottom<=innerHeight)a.push({t:e.getAttribute("data-a").slice(2),r:[b.left,b.top,b.right,b.bottom]})});return a})()');
  let e = '';
  if (all.length) {
    const bx = [Math.max(2, Math.min(...all.map((x) => x.r[0])) - 6), Math.max(2, Math.min(...all.map((x) => x.r[1])) - 6), Math.min(...[sg[2] - 4, Math.max(...all.map((x) => x.r[2])) + 6]), Math.max(...all.map((x) => x.r[3])) + 6];
    g = await drag(d, [bx[0], bx[1]], [bx[2], bx[3]]); await g.release(); s = await d.state();
    const want = [...new Set(all.map((x) => x.t))].sort().join('+'), have = (s.group && s.group.length ? [...s.group] : [s.open]).sort().join('+'); got.push('e ' + all.length + ' sessions');
    if (want !== have) bad.push('e: ' + have + ' opened, on show ' + want);
    // l2-fin-live-driver: the page errors of a to e are read here, on this page; framesSides below opens each side afresh (the
    // build's window is restarted), so d is closed after it and its own page errors are in fe (1 Dec: "no answer to
    // Runtime.evaluate" was this read on the closed window)
    e = await errCheck(d, 'C-013');
    // RCHK3: paused, the page draws no frame; the floor is for a picture that moves, so the replay plays at 10x with every
    // session open, 5 s a try. Step 0.4 (r57-0083): judged against today's tool in the same run (framesSides): on each side the
    // page is opened afresh at the busiest minute with every session on show open
    const fe = await framesSides(ctx, 'every session open at 10x', play5, allOpen); got.push('e ' + fe.text);
    if (!fe.pass) bad.push('e: ' + fe.text + ' [machine CPU load ' + cpuLoad() + '%]');
  } else { bad.push('e: no session on show at the busiest minute'); e = await errCheck(d, 'C-013'); }
  return { value: (bad.length ? bad.join('; ') : 'a to e as stated') + ' (' + got.join(', ') + ')' + (e ? '; page error ' + e : ''), pass: !bad.length && !e };
}

const BUSY = '(function(){var D=window.TOOL_DATA;if(!D)return null;var per={},best=0,bm=0;D.events.forEach(function(e){if(!D.sessionById[e.session]||e.t<D.replayStart)return;var k=Math.floor(e.t);(per[k]=per[k]||{})[e.session]=1});Object.keys(per).forEach(function(k){var n=Object.keys(per[k]).length;if(n>best){best=n;bm=+k}});return bm})()';
async function allOpen(d) {
  const bm = await d.js(BUSY); if (bm === null) return 'the page gives no data (window.TOOL_DATA)';
  await d.set({ m: bm + 0.5, paused: true, instant: true }, 1200);
  const tags = await d.js('(function(){var a={};document.querySelectorAll(\'[data-a^="s:"]\').forEach(function(e){var b=e.getBoundingClientRect();if(b.width>2&&b.top>=0&&b.bottom<=innerHeight)a[e.getAttribute("data-a").slice(2)]=1});return Object.keys(a)})()');
  if (!tags.length) return 'no session on show at the busiest minute';
  await d.set({ level: 2, group: tags, paused: true, instant: true }, 1200); return '';
}
async function play5(d) { await d.set({ paused: false, speed: 10 }, 0); await d.js('window.__tool.perf(true)'); const t0 = await d.js('performance.now()'); await sleep(5000); const p = await d.js('window.__tool.perf(true)'); p.ms = Math.round((await d.js('performance.now()')) - t0); await d.set({ paused: true }, 300); return p; }

// ---- C-014 A box in History (record only until F-04)
async function c014(ctx) {
  const d = await replay(ctx); await d.home(); await d.set({ page: 'history', level: 0, instant: true }, 1300);
  const pills = await d.js('(function(){var a=[];document.querySelectorAll(\'[data-a^="s:"]\').forEach(function(e){var b=e.getBoundingClientRect();a.push([b.left,b.top,b.right,b.bottom])});a.sort(function(x,y){return x[1]-y[1]});return a.slice(3,8)})()');
  if (!pills.length) return { value: 'no session row in History', pass: false };
  const x0 = Math.min(...pills.map((p) => p[0])); const g = await drag(d, [x0 - 10, pills[0][1] - 4], [x0 + 70, pills[pills.length - 1][3] + 2], 300); await g.release(); const s = await d.state();
  const e = await errCheck(d, 'C-014'); return { value: 'box "' + g.label + '" gave ' + s.page + ' ' + W(s) + (e ? '; page error ' + e : ''), pass: !e };
}

// ---- C-015 and C-016 The pane's size; beside the panel
const PROBE = '(function(){' + OP + 'var s=document.getElementById("stage"),h=[];document.querySelectorAll(\'.n[data-k^="h:"]\').forEach(function(e){if(op(e)>0.05&&e.getBoundingClientRect().width>0)h.push(e.getAttribute("data-k"))});return {sw:s.scrollWidth,cw:s.clientWidth,hooks:h,scale:window.__tool.state().scale}})()';
// fp-B4 (R-009 as approved): sideways scroll is the stage's or the whole page's, whichever is more; the Tier hook by either key
const SIDEWAYS = '(function(){var s=document.getElementById("stage"),de=document.documentElement;return Math.max(0,s.scrollWidth-s.clientWidth,de.scrollWidth-de.clientWidth)})()';
const TIER = '[data-k="h:hook:tier-hook"], [data-a="h:hook:tier-hook"]';
async function probe(d) { const p = await d.js(PROBE), x = await d.js(SIDEWAYS); p.sw = Math.max(p.sw, p.cw + x); return p; }
// fp-B4 (R-009 as approved: "at 800 x 600 and at 600 px wide"): the same run at 800 x 600 and at 600 x 800
async function c015(ctx) {
  const d = await replay(ctx), rows = [], bad = [];
  for (const [w, h] of [[800, 600], [600, 800]]) {
  await d.size(w, h); await d.home();
  const look = async (label0) => { const label = label0 + ' at ' + w; await d.paint(); await sleep(200); await d.paint(); const p = await probe(d), e = await d.err(); rows.push(label + ' ' + (Math.round(p.scale * 1000) / 1000) + (p.sw > p.cw + 1 ? ' scrolls ' + (p.sw - p.cw) + ' px' : '')); if (!(p.scale >= 0.95) || p.sw > p.cw + 1 || e) bad.push(label + (e ? ' page error ' + e : '')); };
  for (const [l, st] of [['view 0', { level: 0 }], ['view 1', { level: 1 }], ['view 2 BR1', { level: 2, open: 'BR1' }], ['view 3 BR1', { level: 3, open: 'BR1' }], ['History', { page: 'history', level: 0, instant: true }]]) { await d.set(st, 1100); await look(l); }
  await d.set({ page: 'now', level: 2, open: 'UX', t: '03:29', paused: true, instant: true }, 900); await d.set({ answer: 'UX' }, 600); await look('the answer sheet'); await d.key('Escape', 400);
  await d.home(); await d.set({ level: 1 }, 900); if (await d.clickAt(TIER, { top: true })) await look('view 1, Tier hook pane'); else bad.push('view 1 at ' + w + ': no Tier hook to open');
  await d.set({ panes: 0 }, 300);
  }
  await d.size(1870, 1050);
  return { value: 'scale ' + rows.join(', ') + (bad.length ? ' | below the floor: ' + bad.join('; ') : ''), pass: !bad.length };
}
// fp-B4 (R-009 as approved: "at 1870 x 1050 and 800 x 600, panel closed and open"): beside the panel at both sizes
async function c016(ctx) {
  const d = await replay(ctx), out = []; let ok = true;
  try {
    for (const [w, h] of [[1870, 1050], [800, 600]]) {
      await d.size(w, h); await d.home(); await d.set({ level: 1 }, 1100); await d.paint();
      const p0 = await probe(d); await d.clickAt(TIER, { top: true }); await d.paint(); await sleep(200); const p1 = await probe(d), s = await d.state();
      const lost = p0.hooks.filter((x) => !p1.hooks.includes(x)), e = await errCheck(d, 'C-016'); await d.set({ panes: 0 }, 300);
      out.push(w + ' x ' + h + ': pane ' + panesOf(s).length + ', scale ' + p1.scale + ', sideways ' + Math.max(0, p1.sw - p1.cw) + ' px, ' + p1.hooks.length + ' of ' + p0.hooks.length + ' hooks on show' + (lost.length ? ' (lost ' + lost.join(', ') + ')' : '') + (e ? '; page error ' + e : ''));
      ok = ok && panesOf(s).length >= 1 && p1.scale >= 0.95 && p1.sw <= p1.cw + 1 && p0.hooks.length > 0 && !lost.length && !e;
    }
  } finally { await d.size(1870, 1050); }
  return { value: out.join('; '), pass: ok };
}

// ---- C-017 The views and the arrow
const LABELS = '(function(){var a=[];document.querySelectorAll("rect.al").forEach(function(e){if(+(e.parentNode.style.opacity||1)>0.05){var t=e.parentNode.querySelector("text");a.push(t?t.textContent:"")}});return a})()';
async function c017(ctx) {
  const d = await replay(ctx), rec = {}, bad = [];
  const keep = async (k, shot) => { const s = await d.state(); rec[k] = { level: s.level, open: s.open, page: s.page, rails: s.rails === undefined ? null : s.rails }; if (shot) await d.shot(path.join(HERE, 'shots', String(ctx.level || 'x'), shot + '.png')); };
  await d.home(); await keep('v0', 'level0-all-sessions'); await d.set({ level: 1 }); await keep('v1', 'level1-hooks'); await d.set({ level: 2, open: 'BR1' }); await keep('v2', 'level2-one-session'); await d.set({ level: 3 }); await keep('v3', 'level3-files');
  await d.set({ sel: 'doc:briefs' }); await keep('v3sel', 'level3-file-links');
  const f = await d.js('(function(){var s=window.__tool.schedule().flights.filter(function(f){return f.tag==="BR2"&&f.part==="hook:tier-hook"&&f.result==="refused"})[0];return s&&{t:s.t}})()');
  let lab = []; if (!f) bad.push('no flight of BR2 refused by the Tier hook');
  else { await d.set({ m: f.t + 0.1, level: 1, paused: true, speed: 10, instant: true }); await d.frames(); lab = await d.js(LABELS); await keep('arrow', 'arrow-3-result'); if (!lab.some((t) => /BR2/.test(t) && /refus/i.test(t))) bad.push('at the flight + 0.1 no label names BR2 and refused (' + lab.join(' | ').slice(0, 120) + ')'); }
  await d.set({ page: 'history', level: 0, instant: true }, 1200); await keep('h0', 'history-day'); await d.set({ level: 1 }); await keep('h1', 'history-day-hooks');
  await d.set({ t: '13:03', level: 1, paused: true, instant: true }); await keep('h1303', 'history-1303-hooks'); await d.set({ level: 2, open: 'BR4' }); await keep('h1303b', 'history-1303-one-session');
  const e = await errCheck(d, 'C-017'); if (e) bad.push('page error ' + e);
  if (!ctx.baselineMode) { const b = base(ctx, 'C-017'); for (const k of Object.keys(b)) if (JSON.stringify(rec[k]) !== JSON.stringify(b[k])) bad.push(k + ' is ' + JSON.stringify(rec[k]).slice(0, 120) + ', today ' + JSON.stringify(b[k]).slice(0, 120)); }
  return res(ctx, Object.keys(rec).length + ' states' + (bad.length ? ' (' + bad.join('; ') + ')' : ', each as today; the label names BR2 and refused'), !bad.length, rec);
}

// ---- C-018 One file's links
const GEO = '(function(){' + OP + 'function r(e){var b=e.getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]}var files=[];document.querySelectorAll(\'.n[data-k^="p:"]\').forEach(function(n){var h=n.querySelector(".hit");if(h&&op(n)>0.05)files.push({k:n.getAttribute("data-k"),r:r(h)})});' +
  // RCHK3: the link lines of the picked file only (today: the overlay group "over"; a build marks them data-link, or lists them
  // in __tool.boxes().lines with kind "link"); "#pic path[marker-end]" also took the 5 lines of group "ll" (9 drawn, 4 said)
  'var lines=[];if(window.__tool.boxes){(window.__tool.boxes().lines||[]).forEach(function(l){if(l.kind==="link")lines.push(l.points)})}else document.querySelectorAll("#over path[marker-end], #pic path[data-link], #pic [data-link] path").forEach(function(p){if(p.closest("#arrows")||op(p)<0.05)return;var L=p.getTotalLength(),m=p.getScreenCTM(),pts=[],n=Math.max(8,Math.ceil(L/6));for(var i=0;i<=n;i++){var q=p.getPointAtLength(L*i/n);pts.push([m.a*q.x+m.c*q.y+m.e,m.b*q.x+m.d*q.y+m.f])}lines.push(pts)});return {files:files,lines:lines,info:window.__tool.state().links,sel:window.__tool.state().sel}})()';
export function crossings(g) {
  const inside = (p, r, pad) => p[0] > r[0] - pad && p[0] < r[2] + pad && p[1] > r[1] - pad && p[1] < r[3] + pad;
  const segHitsBox = (a, b, r) => { for (let i = 0; i <= 10; i++) { const p = [a[0] + (b[0] - a[0]) * i / 10, a[1] + (b[1] - a[1]) * i / 10]; if (inside(p, r, -0.5)) return true; } return false; };
  const cross = (a, b, c, e) => { const o = (p, q, s) => (q[0] - p[0]) * (s[1] - p[1]) - (q[1] - p[1]) * (s[0] - p[0]); const d1 = o(c, e, a), d2 = o(c, e, b), d3 = o(a, b, c), d4 = o(a, b, e); return ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)); };
  const out = { box: [], line: 0 };
  g.lines.forEach((pts, li) => {
    const ends = g.files.filter((f) => inside(pts[0], f.r, 14) || inside(pts[pts.length - 1], f.r, 14)).map((f) => f.k);
    for (const f of g.files) { if (ends.includes(f.k)) continue; for (let i = 0; i + 1 < pts.length; i++) if (segHitsBox(pts[i], pts[i + 1], f.r)) { out.box.push(li + ' over ' + f.k); break; } }
    g.lines.forEach((q, lj) => {
      if (lj <= li) return; const near = (p) => Math.hypot(p[0] - pts[0][0], p[1] - pts[0][1]) < 14 || Math.hypot(p[0] - pts[pts.length - 1][0], p[1] - pts[pts.length - 1][1]) < 14;
      let hit = false; for (let i = 0; i + 1 < pts.length && !hit; i++) for (let j = 0; j + 1 < q.length && !hit; j++) if (cross(pts[i], pts[i + 1], q[j], q[j + 1]) && !near(pts[i]) && !near(q[j])) hit = true;
      if (hit) out.line++;
    });
  });
  return out;
}
async function c018(ctx) {
  const d = await replay(ctx), bad = [];
  await d.set({ t: '03:29', level: 3, open: 'BR1', paused: true, instant: true }, 900); await d.set({ sel: 'doc:briefs' }, 1300); await d.frames();
  const g0 = await d.js(GEO), i0 = g0.info || {};
  if (!g0.info) return { value: 'state().links gives no counts for the picked file', pass: false };
  const folded = i0.folded || 0, c = crossings(g0), n0 = g0.files.length;
  await d.click('[data-a="unfold"]'); await sleep(1100); await d.frames(); const g1 = await d.js(GEO), i1 = g1.info || {};
  const linked1 = (i1.lines || 0) + (i1.marked || 0) + (i1.folded || 0), linked0 = (i0.lines || 0) + (i0.marked || 0) + folded;
  if (linked0 !== linked1) bad.push('lines + outlined + folded = ' + linked0 + ' folded, ' + linked1 + ' unfolded');
  if (g0.lines.length !== (i0.lines || 0)) bad.push(g0.lines.length + ' link lines drawn, the view says ' + i0.lines);
  if (folded && g1.files.length < n0 + folded) bad.push('unfold shows ' + (g1.files.length - n0) + ' more files, ' + folded + ' were folded');
  if (c.box.length) bad.push('a line crosses a file box (' + c.box.slice(0, 3).join(', ') + ')'); if (c.line) bad.push(c.line + ' link lines cross another');
  await d.click('[data-a="unfold"]'); await sleep(1100); const g2 = await d.js(GEO); if (folded && g2.files.length !== n0) bad.push('fold again shows ' + g2.files.length + ' files, before ' + n0);
  const other = g2.files.map((f) => f.k).find((k) => k !== 'p:doc:briefs');
  if (other) { await d.click('[data-a="f:' + other.slice(2) + '"]'); await sleep(900); const s = await d.state(); if (s.sel !== other.slice(2)) bad.push('a click on ' + other + ' picked ' + s.sel); }
  const e = await errCheck(d, 'C-018');
  if (!ctx.baselineMode && ctx.baseline && ctx.baseline.values && ctx.baseline.values['C-018'] && linked0 < ctx.baseline.values['C-018'].linked) bad.push(linked0 + ' linked files, today ' + ctx.baseline.values['C-018'].linked);
  const v = (i0.lines || 0) + ' + ' + (i0.marked || 0) + ' + ' + folded + ' = ' + linked0 + ' linked; ' + c.box.length + ' lines over a file, ' + c.line + ' crossings';
  return ctx.baselineMode ? res(ctx, v, true, { linked: linked0 }) : { value: v + (bad.length ? ' (' + bad.join('; ') + ')' : '') + (e ? '; page error ' + e : ''), pass: !bad.length && !e };
}

// ---- C-019 Jump by name
async function c019(ctx) {
  const d = await replay(ctx), rec = {}, bad = [];
  for (const w of ['tier', 'board']) {
    await d.home(); await d.set({ jump: w }, 300); await d.js('(function(){var j=document.getElementById("jumpin");if(j)j.dispatchEvent(new KeyboardEvent("keydown",{key:"Enter",bubbles:true}))})()'); await sleep(1000);
    const s = await d.state(); rec[w] = s.page + ' ' + W(s) + (s.sel ? ' sel ' + s.sel : '') + ' panes ' + panesOf(s).length;
  }
  await d.set({ panes: 0 }, 300); const e = await errCheck(d, 'C-019'); if (e) bad.push('page error ' + e);
  if (!ctx.baselineMode) { const b = base(ctx, 'C-019'); for (const w of Object.keys(b)) if (rec[w] !== b[w]) bad.push('"' + w + '" reached ' + rec[w] + ', today ' + b[w]); }
  return res(ctx, '"tier" -> ' + rec.tier + ', "board" -> ' + rec.board + (bad.length ? ' (' + bad.join('; ') + ')' : ''), !bad.length, rec);
}

// ---- C-021, C-022, C-023, C-028: the states walk, run once and shared
const STATES = [
  ['v0', { level: 0 }], ['v1', { level: 1 }], ['v2 BR1', { level: 2, open: 'BR1' }], ['v3 BR1', { level: 3, open: 'BR1' }], ['v3 BR1 briefs', { level: 3, open: 'BR1', sel: 'doc:briefs' }],
  ['arrow', 'arrow'], ['history', { page: 'history', level: 0 }], ['history v1', { page: 'history', level: 1 }], ['history 13:03 v1', { page: 'history', t: '13:03', level: 1 }], ['history 13:03 BR4', { page: 'history', t: '13:03', level: 2, open: 'BR4' }],
  ['v2 BR2', { level: 2, open: 'BR2' }], ['v3 BR2', { level: 3, open: 'BR2' }], ['v3 BR2 briefs', { level: 3, open: 'BR2', sel: 'doc:briefs' }],
  ['BR1+BR2', { level: 2, group: ['BR1', 'BR2'] }], ['BR1+BR2+HAP+UX', { level: 2, group: ['BR1', 'BR2', 'HAP', 'UX'] }], ['T7+UX', { level: 2, group: ['T7', 'UX'] }], ['13:03 BR4+T7+UX', { t: '13:03', level: 2, group: ['BR4', 'T7', 'UX'] }],
];
const MEASURE = '(function(){' + OP + 'var set=[],folds={},ev=[],min=1e9,minW="",lines=0;' +
  'document.querySelectorAll(".n[data-k]").forEach(function(e){if(op(e)>0.05)set.push(e.getAttribute("data-k"))});' +
  'var hooks=Array.prototype.map.call(document.querySelectorAll(\'.n[data-k^="h:"]\'),function(e){var b=e.getBoundingClientRect();return {k:e.getAttribute("data-k"),x:(b.left+b.right)/2,y:(b.top+b.bottom)/2}});' +
  'document.querySelectorAll("#top text, #nodes text").forEach(function(t){var m=/^\\+(\\d+)$/.exec(t.textContent.trim());if(!m||op(t)<0.05)return;var b=t.getBoundingClientRect(),best=null,bd=1e9;hooks.forEach(function(h){var dd=Math.hypot(h.x-(b.left+b.right)/2,h.y-(b.top+b.bottom)/2);if(dd<bd){bd=dd;best=h.k}});if(best)folds[best]=(folds[best]||0)+(+m[1])});' +
  'var fx=document.querySelector(\'[data-k="fx:fold"]\');if(fx&&op(fx)>0.05){var m2=/(\\d+)/.exec(fx.textContent);if(m2)folds["fx:fold"]=+m2[1]}' +
  'document.querySelectorAll("[data-ev]").forEach(function(e){if(op(e)>0.05)ev.push(e.getAttribute("data-ev").split("|").slice(0,3).join("|"))});' +
  'document.querySelectorAll("#pic text").forEach(function(t){if(!t.textContent.trim()||op(t)<0.05)return;var c=t.getScreenCTM();if(!c)return;var px=parseFloat(getComputedStyle(t).fontSize)*Math.hypot(c.a,c.b);if(px<min){min=px;minW=t.textContent.trim().slice(0,30)}});' +
  '["#lines","#over"].forEach(function(s){var g=document.querySelector(s);if(!g)return;g.querySelectorAll("path,line,polyline").forEach(function(p){if(op(p)>0.05&&p.getBoundingClientRect().width+p.getBoundingClientRect().height>0)lines++})});' +
  'var st=document.getElementById("stage");return {set:set,folds:folds,ev:ev,minText:Math.round(min*10)/10,minWhat:minW,lines:lines,sw:st.scrollWidth,cw:st.clientWidth,scale:window.__tool.state().scale,err:(document.getElementById("err")||{}).textContent||""}})()';
// fp-B6 (PLAN.md step 7.8, found by fp-B2; R-008 as approved, owner: fp1-0011): view 0 shows the first level and what sits
// inside a box is one opening away. In a view-0 state with nothing open (v0, history), each box on show (data-k "s:<id>") is
// opened alone at the same size and panel, and each box that an opening shows is opened in turn (one level at a time) until no
// new box appears; the sets go to the state's `opened` ({ <id>: {set, folds, ev, err} }), which C-021 unions for a baseline
// state that carries "union". No box is skipped; one that shows nothing new costs its wait. `open` is put back afterwards.
// fp-K9 (PLAN.md 9.6; owner: fp1-0011, R-008 as changed and R-001: "the hooks are one block on the first page and have their
// own view"): the hooks block (data-k "hooks") is a box of the first level too. It is opened as he opens it, by a click on the
// block, at the same size and panel; what that opening draws is the entry `opened.hooks`, with `block: true` and the block's
// own words (`says`), from which judge021 reads its count.
const BLOCK = 'hooks';
const BLOCK_SAYS = '(function(){var e=document.querySelector(\'.n[data-k="' + BLOCK + '"]\');return e?Array.prototype.map.call(e.querySelectorAll("text"),function(t){return t.textContent.trim()}).filter(Boolean).join(" "):""})()';
const VIEW0 = (st) => st !== 'arrow' && st.level === 0 && !st.open && !(st.group && st.group.length);
async function openEach(d, st, panel, first) {
  const was = (await d.state()).open, opened = {}, todo = first.filter((k) => k.startsWith('s:')), seen = new Set(todo);
  const paneBack = async () => { if (panel && !(await d.js('document.querySelectorAll("#side .pane").length>0'))) { await d.set({ pane: 'doc:briefs' }, 0); await until(() => d.js('document.querySelectorAll("#side .pane").length>0'), 900, 100); await sleep(800); } };
  while (todo.length) {
    const id = todo.shift().slice(2);
    await d.set({ ...st, open: id, paused: true, instant: true }, 0); await sleep(350);
    await paneBack();
    const v = await d.js(MEASURE); opened[id] = { set: v.set, folds: v.folds, ev: v.ev, err: v.err };
    for (const k of v.set) if (k.startsWith('s:') && !seen.has(k)) { seen.add(k); todo.push(k); }
  }
  await d.set({ ...st, open: was || '', paused: true, instant: true }, 0);
  if (first.includes(BLOCK)) {
    await sleep(350); const says = await d.js(BLOCK_SAYS), clicked = await d.clickAt('.n[data-k="' + BLOCK + '"]'); await sleep(900);
    await paneBack();
    const v = await d.js(MEASURE); opened[BLOCK] = { set: clicked ? v.set : [], folds: v.folds, ev: v.ev, err: v.err, block: true, says };
    await d.set({ ...st, open: was || '', paused: true, instant: true }, 0);
  }
  return opened;
}
const walked = new Map();   // step 0.4: one walk per target and injected script; ctx.walkStates (a test) walks only those states
export function statesWalk(ctx) {
  if (ctx.walked) return Promise.resolve(ctx.walked);   // fp-B6: a planted walk (FM-01.breakit of C-021's judgement); run.mjs never sets it
  const key = ctx.target + '|' + (ctx.inject || '') + '|' + (ctx.walkStates || []).join(',');
  if (walked.has(key)) return walked.get(key);
  const LIST = ctx.walkStates ? STATES.filter(([n]) => ctx.walkStates.includes(n)) : STATES;
  const p = (async () => {
    const d = await replay(ctx), out = {};
    const f = await d.js('(function(){var s=window.__tool.schedule().flights.filter(function(f){return f.tag==="BR2"&&f.part==="hook:tier-hook"&&f.result==="refused"})[0];return s&&s.t})()');
    for (const [w, h] of [[1870, 1050], [800, 600]]) {
      await d.size(w, h);
      for (const panel of [false, true]) for (const [name, st] of LIST) {
        await d.set({ page: 'now', panes: 0, t: '03:29', paused: true, speed: 10, instant: true }, 0);
        if (st === 'arrow') await d.set({ m: f + 0.1, level: 1, paused: true, speed: 10, instant: true }, 0); else await d.set({ ...st, paused: true, instant: true }, 0);
        // RCHK3: waits cut from 700 + 900 ms to what the page needs (the walk took 90 to 150 s, over a command's 150 s)
        await sleep(350); if (panel) { await d.set({ pane: 'doc:briefs' }, 0); await until(() => d.js('document.querySelectorAll("#side .pane").length>0'), 900, 100); await sleep(800); }   // 150 ms caught the narrowing picture mid-move: today differed from today in 6 panel states await d.paint(); await d.frames();
        const v = await d.js(MEASURE); if (VIEW0(st)) v.opened = await openEach(d, st, panel, v.set);
        out[name + ' | ' + w + 'x' + h + (panel ? ' | panel' : '')] = v;
        if (process.env.CHECKS_TRACE) console.error('walk', new Date().toISOString().slice(11, 19), name, w, panel ? 'panel' : '');
      }
    }
    await d.size(1870, 1050); await d.home(); return out;
  })();
  walked.set(key, p); return p;
}
// fp-B6: C-021's judgement. A baseline state that carries "union" (fp-B2: view 0, "boxes opened one level at a time") is judged
// against the union of the walked state and its `opened` states: an element drawn in any of them, a mark shown in any, a fold
// count reached in any. Every other state against itself alone, as before. A union state the walk did not open is a miss.
// fp-K9 (owner: fp1-0011, R-008 as changed: "folded into a count"): an opened entry with `block` (the hooks block) joins the
// union only when the block's own words on the first level carry its count (a number: today "N refused", "N failed"); a block
// with no count holds what it opens to without saying so, and those things are then neither drawn nor folded.
const COUNTED = (o) => !o.block || /\d/.test(String(o.says || ''));
// C-021 rewritten 2026-12-08 (CHECKS.md 3.J, r58-1012; ts-S7): the baseline's view-0 states of Now (the old All sessions
// page) are not judged against the old picture's sets: the approved Now draws titles, not codes, on layers, and its content
// is judged by C-101 and C-112 to C-115. The states of views 1 to 3, and History's, stand.
export const NOW_V0 = new Set(STATES.filter(([, s]) => s && typeof s === 'object' && !s.level && s.page !== 'history').map(([k]) => k));
export function judge021(b, m) {
  const miss = [];
  for (const [k, bv] of Object.entries(b)) {
    if (NOW_V0.has(k)) continue;
    const v = m[k]; if (!v) { miss.push(k + ': not walked'); continue; }
    if (bv.union && !v.opened) { miss.push(k + ': its boxes were not opened (union: ' + bv.union + ')'); continue; }
    const all = bv.union ? [v, ...Object.values(v.opened).filter(COUNTED)] : [v], silent = bv.union ? Object.entries(v.opened).filter(([, o]) => !COUNTED(o)) : [];
    const set = new Set(all.flatMap((s) => s.set)), ev = new Set(all.flatMap((s) => s.ev)), fold = (h) => Math.max(...all.map((s) => (s.folds || {})[h] || 0));
    for (const x of bv.set) if (!set.has(x)) { const q = silent.find(([, o]) => (o.set || []).includes(x)); miss.push(k + ': ' + x + (q ? ' (held by the block ' + q[0] + ', which shows no count: ' + JSON.stringify(q[1].says || '') + ')' : '')); }
    for (const [h, n] of Object.entries(bv.folds || {})) if (fold(h) < n && !set.has(h)) miss.push(k + ': fold ' + h + ' ' + fold(h) + ' < ' + n);
    for (const x of bv.ev) if (!ev.has(x)) miss.push(k + ': mark ' + x);
  }
  return miss;
}
async function c021(ctx) {
  const w = await statesWalk(ctx), m = {}, j = {};
  for (const [k, v] of Object.entries(w)) { m[k] = { set: v.set, folds: v.folds, ev: [...new Set(v.ev)] }; j[k] = { ...m[k], opened: v.opened }; }
  const errsSeen = Object.entries(w).flatMap(([k, v]) => [[k, v], ...Object.entries(v.opened || {}).map(([id, o]) => [k + ' open ' + id, o])]).filter(([, v]) => v.err).map(([k, v]) => k + ': ' + v.err);
  if (ctx.baselineMode) return res(ctx, Object.keys(m).length + ' states', true, m);
  const b = base(ctx, 'C-021'), miss = judge021(b, j), u = Object.values(b).filter((bv) => bv.union).length;
  return { value: miss.length + ' things of today not on show' + (miss.length ? ' (' + miss.slice(0, 4).join('; ') + ')' : '') + ' in ' + Object.keys(b).length + ' states' + (u ? ' (' + u + ' of them against their union with the boxes opened)' : '') + (errsSeen.length ? '; page error ' + errsSeen[0] : ''), pass: !miss.length && !errsSeen.length };
}
async function c022(ctx) {
  const w = await statesWalk(ctx); let min = 1e9, at = '', minS = 9, atS = '';
  for (const [k, v] of Object.entries(w)) { if (v.minText < min) { min = v.minText; at = k + ' "' + v.minWhat + '"'; } if (!(v.scale >= minS)) { minS = v.scale; atS = k; } }
  return { value: 'smallest text ' + min + ' px (' + at + '), smallest scale ' + minS + (atS ? ' (' + atS + ')' : ''), pass: min >= 11.9 && minS >= 0.95 };   // owner: r57-0083 (was 12 px; today 11.9 px at scale 0.952)
}
async function c023(ctx) {
  const w = await statesWalk(ctx), bad = Object.entries(w).filter(([, v]) => v.sw > v.cw + 1).map(([k, v]) => k + ' ' + (v.sw - v.cw) + ' px');
  return { value: bad.length + ' of ' + Object.keys(w).length + ' states scroll sideways' + (bad.length ? ' (' + bad.slice(0, 3).join('; ') + ')' : ''), pass: !bad.length };
}
async function c028(ctx) {
  const w = await statesWalk(ctx), m = {}; for (const [k, v] of Object.entries(w)) m[k] = v.lines;
  if (ctx.baselineMode) return res(ctx, 'lines in ' + Object.keys(m).length + ' states, most ' + Math.max(...Object.values(m)), true, m);
  const b = base(ctx, 'C-028'), more = Object.entries(b).filter(([k, n]) => m[k] === undefined || m[k] > n).map(([k, n]) => k + ' ' + m[k] + ' > ' + n);
  return { value: more.length + ' states with more lines than today' + (more.length ? ' (' + more.slice(0, 3).join('; ') + ')' : ''), pass: !more.length };
}

// ---- C-025 Arrows at once; C-026 No call lost (from the replay's own data: window.TOOL_DATA, or __tool.data())
const DATA = '(window.__tool.data?window.__tool.data():window.TOOL_DATA)';
const CALLS = 'function calls(D){var out=[];D.events.forEach(function(e){if(!D.sessionById[e.session]||e.t<D.replayStart-10||e.part.indexOf("hook:")!==0||["passed","refused","failed"].indexOf(e.result)<0)return;if(e.result==="passed"&&e.n){for(var i=0;i<e.n;i++)out.push({t:e.t+(i+0.5)*5/e.n,s:e.session})}else out.push({t:e.t,s:e.session})});return out}';
async function c025(ctx) {
  const d = await replay(ctx);
  const cap = await d.js('(function(){' + CALLS + 'var D=' + DATA + ';if(!D||!D.events)return null;var per={},best=1;calls(D).forEach(function(c){var k=Math.floor(c.t);(per[k]=per[k]||{})[c.s]=1});Object.keys(per).forEach(function(k){best=Math.max(best,Object.keys(per[k]).length)});return best})()');
  if (cap === null) return { value: 'the page gives no data (window.TOOL_DATA or __tool.data())', pass: false };
  const times = await d.js('(function(){var s={},a=[];window.__tool.schedule().flights.forEach(function(f){var t=Math.floor(f.t)+0.98;if(!s[t]){s[t]=1;a.push(t)}});a.sort(function(x,y){return x-y});var k=Math.ceil(a.length/140),o=[];for(var i=0;i<a.length;i+=k)o.push(a[i]);return o})()');
  let most = 0, at = null;
  for (const view of [0, 1]) for (const t of times) {
    // RCHK3: "in the air" is an arrow that moves. Counting every arrow on show also took the landed ones that hold their
    // result colour and fade (9 where the cap is 4 on today's tool). Playing at 60x, an arrow whose box changes between two
    // reads three frames apart is in the air; a landed one only fades.
    await d.js('window.__tool.set(' + JSON.stringify({ page: 'now', level: view, m: t, speed: 60, paused: false, instant: true }) + ')');
    // getBBox: in the picture's own units, so a moving camera does not count; frames are waited with a timer fallback
    const n = await d.js('new Promise(function(r){' + OP + 'function bb(g){try{var b=g.getBBox();return [b.x,b.y,b.x+b.width,b.y+b.height]}catch(e){return null}}' +
      'function boxes(){var o=[];document.querySelectorAll("#arrows > g").forEach(function(g){var b=bb(g);if(b&&op(g)>0.05&&b[2]-b[0]+b[3]-b[1]>0)o.push([g,b])});return o}' +
      'function later(k,cb){var done=false,go=function(){if(!done){done=true;cb()}};setTimeout(go,60*k);var s=function(j){requestAnimationFrame(function(){j>0?s(j-1):go()})};s(k)}' +
      'later(2,function(){var a=boxes();later(3,function(){var n=0;try{a.forEach(function(x){if(!x[0].isConnected)return;var b=bb(x[0]);if(b&&Math.abs(b[0]-x[1][0])+Math.abs(b[1]-x[1][1])+Math.abs(b[2]-x[1][2])+Math.abs(b[3]-x[1][3])>0.5)n++})}catch(e){n=-1}r(n)})})})');
    if (n > most) { most = n; at = 'view ' + view + ' at ' + t; }
  }
  await d.home(); const e = await errCheck(d, 'C-025');
  return { value: 'most arrows in the air ' + most + (at ? ' (' + at + ')' : '') + ', cap from the data ' + cap + ', ' + times.length + ' minutes in two views' + (e ? '; page error ' + e : ''), pass: most <= cap && !e };
}
async function c026(ctx) {
  const d = await replay(ctx);
  const r = await d.js('(function(){' + CALLS + 'var D=' + DATA + ';if(!D||!D.events)return null;var s=window.__tool.schedule(),n=0;s.flights.concat(s.folds).forEach(function(f){n+=f.n||1});return {data:calls(D).length,sched:n}})()');
  if (!r) return { value: 'the page gives no data (window.TOOL_DATA or __tool.data())', pass: false };
  const lost = r.data - r.sched, v = r.sched + ' calls in flights and folds, ' + r.data + ' in the data (' + lost + ' lost)';
  if (ctx.baselineMode) return res(ctx, v, true, { lost });
  const b = base(ctx, 'C-026'); return { value: v + (b.lost > 0 ? '; today loses ' + b.lost + ' (reported: the floor is its value)' : ''), pass: lost <= 0 || lost <= b.lost };
}

// ---- the live checks: the target on a fixture (a copy when the check changes files)
export function copyDir(src, dst) { fs.cpSync(src, dst, { recursive: true }); return dst; }
const fixCopy = (ctx) => { const fx = fixtureOf(ctx); return copyDir(fx.dir, fs.mkdtempSync(path.join(os.tmpdir(), 'checks-fxcopy-'))); };
// check-fast: through untilLive (drive.mjs), so a page that has stopped fails the check at once with its first error, and a
// wait that runs out stops the program (the same floor: live data drawn within 90 s)
async function liveReady(d, max = 90e3) { return untilLive(d, (s) => s && s.live && s.sessions > 0 && s.nodes > 0, max, { step: 300, stop: true }); }
async function c027(ctx) {
  const fx = fixtureOf(ctx), { d } = await live(ctx, fx.dir); if ((await liveReady(d)) === null) return { value: 'the live page showed no data in 90 s', pass: false };
  await d.set({ page: 'now', level: 0 }, 2000); await d.paint();
  const h = await d.js('(function(){var s=document.getElementById("stage"),b=s.getBoundingClientRect();return Math.round(b.top+window.scrollY+s.scrollHeight)})()'); await stopTarget();
  if (ctx.baselineMode) return res(ctx, h + ' px', true, h);
  const b = base(ctx, 'C-027'); return { value: h + ' px (today ' + b + ')', pass: h <= b };
}
const BOXES = '(function(){' + OP + 'var o={};document.querySelectorAll(\'.n[data-k^="s:"] .hit, .n[data-k^="h:"] .hit\').forEach(function(e){var n=e.closest(".n");if(op(n)<0.05)return;var b=e.getBoundingClientRect();o[n.getAttribute("data-k")]=[b.left,b.top,b.right,b.bottom]});return o})()';
async function c029(ctx) {
  const dir = fixCopy(ctx), { d, s } = await live(ctx, dir); if ((await liveReady(d)) === null) return { value: 'the live page showed no data in 90 s', pass: false };
  const f = await feed(s.origin); let got = 0; f.on((ev) => { if (ev === 'data') got++; });
  await sleep(1500); const b0 = await d.js(BOXES), g0 = got;
  const proj = path.join(dir, 'home', '.claude', 'projects'), folder = fs.readdirSync(proj).map((x) => path.join(proj, x)).find((x) => fs.statSync(x).isDirectory());
  fs.writeFileSync(path.join(folder, '00000000-0000-4000-8000-00000000c029.jsonl'), '');
  const waited = await until(() => got > g0, 75e3, 250); await sleep(2000); const b1 = await d.js(BOXES); f.close(); await stopTarget(); fs.rmSync(dir, { recursive: true, force: true });
  if (waited === null) return { value: 'no new data within 75 s of the new session file', pass: false };
  let most = 0, which = ''; for (const [k, r] of Object.entries(b0)) { const q = b1[k]; if (!q) continue; const mv = Math.max(...r.map((x, i) => Math.abs(x - q[i]))); if (mv > most) { most = mv; which = k; } }
  return { value: 'largest move ' + Math.round(most * 10) / 10 + ' px' + (which ? ' (' + which + ')' : '') + ' over ' + Object.keys(b0).length + ' nodes, new data after ' + waited + ' ms', pass: most <= 0.5 };
}
const DN = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'], MN = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
export function lastLineMs(dir) {
  let last = 0; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else if (f.endsWith('.jsonl')) for (const l of fs.readFileSync(f, 'utf8').split('\n')) { const m = /"timestamp":"([^"]+)"/.exec(l) || /"t":(\d{12,})/.exec(l); if (m) { const t = /^\d+$/.test(m[1]) ? +m[1] : Date.parse(m[1]); if (t > last) last = t; } } } };
  go(dir); return last;
}
// owner: r58-0054 (C-034): the after fixture is a frozen one in the oracle, made by make-fixture.mjs --after from the real
// files as they stood at 00:05 local on Tue 1 Dec (a run across midnight); its line is the sha256 of its fixture.json, and
// the folder is proved to match it before the check reads it. --fixture-after or config.json "after" name another.
export const AFTER_FIXTURE = { dir: ORACLE + '/after-20261201', sha256: '748fc932619b1aa9044b3c150d91f25034dada2fa1b22e9aa75357823ecb10d5' };
async function c034(ctx) {
  const cfg = (() => { try { return JSON.parse(fs.readFileSync(path.join(HERE, 'config.json'), 'utf8')); } catch { return {}; } })();
  const after = ctx.opts['fixture-after'] || cfg.after || AFTER_FIXTURE.dir; if (!fs.existsSync(path.join(after, 'fixture.json'))) cannot('no after fixture at ' + after + ': make-fixture.mjs --after <dir> makes one (CHECKS.md 2.5; or --fixture-after <dir>)');
  const v = verifyFixture(after, after === AFTER_FIXTURE.dir ? AFTER_FIXTURE.sha256 : null); if (v.bad.length) return { value: 'the after fixture ' + after + ' does not match its line: ' + v.bad.slice(0, 3).join(', '), pass: false };
  const emp = fixCopy(ctx), fj = JSON.parse(fs.readFileSync(path.join(emp, 'fixture.json'), 'utf8')); fj.now = lastLineMs(path.join(emp, 'home')) + 2 * 86400e3; fs.writeFileSync(path.join(emp, 'fixture.json'), JSON.stringify(fj));
  const bad = [], seen = [];
  for (const [name, dir] of [['after', after], ['empty', emp]]) {
    const now = JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')).now, day = new Date(now), want = DN[day.getDay()] + ' ' + day.getDate() + ' ' + MN[day.getMonth()];
    const { d } = await live(ctx, dir); await untilLive(d, (s) => s && s.live && s.nodes > 0, 60e3, { step: 300 }); await sleep(2000);
    const x = await d.js('(function(){' + OP + 'var n=0;document.querySelectorAll(\'.n[data-k^="s:"]\').forEach(function(e){if(op(e)>0.05)n++});return {clock:(document.getElementById("clock")||{}).textContent||"",sessions:n,chips:(document.getElementById("chips")||{}).textContent||"",err:(document.getElementById("err")||{}).textContent||""}})()');
    seen.push(name + ': "' + x.clock + '", ' + x.sessions + ' sessions drawn');
    if (x.err) bad.push(name + ': page error ' + x.err); if (x.clock.indexOf(want) < 0) bad.push(name + ': the page names "' + x.clock + '", the fixture is ' + want);
    if (name === 'empty' && (x.sessions || !/\b0 working|nothing/i.test(x.chips))) bad.push('empty: ' + x.sessions + ' sessions drawn, the header says "' + x.chips.slice(0, 60) + '"');
    await stopTarget();
  }
  fs.rmSync(emp, { recursive: true, force: true });
  return { value: (bad.length ? bad.join('; ') : 'both as stated') + ' (' + seen.join('; ') + ')', pass: !bad.length };
}

// ---- C-041 A hook call reaches the page; also FM-14.load (during a read step)
// l2-fin-close (owner r58-0055): whether the target is in a read step now, from the tick /live sends at once on connecting
// (today's server.mjs and the Rust app.rs stream_live both do); null when no tick came within 5 s.
async function readingNow(origin) {
  const fd = await feed(origin); let r = null;
  fd.on((ev, txt) => { if (ev === 'tick' && r === null) { try { r = !!JSON.parse(txt).reading; } catch { /* not JSON */ } } });
  await until(async () => r !== null, 5e3, 50); fd.close(); return r;
}
const readingIs = (origin, want, max) => until(async () => (await readingNow(origin)) === want, max, 100);
export async function feedDelays(ctx, { duringRead = false, lines = 12 } = {}) {
  const dir = fixCopy(ctx), { d, s } = await live(ctx, dir); if ((await liveReady(d)) === null) cannot('the live page showed no data in 90 s');
  // l2-fin-close (owner r58-0055): the lines are added once the program's first read step has ended (its tick says reading
  // false). Before, they were added while that read still ran: the page took them in only with the read's data, so the check
  // timed the end of the first read (3 to 5 s on both tools, rust-handback/l2-fin-checks.md), not a hook line reaching the page.
  if ((await readingIs(s.origin, false, 120e3)) === null) cannot('the first read step had not ended after 120 s');
  const logs = path.join(dir, 'repo', '.claude', 'logs'); let src = null, file = null;
  for (const f of fs.readdirSync(logs).filter((x) => x.endsWith('.jsonl'))) { const ls = fs.readFileSync(path.join(logs, f), 'utf8').split('\n').filter(Boolean).reverse(); for (const l of ls) { try { const o = JSON.parse(l); if (typeof o.t === 'number') { src = o; file = path.join(logs, f); break; } } catch { /* skip */ } } if (src) break; }
  if (!src) cannot('the fixture has no hook log line to copy');
  const f = await feed(s.origin), evAt = []; f.on((ev, data, at) => { if (ev === 'hook') evAt.push(at); });
  await d.js('(function(){window.__chk=[];var n=window.__tool.state().calls;function w(){var c=window.__tool.state(),k=c.calls;if(k>n){for(var i=n;i<k;i++)window.__chk.push(c.lastCallAt||(performance.timeOrigin+performance.now()));n=k}requestAnimationFrame(w)}requestAnimationFrame(w)})()');
  // FM-14.load: a new session file starts a second read step (at most one read in 30 s on both tools); the lines are added
  // once it runs (the tick says reading true), so they are added while a read step runs, which a fixed 1.2 s did not make sure of
  if (duringRead) {
    const proj = path.join(dir, 'home', '.claude', 'projects'), fo = fs.readdirSync(proj).map((x) => path.join(proj, x)).find((x) => fs.statSync(x).isDirectory()); fs.writeFileSync(path.join(fo, '00000000-0000-4000-8000-0000000f1414.jsonl'), '');
    if ((await readingIs(s.origin, true, 45e3)) === null) { f.close(); await stopTarget(); fs.rmSync(dir, { recursive: true, force: true }); cannot('no read step began within 45 s of a new session file'); }
  }
  const appendAt = [];
  for (let i = 0; i < lines; i++) { const o = { ...src, t: s.now + (Date.now() - s.t0) }; fs.appendFileSync(file, JSON.stringify(o) + '\n'); appendAt.push(Date.now()); await sleep(500); }
  await sleep(2500); const pageAt = await d.js('window.__chk'); f.close(); await stopTarget(); fs.rmSync(dir, { recursive: true, force: true });
  const ev = appendAt.map((t, i) => (evAt[i] ? evAt[i] - t : null)), pg = appendAt.map((t, i) => (pageAt[i] ? Math.round(pageAt[i] - t) : null));
  return { ev, pg, worstEv: ev.includes(null) ? null : Math.max(...ev), worstPg: pg.includes(null) ? null : Math.max(...pg), p95Pg: pg.includes(null) ? null : [...pg].sort((a, b) => a - b)[Math.ceil(pg.length * 0.95) - 1] };
}
// step 0.4 (r57-0083): five runs on each side, interleaved, today's tool first; (b) to the page: the median of the target's
// five no slower than the slowest of today's five; (a) to the event: the median of the target's five within 20 ms (tr-U14)
async function c041(ctx) {
  const { same, ref, cand } = sides(ctx), n = runsOf(ctx), R = [], C = [];
  for (let i = 0; i < n; i++) { R.push(await feedDelays(ref)); if (!same) C.push(await feedDelays(cand)); console.log('  ... C-041 run ' + (i + 1) + ' of ' + n); }
  // tr-U14 (r58-1010, r58-1014): (a) against the design's line of tr-U2, 20 ms (lineFloor, floors.mjs); (b) as before
  const X = same ? R : C, a = lineFloor(X.map((x) => x.worstEv)), b = timesFloor(X.map((x) => x.worstPg), R.map((x) => x.worstPg));
  const v = 'to the event: ' + a.text + '; to the page: ' + b.text + (same ? " (today's tool against itself)" : '');
  if (ctx.baselineMode) return res(ctx, v, a.pass && b.pass, { a: R.map((x) => x.worstEv), b: R.map((x) => x.worstPg) });
  return { value: v, pass: a.pass && b.pass };
}

// ---- C-042 The session tree is fresh
// l2-fin-live-driver (r58-0055): what the check adds is a helper start as Claude Code writes one, so the picture has a new
// helper to show: the parent's Agent call (the last real assistant line with an Agent or Task call, re-timed, new ids) and
// the helper's own files in <session>/subagents (agent-<id>.meta.json and agent-<id>.jsonl, copied from the session's newest
// real helper up to its first answer, re-timed, not finished). Before, the check appended the last line naming "Agent" in
// the newest file, which was an api-request-blob line (the tool list) that no reader turns into anything: nothing changed in
// 60 s on the build, and today's tool held only because its first read was still drawing (20 then 34 sessions) when the
// line was added. So the picture is also taken as it stands after the first read has ended (the /live tick's "reading", then
// the same fingerprint twice 2 s apart).
const newId = (n) => crypto.randomBytes(n).toString('hex');
function retime(line, iso, agentId, toolId) {
  let l = line.replace(/"timestamp":"[^"]+"/g, '"timestamp":"' + iso + '"').replace(/"(uuid|parentUuid|promptId|requestId)":"[^"]+"/g, (m, k) => '"' + k + '":"' + crypto.randomUUID() + '"')
    .replace(/"id":"msg_[^"]+"/g, () => '"id":"msg_chk' + newId(8) + '"');
  if (agentId) l = l.replace(/"agentId":"[^"]+"/g, '"agentId":"' + agentId + '"');
  if (toolId) l = l.replace(/"(id|tool_use_id)":"toolu_[^"]+"/g, (m, k) => '"' + k + '":"' + toolId + '"');
  return l;
}
const isAgentCall = (l) => { try { const o = JSON.parse(l); return o.type === 'assistant' && o.message && (o.message.content || []).some((c) => c.type === 'tool_use' && (c.name === 'Agent' || c.name === 'Task')); } catch { return false; } };
// the session in the original fixture (its files keep their times) last written that has a real helper and an Agent call
function helperSource(fxDir) {
  const proj = path.join(fxDir, 'home', '.claude', 'projects'); const all = [];
  for (const fo of fs.readdirSync(proj)) for (const f of fs.readdirSync(path.join(proj, fo)).filter((x) => x.endsWith('.jsonl'))) all.push({ fo, f, m: fs.statSync(path.join(proj, fo, f)).mtimeMs });
  all.sort((a, b) => b.m - a.m);
  for (const x of all) {
    const sub = path.join(proj, x.fo, x.f.replace(/\.jsonl$/, ''), 'subagents'); if (!fs.existsSync(sub)) continue;
    const metas = fs.readdirSync(sub).filter((n) => n.endsWith('.meta.json') && fs.existsSync(path.join(sub, n.replace('.meta.json', '.jsonl')))).map((n) => ({ n, m: fs.statSync(path.join(sub, n.replace('.meta.json', '.jsonl'))).mtimeMs })).sort((a, b) => b.m - a.m);
    if (!metas.length) continue;
    const call = fs.readFileSync(path.join(proj, x.fo, x.f), 'utf8').split('\n').filter(Boolean).reverse().find(isAgentCall); if (!call) continue;
    const h = fs.readFileSync(path.join(sub, metas[0].n.replace('.meta.json', '.jsonl')), 'utf8').split('\n').filter(Boolean), k = h.findIndex((l) => /"type":"assistant"/.test(l));
    return { file: x.f, call, meta: JSON.parse(fs.readFileSync(path.join(sub, metas[0].n), 'utf8')), lines: h.slice(0, k >= 0 ? k + 1 : 1) };
  }
  return null;
}
async function firstReadDone(origin, max = 120e3) {
  const fd = await feed(origin); let reading = null, data = false;
  fd.on((ev, txt) => { if (ev === 'data') data = true; else if (ev === 'tick') { try { reading = !!JSON.parse(txt).reading; } catch { /* not JSON */ } } });
  await until(async () => reading !== null || data, 20e3, 100); if (reading) await until(async () => data, max, 250); fd.close();
}
async function c042(ctx) {
  const src = helperSource(fixtureOf(ctx).dir); if (!src) cannot('the fixture has no session with a helper and an Agent call');
  const dir = fixCopy(ctx), { d, s: srv } = await live(ctx, dir); if ((await liveReady(d)) === null) return { value: 'the live page showed no data in 90 s', pass: false };
  // what a new helper changes: a session's "n helpers" line (draw.js); the rest of a node's text (its "quiet 5 min") runs on
  // with the clock, so only that count is taken
  const FP = '(function(){var s=window.__tool.state(),k=[],h=[];document.querySelectorAll(".n[data-k]").forEach(function(e){var n=e.getAttribute("data-k"),m=/(\\d+) helpers?/.exec(e.textContent);k.push(n);if(m)h.push(n+"="+m[1])});return JSON.stringify([s.sessions,s.nodes,k.sort(),h.sort(),(document.getElementById("chips")||{}).textContent])})()';
  await firstReadDone(srv.origin); let fp0 = await d.js(FP);
  for (let i = 0; i < 15; i++) { await sleep(2000); const f = await d.js(FP); if (f === fp0) break; fp0 = f; }
  const shots = process.env.CHECKS_SHOTS_DIR || '', side = ctx.target === 'today' ? 'today' : 'rust'; if (shots) await d.shot(path.join(shots, 'c042-' + side + '-before-new-helper.png'));
  const proj = path.join(dir, 'home', '.claude', 'projects'), fo = fs.readdirSync(proj).find((x) => fs.existsSync(path.join(proj, x, src.file)));
  if (!fo) cannot('the fixture copy has no ' + src.file);
  const parent = path.join(proj, fo, src.file), sub = path.join(proj, fo, src.file.replace(/\.jsonl$/, ''), 'subagents');
  const iso = new Date(JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')).now + 5000).toISOString(), agentId = 'a' + newId(8).slice(0, 16), toolId = 'toolu_chk' + newId(10);
  const meta = { ...src.meta, toolUseId: toolId }; delete meta.finished;
  const t0 = Date.now();
  fs.writeFileSync(path.join(sub, 'agent-' + agentId + '.meta.json'), JSON.stringify(meta));
  fs.appendFileSync(parent, retime(src.call, iso, null, toolId) + '\n');
  fs.writeFileSync(path.join(sub, 'agent-' + agentId + '.jsonl'), src.lines.map((l) => retime(l, iso, agentId, null)).join('\n') + '\n');
  const took = await until(async () => (await d.js(FP)) !== fp0, 60e3, 500);
  const after = took === null ? '' : await d.js('(document.getElementById("chips")||{}).textContent'); if (shots) { await sleep(1500); await d.shot(path.join(shots, 'c042-' + side + '-after-new-helper.png')); }
  await stopTarget(); fs.rmSync(dir, { recursive: true, force: true });
  return { value: took === null ? 'nothing changed on the picture within 60 s of a new helper start' : 'shown after ' + Math.round((Date.now() - t0) / 100) / 10 + ' s (' + String(after).replace(/\s+/g, ' ').trim().slice(0, 120) + ')', pass: took !== null && took <= 40e3 };
}

// ---- C-043 Start-up; C-044 Memory
// step 0.4 (r57-0083): five timed starts on each side, interleaved; the target's median no slower than today's slowest
async function c043(ctx) {
  const fx = fixtureOf(ctx), { same, ref, cand } = sides(ctx), n = runsOf(ctx), R = [], C = []; await stopTarget(); let d = null;
  const once = async (c) => {
    // step 0.4 (F7): the browser is opened after the target starts: attached to the build's own window it is the program's page
    const s = await target(c, fx.dir); d = await openEdge(c); await d.setInject(c.inject || null); await d.shift(s.now); await d.send('Page.navigate', { url: s.url });
    // check-fast: untilLive polls the same expression every 100 ms as before; a page that has stopped ends the check at once
    const ok = await untilLive(d, (x) => x && x.live && x.sessions > 0 && x.nodes > 0, 120e3, { step: 100 });
    const t = ok === null ? null : Date.now() - s.t0; await stopTarget();
    // l2-fin-live-driver: headless Edge outlives the target and is blanked; the build's window ends with the program, and a
    // navigate sent to it got no answer (1 Dec: "no answer to Page.navigate")
    if (d.mode === 'edge') await d.send('Page.navigate', { url: 'about:blank' }); await sleep(500); return t;
  };
  for (let i = 0; i < n; i++) { R.push(await once(ref)); if (!same) C.push(await once(cand)); }
  if (d) await d.setInject(null).catch(() => {}); const f = timesFloor(same ? R : C, R), v = f.text + ' ms' + (same ? " (today's tool against itself)" : '');
  if (ctx.baselineMode) return res(ctx, v, f.pass, R);
  return { value: v, pass: f.pass };
}
function workingSet(pids, profile) {
  const ps = 'Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,WorkingSetSize,CommandLine | ConvertTo-Json -Compress';
  const r = spawnSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8', timeout: 60e3, maxBuffer: 64 * 1024 * 1024, windowsHide: true });
  let list = []; try { list = JSON.parse(r.stdout); } catch { return null; }
  const keep = new Set(pids); let grew = true; while (grew) { grew = false; for (const p of list) if (keep.has(p.ParentProcessId) && !keep.has(p.ProcessId)) { keep.add(p.ProcessId); grew = true; } }
  let n = 0; for (const p of list) if (keep.has(p.ProcessId) || (profile && p.CommandLine && p.CommandLine.includes(profile.split(path.sep).join('/')))) n += Number(p.WorkingSetSize) || 0;
  return n;
}
// step 0.4 (r57-0083): one run of --minutes (10) on each side, today's tool first; the target's median and largest working set
// no larger than today's largest (CHECKS.md C-044)
async function memRun(ctx, mins) {
  const fx = fixtureOf(ctx), { d, s } = await live(ctx, fx.dir); if ((await liveReady(d)) === null) cannot((ctx.target === 'today' ? "today's tool" : 'the target') + ': the live page showed no data in 90 s');
  const views = [{ level: 0 }, { level: 1 }, { level: 2, open: (await d.js('(function(){var e=document.querySelector(\'[data-a^="s:"]\');return e?e.getAttribute("data-a").slice(2):""})()')) }, { level: 3 }], got = []; const end = Date.now() + mins * 60e3; let i = 0;
  while (Date.now() < end) { await d.set({ page: 'now', ...views[i++ % 4] }, 0); const t = Date.now(); const n = workingSet([s.pid], d.profile); if (n) got.push(n); if (got.length % 6 === 0) console.log('  ... C-044 memory ' + Math.round((end - Date.now()) / 1000) + ' s to go'); await sleep(Math.max(0, 10e3 - (Date.now() - t))); }
  await stopTarget(); return got;
}
async function c044(ctx) {
  const mins = Number(ctx.opts.minutes) || 10, { same, ref, cand } = sides(ctx), R = await memRun(ref, mins), C = same ? R : await memRun(cand, mins);
  const f = memoryFloor(C, R), v = f.text + ' over ' + mins + ' min' + (same ? " (today's tool against itself)" : '');
  if (ctx.baselineMode) return res(ctx, v, R.length > 0, { median: f.median, max: f.worst, minutes: mins, samples: R });
  return { value: v, pass: f.pass };
}

// ---- C-062 (a) on the build's page
// Rewritten 2026-12-08 (CHECKS.md 3.J; ts-S7): counted on Now and in each of the four views (the two tables he approved, on
// screens 05 and 06, are judged by C-105 and C-106 and are not on these views)
async function c062build(ctx) {
  const d = await replay(ctx), at = [];
  for (const [name, set] of [['Now', null], ['Hooks', { level: 1 }], ['One session', { level: 2, open: 'BR1' }], ['Its files', { level: 3, open: 'BR1' }]]) {
    await d.home(); if (set) await d.set(set, 900);
    const n = await d.js('document.querySelectorAll("table").length'); if (n) at.push(name + ' ' + n);
  }
  await d.home();
  return { value: (at.length ? at.join(', ') : '0') + ' table elements on Now and the four views', pass: !at.length };
}

import crypto from 'node:crypto';
export const PAGE = { 'C-005': c005, 'C-006': c006, 'C-007': c007, 'C-008': c008, 'C-009': c009, 'C-010': c010, 'C-011': c011, 'C-012': c012, 'C-013': c013, 'C-014': c014, 'C-015': c015, 'C-016': c016, 'C-017': c017, 'C-018': c018, 'C-019': c019, 'C-021': c021, 'C-022': c022, 'C-023': c023, 'C-025': c025, 'C-026': c026, 'C-027': c027, 'C-028': c028, 'C-029': c029, 'C-034': c034, 'C-041': c041, 'C-042': c042, 'C-043': c043, 'C-044': c044 };
export { c062build };
export const BASELINE_IDS = ['C-005', 'C-017', 'C-018', 'C-019', 'C-021', 'C-026', 'C-027', 'C-028', 'C-040', 'C-041', 'C-043', 'C-044', 'C-052'];
