// Level 2, unit l2-checks-3 (skeleton by A-skel-checks, 2026-11-30; bodies by l2-checks-3, 2026-12-01): the page bodies of
// FM-15.calls and FM-29.grow judged in node, not by the page (M-TAUTOLOGICAL-TESTS: the glue must not grade itself), the
// damaged copies that prove the checks bite (PLAN row 2.0: "the new checks run and fail on a damaged copy"), and the level-2
// part of FM-01.breakit.
//
//   FM-15.calls  the page records window.__wasmCalls once per animation frame for 6 s at 60x (the glue's object { lastFrame,
//                max, now }, or a running count); the samples come back to node and mostCallsInFrame judges them. Pass: at
//                most 3 (FAILURE-MODES FM-15). The glue's own `max` is reported beside, never judged.
//   FM-29.grow   the check, not the glue, grows window.__wasm.memory by 1024 pages (64 MB) between two frames; it reads the
//                draw list after the next frame (__tool.drawList(): { nums, strings }, copied out of Wasm memory) and the draw
//                list of a fresh instance given the same data and state (__tool.freshDrawList()); sameDrawList compares
//                them here. The numbers travel as text so -0 and NaN survive the trip (JSON makes them 0 and null).
//                Pass: equal and not empty. The glue's own __tool.growTest(mb) verdict is not used.
//   damaged      damagedCopy(frontDir, kind, outDir) copies the built page (targets.json build.frontDir) to outDir (outside
//                the repository) with one script added in outDir/wasm/ (the server gives out <front>/wasm/<plain name>; the
//                glue itself is built into the server, so the damage wraps what the page reaches of it, window.__glue):
//                'calls' crosses the boundary three more times inside each frame and counts them as the glue counts its own
//                (FM-15.calls must fail); 'stale' keeps one typed view onto Wasm memory across frames and reads the draw
//                list through it, so after a grow the list is empty (FM-29.grow must fail). dropOne(sets) removes one
//                element of the Wasm sets (FM-01.picture's judgement must then miss it: FM-01.breakit).
//   P1           node l2-page.mjs --damage calls|stale --out <dir> [--front <dir>], then run.mjs --only FM-15.calls or
//                FM-29.grow with a targets file whose build is the server started with --front <dir>
//                (research-tree/build/rust-plan/_page-runs.md, run P1).
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { ROOT, targets } from './lib.mjs';

/** The most boundary calls in one frame. samples: per-frame readings of window.__wasmCalls, either the running count (a
 * number) or an object { lastFrame } that already holds the frame's own count. */
export function mostCallsInFrame(samples) {
  let most = 0, prev = null;
  for (const s of samples || []) {
    let n = 0;
    if (typeof s === 'number') { if (prev !== null) n = s - prev; prev = s; }
    else if (s && typeof s === 'object') n = Number(s.lastFrame) || 0;
    if (n > most) most = n;
  }
  return most;
}

/** Compares two draw lists { nums, strings }: { equal, firstDiff } (firstDiff -1 when equal, else the first differing index
 * of nums, or nums.length + the index of the first differing string). NaN equals NaN; -0 and 0 differ (FM-04). */
export function sameDrawList(a, b) {
  const an = (a && a.nums) || [], bn = (b && b.nums) || [], as = (a && a.strings) || [], bs = (b && b.strings) || [];
  for (let i = 0; i < Math.max(an.length, bn.length); i++) if (i >= an.length || i >= bn.length || !Object.is(an[i], bn[i])) return { equal: false, firstDiff: i };
  for (let i = 0; i < Math.max(as.length, bs.length); i++) if (i >= as.length || i >= bs.length || as[i] !== bs[i]) return { equal: false, firstDiff: an.length + i };
  return { equal: true, firstDiff: -1 };
}

// numbers as text in the page and back in node: -0, NaN and the infinities kept
export const PACK = 'function(l){return{nums:Array.prototype.map.call(l.nums,function(x){return Object.is(x,-0)?"-0":String(x)}),strings:Array.prototype.slice.call(l.strings)}}';
export const unpack = (l) => ({ nums: ((l && l.nums) || []).map((x) => (x === '-0' ? -0 : Number(x))), strings: ((l && l.strings) || []).map(String) });

/** The floor of FM-15: { most, pass } with pass when the most calls in one frame is at most 3. */
export function judgeCalls(samples) { const most = mostCallsInFrame(samples); return { most, pass: most <= 3 }; }

/** The floor of FM-29: the draw list after the growth equals the fresh instance's, and is not empty. */
export function judgeGrow(after, fresh) { const c = sameDrawList(after, fresh); return { ...c, pass: c.equal && ((after && after.nums) || []).length > 0 }; }

/** The page body of FM-15.calls: { value, pass }. */
export async function fm15calls(ctx) {
  const { replay } = await import('./drive.mjs');
  const d = await replay(ctx);
  if (await d.js('window.__wasmCalls===undefined')) return { value: 'the glue does not count its calls (window.__wasmCalls)', pass: false };
  await d.set({ page: 'now', t: '03:00', level: 1, paused: false, speed: 60, instant: true }, 300);
  const r = await d.js('new Promise(function(r){var out=[],end=performance.now()+6000;function f(){var c=window.__wasmCalls;out.push(typeof c==="number"?c:{lastFrame:c&&c.lastFrame});if(performance.now()<end)requestAnimationFrame(f);else r({samples:out,max:c&&c.max})}requestAnimationFrame(f)})');
  await d.home();
  const samples = (r && r.samples) || [], { most, pass } = judgeCalls(samples);
  if (samples.length < 30) return { value: 'only ' + samples.length + ' frames drawn in 6 s', pass: false };
  return { value: 'at most ' + most + ' boundary calls in one frame over ' + samples.length + ' frames at 60x (the glue says ' + (r && r.max !== undefined && r.max !== null ? r.max : 'nothing') + ')', pass };
}

/** The page body of FM-29.grow: { value, pass }. */
export async function fm29grow(ctx) {
  const { replay } = await import('./drive.mjs');
  const d = await replay(ctx);
  const lack = await d.js('(function(){var w=window.__wasm,t=window.__tool||{};return [!(w&&w.memory&&typeof w.memory.grow==="function")&&"window.__wasm.memory",typeof t.drawList!=="function"&&"__tool.drawList()",typeof t.freshDrawList!=="function"&&"__tool.freshDrawList()"].filter(Boolean)})()');
  if (lack.length) return { value: 'the page offers no ' + lack.join(', '), pass: false };
  await d.set({ page: 'now', t: '03:29', level: 1, paused: true, instant: true }, 900);
  const r = await d.js('(function(){var P=' + PACK + ',raf=function(){return new Promise(function(r){requestAnimationFrame(r)})};return (async function(){await raf();var m=window.__wasm.memory,b0=m.buffer.byteLength,before=P(window.__tool.drawList());m.grow(1024);await raf();await raf();var after=P(window.__tool.drawList()),fresh=P(await window.__tool.freshDrawList());return{grew:m.buffer.byteLength-b0,before:before,after:after,fresh:fresh}})()})()');
  await d.home();
  const after = unpack(r.after), fresh = unpack(r.fresh), c = judgeGrow(after, fresh), c0 = sameDrawList(unpack(r.before), fresh), mb = Math.round(r.grew / 1048576);
  if (mb < 64) return { value: 'the memory grew by ' + mb + ' MB, not 64', pass: false };
  return {
    value: 'after ' + mb + " MB of growth the draw list (" + after.nums.length + ' numbers, ' + after.strings.length + " strings) " + (c.equal ? 'equals' : 'differs from') + " a fresh instance's" + (c.equal ? '' : ' (first at ' + c.firstDiff + ')') + '; before the growth it ' + (c0.equal ? 'equalled it' : 'differed (first at ' + c0.firstDiff + ')'),
    pass: c.pass,
  };
}

// the scripts added to a damaged copy; each runs after glue.js and before the page's own script starts the frames
const DAMAGE = {
  // a glue that crosses the boundary field by field: three more counted calls inside every frame
  calls: '(function(){var G=window.__glue,c=window.__wasmCalls,t=G.tick;G.tick=function(){var f=t.apply(G,arguments);for(var k=0;k<3;k++)G.state();c.lastFrame=c.now;if(c.now>c.max)c.max=c.now;return f};})();\n',
  // a glue that keeps one typed view onto Wasm memory across frames (FM-29): after a grow it reads a detached, empty view
  stale: '(function(){var G=window.__glue,t=G.tick,f=null,V=null;G.tick=function(){f=t.apply(G,arguments);return f};function at(a,n){var o=[],i;for(i=a/8;i<a/8+n&&i<V.length;i++)o.push(V[i]);return o}G.drawList=function(){if(!V)V=new Float64Array(window.__wasm.memory.buffer);var nums=[],k;for(k=0;k<3;k++)nums=nums.concat(at(f[2*k],f[2*k+1]));return{nums:nums,strings:G.readStrings(at(f[17],f[18]))}};})();\n',
};

function inside(dir, root) { const r = path.relative(path.resolve(root), path.resolve(dir)); return r === '' || (!r.startsWith('..') && !path.isAbsolute(r)); }

/** A damaged copy of the built page: kind 'calls' or 'stale'; outDir must be outside the repository and empty or absent.
 * Returns { dir, injected } (injected: the file name of the script added, relative to dir). The original is not changed. */
export function damagedCopy(frontDir, kind, outDir) {
  if (!Object.hasOwn(DAMAGE, kind)) throw new Error('damage kind ' + kind + ': give calls or stale');
  if (!frontDir || !fs.existsSync(path.join(frontDir, 'index.html'))) throw new Error('no page at ' + frontDir + '/index.html');
  if (!outDir || inside(outDir, ROOT)) throw new Error('the damaged copy must be outside the repository (' + outDir + ')');
  if (inside(outDir, frontDir)) throw new Error('the damaged copy must be outside the page folder (' + outDir + ')');
  if (fs.existsSync(outDir) && fs.readdirSync(outDir).length) throw new Error(outDir + ' is not empty');
  fs.cpSync(frontDir, outDir, { recursive: true });
  const injected = 'wasm/l2-damage-' + kind + '.js', page = path.join(outDir, 'index.html');
  fs.mkdirSync(path.join(outDir, 'wasm'), { recursive: true });
  fs.writeFileSync(path.join(outDir, injected), DAMAGE[kind]);
  const html = fs.readFileSync(page, 'utf8'), tag = '<script src="' + injected + '"></script>', glue = /<script[^>]*src="[^"]*glue\.js"[^>]*><\/script>/;
  fs.writeFileSync(page, glue.test(html) ? html.replace(glue, (m) => m + tag) : /<\/body>/i.test(html) ? html.replace(/<\/body>/i, tag + '</body>') : html + tag);
  return { dir: outDir, injected };
}

/** The Wasm sets with one element removed from the first non-empty set: { sets, dropped: "<index>: <element>" }. */
export function dropOne(sets) {
  const out = (sets || []).map((s) => [...(s || [])]), i = out.findIndex((s) => s.length > 0);
  if (i < 0) return { sets: out, dropped: '' };
  const [el] = out[i].splice(0, 1);
  return { sets: out, dropped: i + ': ' + el };
}

async function main(argv) {
  const at = (k) => { const i = argv.indexOf(k); return i < 0 ? null : argv[i + 1]; };
  const kind = at('--damage'), out = at('--out'), front = at('--front') || (targets().build || {}).frontDir;
  if (!kind || !out) { console.log('l2-page.mjs: --damage calls|stale --out <dir> [--front <dir>] (default: targets.json build.frontDir)'); return 2; }
  try { const r = damagedCopy(front, kind, path.resolve(out)); console.log('damaged copy (' + kind + ') at ' + r.dir + ', script ' + r.injected); return 0; } catch (e) { console.log('l2-page.mjs: ' + e.message); return 1; }
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
