// The bodies of the failure-mode checks that fm.mjs listed as "check body not written" (RCHK2). fm.mjs looks each id up here.
// Each fails with "not installed" or "not built" until the toolchain, the workspace or the program it needs exists.
import { STATUS_WORDS } from './first-page-oracle.mjs';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { spawn, spawnSync } from 'node:child_process';
import { HERE, ROOT, RW, run, cannot, needCargo, needWorkspace, readJson, targets, sleep } from './lib.mjs';
import { bothReads, compareData, waitDiff, fixtureOf, readerCmd } from './data.mjs';
import { fixRun, judgeFix, fixRunWith } from './behaviour.mjs';
import { countCases } from './cases.mjs';
import { readerTimes, chainTimes, c051, timeRun, fileRefusals, siteRefusals, corpus, decisionOf, median } from './misc.mjs';
import { feedDelays, base } from './page.mjs';
import { target, stopTarget, replay, openEdge, until, fill } from './drive.mjs';
import { FP_PAGE } from './fp-page.mjs';

// l2-fix-fm-scans (owner r58-0054, item b): the sessions run in the main checkout, so the migration hook in force, its test
// and its log are there, not in a unit's copy (a git worktree of it). The main checkout is the folder that holds the common
// git folder of ROOT (`git rev-parse --git-common-dir`); in the main checkout itself that is ROOT. Found here, once.
let mainMemo = null;
export function mainCheckout(root = ROOT) {
  if (root === ROOT && mainMemo) return mainMemo;
  const r = run('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: root, timeout: 20e3 }), d = r.code === 0 ? r.out.trim() : '';
  if (!d || path.basename(d) !== '.git') cannot('the main checkout could not be found from ' + root + ' (git rev-parse --git-common-dir gave ' + (d || 'exit ' + r.code) + ')');
  const m = path.dirname(path.resolve(d)); if (root === ROOT) mainMemo = m; return m;
}
const hookFile = (name) => path.join(mainCheckout(), '.claude', 'hooks', name);
const logLines = (ctx) => {
  let t0 = 0; const b = ctx.opts.base || targets().base; if (b) { const r = run('git', ['show', '-s', '--format=%ct', b], { timeout: 20e3 }); if (r.code === 0) t0 = Number(r.out.trim()) * 1000; }
  const LOG = path.join(mainCheckout(), '.claude', 'logs', 'migration-gate.jsonl');
  let text = ''; try { text = fs.readFileSync(LOG, 'utf8'); } catch { cannot('no log of the migration hook at ' + LOG); }
  return text.split('\n').filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter((o) => o && o.t >= t0);
};
function needBuild() { const b = targets().build || {}; if (!b.exe) cannot('not built: the Rust program is not built (targets.json build.exe is empty)'); if (!fs.existsSync(b.exe)) cannot('not built: ' + b.exe + ' does not exist'); return b; }
function cargoTests(pkg, filter) {
  needCargo(); needWorkspace();
  const r = run('cargo', ['test', '-p', pkg, '--locked', '--', filter], { cwd: RW, timeout: 1800e3 }), n = [...r.out.matchAll(/test result: \w+\. (\d+) passed; (\d+) failed/g)].reduce((a, m) => [a[0] + +m[1], a[1] + +m[2]], [0, 0]);
  return { value: 'exit ' + r.code + ', ' + n[0] + ' passed, ' + n[1] + ' failed for "' + filter + '"', pass: r.code === 0 && n[0] >= 1 && n[1] === 0 };
}
const hostileDir = (ctx) => { const d = ctx.opts.hostile || readJson(path.join(HERE, 'config.json'), {}).hostile || 'C:/rust-work/fixtures/hostile'; if (!fs.existsSync(path.join(d, 'fixture.json'))) cannot('no hostile fixture at ' + d + ' (make-fixture.mjs --hostile <dir> writes one)'); return d; };
const findKey = (o, k) => { if (!o || typeof o !== 'object') return undefined; if (k in o) return o[k]; for (const v of Object.values(o)) { const x = findKey(v, k); if (x !== undefined) return x; } return undefined; };
const withFixture = (ctx, dir) => ({ ...ctx, opts: { ...ctx.opts, fixture: dir } });
function runReader(ctx, dir) { const fx = fixtureOf(withFixture(ctx, dir)), cmd = readerCmd(ctx); return timeRun(fill(cmd, fx), [], { shell: true, env: { USERPROFILE: fx.home } }); }

// l2-checks-3: the element sets of FM-01.picture, once a process (FM-01.picture and FM-01.breakit share them in one run):
// js the frozen JavaScript sets (l2-baselines.mjs --sets, run B1), wasm the sets the Wasm build draws for the same frozen
// configurations (targets.json build.wasmLayoutCmd, l2-sets.mjs --pkg). Never today's tool live: it is not committed (F-08).
let setsMemo = null;
async function pictureSets() {
  if (setsMemo) return setsMemo;
  const b = targets().build || {}; if (!b.wasmLayoutCmd) cannot('not built: targets.json build.wasmLayoutCmd (reads {configs} on stdin, prints the element set of each configuration as JSON)');
  const { ORACLE } = await import('./l2-baselines.mjs'), { missingElements } = await import('./l2-sets.mjs'), file = path.join(ORACLE, 'l2-sets.json');
  const rec = readJson(file, null); if (!rec || !Array.isArray(rec.sets) || !Array.isArray(rec.configs) || rec.sets.length !== rec.configs.length) cannot('no frozen element lists at ' + file + ' (l2-baselines.mjs --sets, run B1)');
  const w = run(b.wasmLayoutCmd, [], { shell: true, input: JSON.stringify({ configs: rec.configs }) + '\n', timeout: 600e3 }); let c;
  try { c = JSON.parse(w.out.split('\n').find((l) => l.startsWith('['))); } catch { cannot('the Wasm layout printed no JSON (exit ' + w.code + ': ' + String(w.err || '').trim().split('\n').slice(-1)[0] + ')'); }
  if (!Array.isArray(c) || c.length !== rec.sets.length) cannot('the Wasm layout gave ' + (Array.isArray(c) ? c.length : 'no') + ' sets for ' + rec.sets.length + ' configurations');
  const L = await import('./l2-sets.mjs'), I = L.layoutInputs(), names = new Map((I.D.sessions || []).map((s) => ['s:' + s.id, s.name]));
  const opsOf = (i) => (rec.configs[i].data ? null : L.opsOfJsLayout(I.layoutPicture(I.D, I.cfgOf(rec.configs[i]), I.approx)));
  setsMemo = { js: rec.sets, wasm: c, missingElements, judge: { opsOf, nameOf: (k) => names.get(k), elementsOfOps: L.elementsOfOps, missingElements } };
  return setsMemo;
}

// fp-K9 (PLAN.md 9.6; owner: fp1-0011, "Yes, all 16": the baselines that freeze today's layout are remade after the approved
// SRS lines): the layout half of FM-01.picture. The approved design redraws some classes of the replay's layouts (views 1 to
// 3, Now and History). Each such class is retired from parity with the frozen JavaScript sets, with the SRS line that changes
// it, as fp-B7 retired the same classes in the picture crate's tests (rust/crates/picture/tests/RETIRED.md), and is judged by
// the property checks of judgeLayouts, whose expected values come from the replay's data or today's set, never from the Wasm
// output; what a set cannot hold (places) is judged where the table says. An element is retired only when every op of today's
// draw.js that draws it is in a retired class; every other element is judged against the frozen file as before. Which op
// draws an element is read from today's draw.js run again on the frozen configuration; a layout where that run does not give
// the frozen set exactly is judged on its whole frozen set. View 0's 16 layouts are already remade from the first-page oracle
// (fp-B2, first-page-data.mjs) and are judged against them whole, as before.
export const RETIRED = [
  { cls: 'texts of session boxes', of: (o) => o.op === 'text' && /^s:/.test(o.key || ''),
    srs: 'R-001 (box cards), N10 and N21 (a box grows with its name), R-092 (one status word)', judged: 'NameWhole and OneWord here; the words by C-090' },
  { cls: 'tree furniture', of: (o) => /^(tm|aw|op|band|bandt):/.test(o.key || '') || o.key === 'you',
    srs: 'R-001 (a normal tree at every level), R-009 (no rails), R-028 (History is the same layered tree)', judged: 'places by the picture tests ParentAbove, NoRails, NoOverlap (fp-B7); op: Answer and Stop by C-007 (R-024); tm: the margin by C-003, C-005, C-006 (R-028)' },
  { cls: 'the lines layer', of: (o) => o.op === 'line',
    srs: 'R-007 as changed (lines only for started, took over, a failure and the picked file\'s links), R-001', judged: 'FewerLines here (R-007 (a)); each line\'s kind by fp-B2\'s view-0 sets and the picture test StarterLines' },
];
const OLD_WORD = /^(working|quiet( \d+ min)?|ended( \d\d:\d\d)?|waits for you( · \d+ min)?|finished|abandoned|not known)$/;
const WORDS = STATUS_WORDS;                                   // R-092 as changed 2026-12-08 (owner: r58-1012): OneWord judges the screens' words
const normText = (t) => String(t).replace(/\s+/g, ' ').trim();
// js, wasm: the frozen and the Wasm sets; j: pictureSets().judge. Pure, so a planted case can be judged.
// The property checks, per replay layout (each from an SRS line of RETIRED):
//   NameWhole  a session box whose texts today show its name, whole or a first piece of it (cut or wrapped), shows the whole
//              name from the replay's data in its texts (N10, N21: never cut)
//   OneWord    a session box whose texts today hold a status word holds one of R-092's six words
//   FewerLines the layout's lines are no more than today's (R-007 (a)), counted by stroke as setOf counts them
//   Required   (fp-N4) a retired class frees an element's place, never its presence: an element of a retired class that the
//              approved picture draws in every one of its layouts (view 0's sets, the layouts with no ops of today's draw.js;
//              him at the root first, R-001) is required in the Wasm layout wherever the frozen layout drew it
export function judgeLayouts(js, wasm, j) {
  const kept = [], props = [], drift = [], retired = Object.fromEntries(RETIRED.map((r) => [r.cls, 0]));
  const opsAll = js.map((_, i) => j.opsOf(i)), pic = js.filter((_, i) => !opsAll[i]);
  const required = new Set(pic.length ? pic.reduce((a, s) => a.filter((e) => s.includes(e)), pic[0]) : []);
  js.forEach((set, i) => {
    const ops = opsAll[i];
    if (!ops) { kept.push(set); return; }
    const made = new Set(j.elementsOfOps(ops));
    if (made.size !== new Set(set).size || set.some((e) => !made.has(e))) { drift.push(i); kept.push(set); return; }
    const keep = new Set(j.elementsOfOps(ops.filter((o) => !RETIRED.some((r) => r.of(o))))), byCls = RETIRED.map((r) => new Set(j.elementsOfOps(ops.filter(r.of))));
    kept.push(set.filter((e) => keep.has(e)));
    for (const e of set) if (!keep.has(e)) { const n = byCls.findIndex((s) => s.has(e)); if (n >= 0) retired[RETIRED[n].cls]++; }
    const got = wasm[i] || [], have = new Set(got);
    for (const e of set) if (!keep.has(e) && required.has(e) && !have.has(e)) props.push(i + ': Required ' + e + ' (drawn in every layout of the approved picture) not drawn');
    const said =new Map(got.filter((x) => x.startsWith('text ')).map((x) => { const p = x.indexOf(' ', 5); return [x.slice(5, p), ' ' + x.slice(p + 1) + ' ']; }));
    const texts = new Map(); for (const o of ops) if (o.op === 'text' && /^s:/.test(o.key)) { if (!texts.has(o.key)) texts.set(o.key, []); texts.get(o.key).push(o.text); }
    for (const [k, ts] of texts) {
      const name = normText(j.nameOf(k) || ''), has = (w) => (said.get(k) || '').includes(' ' + w + ' ');
      const shown = name && ts.some((t) => { const p = normText(t.replace(/…$/, '')); return p.length >= Math.min(name.length, 4) && name.startsWith(p); });
      if (shown && !has(name)) props.push(i + ': NameWhole ' + k + ' "' + name + '" not whole in ' + JSON.stringify((said.get(k) || 'no text').trim().slice(0, 60)));
      if (ts.some((t) => OLD_WORD.test(normText(t))) && !WORDS.some(has)) props.push(i + ': OneWord ' + k + ' holds none of the six words');
    }
    const lines = (s) => s.filter((e) => /^line /.test(e) && !/^line any\|/.test(e)).length;
    if (lines(got) > lines(set)) props.push(i + ': FewerLines ' + lines(got) + ' lines, today ' + lines(set));
  });
  const miss = j.missingElements(kept, wasm), n = Object.values(retired).reduce((a, b) => a + b, 0);
  const text = miss.length + ' elements of the ' + js.length + ' frozen layouts missing in the Wasm ones' + (miss.length ? ' (' + miss.slice(0, 3).join('; ') + ')' : '') +
    '; ' + props.length + ' property checks fail' + (props.length ? ' (' + props.slice(0, 3).join('; ') + ')' : '') +
    '; retired from parity under fp1-0011: ' + n + ' (' + Object.entries(retired).map(([k, v]) => k + ' ' + v).join(', ') + ')' +
    (drift.length ? '; ' + drift.length + ' layouts judged whole (today\'s draw.js no longer gives their frozen set: ' + drift.slice(0, 5).join(', ') + ')' : '');
  return { miss, props, drift, retired, text, pass: !miss.length && !props.length };
}

// fp-B5 (PLAN 7.6, found by fp-B4): the 36 behaviour checks of FM-01.picture and FM-09.nonode are C-001, C-003 and C-004 of
// the fix group (shoot.mjs parts 1 and 3) and the remade C-002 of fp-page.mjs (the switch, Narrower, a click, Esc). Part 2 of
// the fix group (the old step buttons #l2 and #l3, which R-002 as approved removes) is no longer read.
export const FIX_PARTS = ['C-001', 'C-003', 'C-004'];
// f: judgeFix of the fix group's text; steps: the remade C-002's result. Pure, so the break-it run can plant a fault.
export function judgeBehaviour(f, steps) {
  const bad = FIX_PARTS.filter((k) => !(f && f[k] && f[k].pass)).map((k) => k + ' ' + ((f && f[k] && f[k].value) || 'did not run'));
  if (!(steps && steps.pass)) bad.push('C-002 ' + ((steps && steps.value) || 'did not run'));
  return { pass: !bad.length, text: bad.length ? 'fail (' + bad.slice(0, 2).join('; ') + ')' : 'pass' };
}
// env: added to the program's environment for both runs (FM-09.nonode: a PATH without node); the fix group and the drive share
// port 7419, so the drive's target is stopped before the fix group starts its own, and a target started with env is not kept
async function behaviourRun(ctx, env) {
  await stopTarget();
  const f = judgeFix((await (env ? fixRunWith(ctx, env) : fixRun(ctx))).text);
  try {
    if (env) await target(ctx, 'replay', env);   // replay() below takes this running target (same kind, alive)
    return judgeBehaviour(f, await FP_PAGE['C-002'](ctx));
  } finally { if (env) await stopTarget(); }
}

export const FM_BODIES = {
  'FM-01.picture': async (ctx) => {
    const { js: a, wasm: c, judge } = await pictureSets(), lay = judgeLayouts(a, c, judge);
    const b = await behaviourRun(ctx);
    return { value: lay.text + '; the 36 behaviour checks ' + b.text, pass: lay.pass && b.pass };
  },
  'FM-01.hooks': (ctx) => c051(ctx, { reasons: false }),
  'FM-01.breakit': async (ctx) => {
    const { today, build } = bothReads(ctx), clone = () => JSON.parse(JSON.stringify(build)), caught = [], missed = [];
    const tries = [['a session removed', (x) => { x.sessions = (x.sessions || []).slice(1); return (today.sessions || []).length > 0; }], ['an event removed', (x) => { const e = (today.events || [])[0]; if (!e) return false; const k = JSON.stringify(e), i = (x.events || []).findIndex((y) => JSON.stringify([y.session, y.part, y.result, y.ms]) === JSON.stringify([e.session, e.part, e.result, e.ms])); x.events.splice(i < 0 ? 0 : i, 1); void k; return true; }],
      ['a session value changed', (x) => { const s = (x.sessions || [])[0]; if (!s) return false; s.tag = String(s.tag) + '-changed'; return true; }], ['a wait removed', (x) => { if (!(today.waiting || []).length) return false; x.waiting = (x.waiting || []).slice(1); return true; }]];
    for (const [label, brk] of tries) { const x = clone(); if (!brk(x)) continue; const c = compareData(today, x); ((c.missing.length || waitDiff(today, x).length) ? caught : missed).push(label); }
    // l2-checks-3: at level 2 the picture's parity judgement, run once on the Wasm sets with one element removed (dropOne)
    // fp-K9: judged by FM-01.picture's own judgement (judgeLayouts: the parity half and the property checks together)
    if (ctx.level === 2) { const { js, wasm, judge } = await pictureSets(), { dropOne } = await import('./l2-page.mjs'), d = dropOne(wasm), fails = (s) => { const r = judgeLayouts(js, s, judge); return r.miss.length + r.props.length; }; ((d.dropped && fails(d.sets) > fails(wasm)) ? caught : missed).push('a picture element removed' + (d.dropped ? ' (' + d.dropped + ')' : ' (the Wasm sets are empty)')); }
    return { value: caught.length + ' breaks caught' + (missed.length ? ', missed: ' + missed.join(', ') : ''), pass: caught.length >= 2 && !missed.length };
  },
  'FM-04.cases': (ctx) => {
    const dirs = [fixtureOf(ctx).dir]; try { dirs.push(hostileDir(ctx)); } catch { /* the main fixture alone */ }
    const c = countCases(dirs), lack = Object.entries(c).filter(([, n]) => !n).map(([k]) => k);
    return { value: Object.entries(c).map(([k, n]) => k + ' ' + n).join(', '), pass: !lack.length };
  },
  'FM-05.refuse': (ctx) => {
    const t = run(process.execPath, [hookFile('migration-gate.test.mjs')], { cwd: mainCheckout(), timeout: 140e3 }), src = fs.readFileSync(hookFile('migration-gate.test.mjs'), 'utf8');
    const forms = ['git stash', 'reset --hard', 'checkout --', 'git clean', 'restore .', 'cargo clean'].filter((f) => !src.includes(f));
    const denied = logLines(ctx).filter((o) => o.decision === 'deny' && /FM-05/.test(String(o.why || o.rule || ''))).length;
    return { value: 'hook test exit ' + t.code + (forms.length ? ', forms not tested: ' + forms.join(', ') : ', every form tested') + '; ' + denied + ' refused in the step', pass: t.code === 0 && !forms.length };
  },
  'FM-06.loop': (ctx) => {
    const L = logLines(ctx), bad = [];
    for (const d of L.filter((o) => o.decision === 'deny' && /FM-06/.test(String(o.why || o.rule || '')))) if (L.some((o) => o.ev === 'cargo' && o.t > d.t && o.session === d.session && o.agent === d.agent)) bad.push((d.agent || d.session) + ' ran cargo after its refusal');
    return { value: bad.length + ' helpers went on after an FM-06 refusal' + (bad.length ? ' (' + bad.slice(0, 2).join('; ') + ')' : ''), pass: !bad.length };
  },
  'FM-07.class': (ctx) => {
    needWorkspace(); const L = logLines(ctx), envs = L.filter((o) => o.ev === 'cargo' && o.env).map((o) => o.t);
    let pre = 0; try { const p = JSON.parse(fs.readFileSync(process.env.MIGRATION_GATE_PREFLIGHT || 'C:/rust-work/preflight.json', 'utf8')); pre = p.pass === false ? 0 : (p.t || fs.statSync(process.env.MIGRATION_GATE_PREFLIGHT || 'C:/rust-work/preflight.json').mtimeMs); } catch { /* none */ }
    const rs = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { if (e.name === 'target') continue; const f = path.join(p, e.name); if (e.isDirectory()) go(f); else if (f.endsWith('.rs')) rs.push([f, fs.statSync(f).mtimeMs]); } }; go(RW);
    const inWin = rs.filter(([, m]) => envs.some((t) => m > t && (pre <= t || m < pre)));
    return { value: envs.length + ' environment errors; ' + inWin.length + ' .rs files changed before the preflight passed again', pass: !inWin.length };
  },
  'FM-08.reader': (ctx) => { const t = readerTimes(ctx, 5), a = median(t.today), b = median(t.build); return { value: 'Rust median ' + b + ' ms, JavaScript ' + a + ' ms', pass: b <= a }; },
  'FM-08.hooks': (ctx) => { const r = chainTimes(ctx, 'rust'), n = chainTimes(ctx, 'node'), worse = Object.keys(n).filter((g) => !r[g] || r[g].p95 > n[g].p95); return { value: worse.length + ' kinds with a higher Rust p95' + (worse.length ? ' (' + worse.slice(0, 3).map((g) => g + ' ' + (r[g] || {}).p95 + ' > ' + n[g].p95).join('; ') + ')' : ''), pass: !worse.length }; },
  'FM-09.nonode': async (ctx) => {
    needBuild(); const nodeDir = path.dirname(process.execPath).toLowerCase(), PATH = String(process.env.PATH).split(path.delimiter).filter((p) => p && path.resolve(p).toLowerCase() !== nodeDir && !fs.existsSync(path.join(p, 'node.exe'))).join(path.delimiter);
    const b = await behaviourRun(ctx, { PATH });
    const fx = fixtureOf(ctx), r = run(fill(readerCmd(ctx), fx), [], { shell: true, env: { PATH, USERPROFILE: fx.home }, timeout: 600e3 });
    return { value: 'behaviour ' + (b.pass ? 'passes' : b.text) + ', the reader exits ' + r.code + ' without node on the PATH', pass: b.pass && r.code === 0 };
  },
  'FM-09.install': () => {
    const b = targets().build || {}; if (!b.installedDir || !fs.existsSync(b.installedDir)) cannot('not built: no installed folder (targets.json build.installedDir)');
    const all = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else all.push(f); } }; go(b.installedDir);
    const page = new Set((b.pageFiles || []).map((x) => path.resolve(b.installedDir, x))), bad = all.filter((f) => f.endsWith('.mjs') || (f.endsWith('.js') && !page.has(path.resolve(f))));
    return { value: bad.length + ' .mjs or extra .js files' + (bad.length ? ' (' + bad.slice(0, 3).map((f) => path.basename(f)).join(', ') + ')' : ''), pass: !bad.length };
  },
  'FM-10.tail': () => cargoTests('server', 'tail_'),
  'FM-11.hostile': (ctx) => {
    const dir = hostileDir(ctx), c = withFixture(ctx, dir), { today, build } = bothReads(c), cmp = compareData(today, build);
    const r1 = runReader(ctx, dir), r2 = runReader(ctx, dir); let s1, s2; try { s1 = findKey(JSON.parse(r1.out), 'skipped'); s2 = findKey(JSON.parse(r2.out), 'skipped'); } catch { /* no JSON */ }
    return { value: cmp.missing.length + ' facts missing, exits ' + r1.code + ' and ' + r2.code + ', skipped ' + JSON.stringify(s1) + ' and ' + JSON.stringify(s2), pass: !cmp.missing.length && r1.code === 0 && r2.code === 0 && s1 !== undefined && JSON.stringify(s1) === JSON.stringify(s2) };
  },
  'FM-12.nopanic': (ctx) => {
    const r = runReader(ctx, hostileDir(ctx)), bad = /panicked at/.test(r.err) ? ['the reader'] : [], hb = (targets().build || {}).hookBin;
    if (hb) for (const name of hookNames()) for (const p of ['', '{', 'null', '[]', '{"hook_event_name":5}', '\u0000\u00ff']) { const x = timeRun(hb, [name], { input: p, timeout: 30e3 }); if (/panicked at/.test(x.err)) bad.push(name + ' on ' + JSON.stringify(p)); }
    return { value: bad.length + ' panics' + (bad.length ? ' (' + bad.slice(0, 3).join(', ') + ')' : '') + (hb ? '' : '; the hooks program is not built (level 3)'), pass: !bad.length };
  },
  'FM-14.load': async (ctx) => {
    // l2-fin-checks (owner r58-0055): run.mjs loads baseline.json only for the page checks (pageTodo), so this failure-mode
    // check found "no value" even with one there; it loads it the same way here
    if (ctx.baseline === undefined) { ctx.baselineFile = ctx.opts['baseline-file'] || path.join(HERE, 'baseline.json'); ctx.baseline = readJson(ctx.baselineFile, null); }
    const b = base(ctx, 'C-041'), r = await feedDelays(ctx, { duringRead: true }); if (r.p95Pg === null) return { value: 'a line never reached the page during the read', pass: false }; 
    // l2-fin-checks (owner r58-0055): C-041's baseline measure is { a: five worst times to the event, b: five worst times to the
    // page }; the floor is the slowest of b (C-041's floor b). Before, the list itself was compared with a number: never true.
    const fl = Array.isArray(b.b) && b.b.length && b.b.every(Number.isFinite) ? Math.max(...b.b) : NaN;
    if (!Number.isFinite(fl)) cannot('no baseline: C-041 in baseline.json has no five times to the page (its b)');
    return { value: 'p95 to the page during a read step ' + r.p95Pg + ' ms (floor ' + fl + ', the slowest of the five times to the page of today in the baseline)', pass: r.p95Pg <= fl };
  },
  // l2-checks-3: the page's samples judged in node (l2-page.mjs); the glue's own count of its worst frame is not the verdict
  'FM-15.calls': async (ctx) => { needBuild(); const { fm15calls } = await import('./l2-page.mjs'); return fm15calls(ctx); },
  'FM-19.guard': async (ctx) => {
    const s = await target(ctx, 'replay'), fr = (await fileRefusals(s.origin)).filter((g) => ['..', 'C:/Windows', '.git/config'].includes(g.label)), sr = (await siteRefusals(s.origin)).filter((g) => g.label === 'Sec-Fetch-Site');
    const big = 'docs/program/monitor/round9/tool/data/links.json', size = fs.statSync(path.join(ROOT, big)).size; let shown = size; try { const j = await (await fetch(s.origin + '/file?path=' + encodeURIComponent(big))).json(); shown = j.ok ? (j.text || '').length : 0; } catch { shown = 0; }
    const all = [...fr, ...sr, { label: 'over 300 KB', refused: shown < size && shown <= 300000 }], ok = all.filter((g) => g.refused).length;
    return { value: ok + ' of 5 refused' + (ok < 5 ? ' (' + all.filter((g) => !g.refused).map((g) => g.label).join(', ') + ')' : ''), pass: ok === 5 };
  },
  'FM-19.bind': async (ctx) => {
    await target(ctx, 'replay'); const r = run('netstat', ['-ano'], { timeout: 60e3 });
    const ls = r.out.split('\n').filter((l) => /LISTENING/.test(l)).map((l) => l.trim().split(/\s+/)[1]).filter((a) => /:7419$/.test(a)), wide = ls.filter((a) => !/^(127\.0\.0\.1|\[::1\]):7419$/.test(a));
    return { value: (ls.length ? ls.join(', ') : 'nothing') + ' listens on 7419', pass: ls.length > 0 && !wide.length };
  },
  'FM-20.ready': async (ctx) => {
    needBuild(); const s = await target(ctx, 'replay'), d = await openEdge(); await d.send('Page.navigate', { url: s.url }); const t = await until(() => d.js('window.__wasmReady===true').catch(() => false), 2000, 50);
    return { value: t === null ? 'window.__wasmReady not true within 2 s' : 'ready after ' + t + ' ms', pass: t !== null };
  },
  'FM-21.where': (ctx) => {
    const dir = hostileDir(ctx), bl = (readJson(path.join(dir, 'fixture.json')) || {}).badLine; if (!bl) cannot('the hostile fixture names no bad line (fixture.json badLine)');
    const r = runReader(ctx, dir), text = r.out + '\n' + r.err, named = text.includes(path.basename(bl.file)) && new RegExp('(line|:)\\s*' + bl.line + '\\b').test(text); let sk; try { sk = findKey(JSON.parse(r.out), 'skipped'); } catch { /* no JSON */ }
    return { value: (named ? 'the bad line is named' : 'the bad line ' + path.basename(bl.file) + ':' + bl.line + ' is not named') + ', skipped ' + JSON.stringify(sk), pass: named && sk !== undefined };
  },
  'FM-22.table': () => cargoTests('reader', 'paths_'),
  'FM-23.held': (ctx) => {
    const cmd = readerCmd(ctx), fx = fixtureOf(ctx), dir = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-held-')); fs.cpSync(fx.dir, dir, { recursive: true });
    const tr = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else if (f.endsWith('.jsonl')) tr.push(f); } }; go(path.join(dir, 'home')); if (!tr.length) cannot('the fixture has no transcript');
    const holder = spawn(process.execPath, ['-e', 'const fs=require("fs");const fd=fs.openSync(process.argv[1],"a");setInterval(()=>{},1000);setTimeout(()=>process.exit(0),120000)', tr[0]], { stdio: 'ignore' });
    const codes = []; for (let i = 0; i < 3; i++) { const r = timeRun(fill(cmd, { ...fixtureOf(withFixture(ctx, dir)) }), [], { shell: true }); let ok = r.code === 0; try { JSON.parse(r.out); } catch { ok = false; } codes.push(ok ? 'ok' : 'exit ' + r.code); }
    holder.kill(); fs.rmSync(dir, { recursive: true, force: true });
    return { value: 'reads with the file held open: ' + codes.join(', '), pass: codes.every((c) => c === 'ok') };
  },
  'FM-26.size': () => {
    const b = needBuild(), files = [b.exe]; const fd = b.frontDir && fs.existsSync(b.frontDir) ? b.frontDir : null; const page = [];
    if (fd) { const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else page.push(f); } }; go(fd); }
    const sizes = {}; for (const f of files.concat(page.filter((x) => x.endsWith('.wasm')))) { const buf = fs.readFileSync(f); sizes[path.basename(f)] = { bytes: buf.length, gzip: zlib.gzipSync(buf).length }; }
    const pageBytes = page.filter((f) => /\.(html?|js|mjs|wasm|css)$/.test(f)).reduce((n, f) => n + fs.statSync(f).size, 0);
    // l2-fin-checks (owner r58-0055): budgets.json is protected (FM-02.hash), so a run only reads its cap there and writes the
    // measured sizes to work/sizes.json, the run's output; before, this line added a sizes entry to budgets.json and the next
    // FM-02.hash failed on it.
    const bj = readJson(path.join(HERE, 'budgets.json'), {}), commit = run('git', ['rev-parse', '--short', 'HEAD'], { timeout: 20e3 }).out.trim();
    const sf = path.join(HERE, 'work', 'sizes.json'), sj = readJson(sf, {}); sj[commit] = { at: new Date().toISOString(), files: sizes, page: pageBytes }; fs.mkdirSync(path.dirname(sf), { recursive: true }); fs.writeFileSync(sf, JSON.stringify(sj, null, 1));
    // l2-fix-fm-scans (owner r58-0054, item d): the cap is budgets.json sizeCap.bytes, computed from the floor it protects
    // (its basis beside it); the 500,000 of before had no source (facts/F1-F3.md). Measured against it: the program plus its page.
    const cap = (bj.sizeCap || {}).bytes; if (!Number.isFinite(cap)) cannot('no size cap: budgets.json sizeCap.bytes (with its basis) is missing');
    const total = sizes[path.basename(b.exe)].bytes + pageBytes;
    return { value: Object.entries(sizes).map(([k, v]) => k + ' ' + v.bytes + ' (' + v.gzip + ' gzip)').join(', ') + '; the page ' + (fd ? pageBytes + ' bytes; program and page ' + total + ' of the cap ' + cap : 'not given (targets.json build.frontDir)'), pass: !!fd && total <= cap };
  },
  'FM-27.count': (ctx) => {
    needWorkspace(); const L = logLines(ctx).filter((o) => o.ev === 'cargo' && o.sub === 'build'), by = {}; for (const o of L) by[o.caller || o.agent || o.session] = (by[o.caller || o.agent || o.session] || 0) + 1;
    const first = (readJson(path.join(HERE, 'budgets.json'), {}) || {}).firstCleanBuildMs;
    return { value: L.length + ' cargo build runs (' + Object.entries(by).map(([k, n]) => k.slice(-8) + ' ' + n).join(', ') + '); first clean build ' + (first ? first + ' ms' : 'not recorded (budgets.json firstCleanBuildMs)'), pass: !!first };
  },
  'FM-28.pipe': (ctx) => {
    const hb = (targets().build || {}).hookBin; if (!hb) cannot('not built: HOOK_BIN (targets.json build.hookBin)'); let list = []; try { list = corpus(ctx).slice(0, 20); } catch { list = [{ text: '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"echo"}}' }]; }
    const bad = [];
    return (async () => {
      for (const name of hookNames()) for (const p of list.slice(0, 3)) {
        const open = decisionOf(timeRun(hb, [name], { input: p.text, timeout: 30e3 }));
        const closed = await new Promise((r) => { const c = spawn(hb, [name], { stdio: ['pipe', 'pipe', 'pipe'] }); let err = ''; c.stdout.destroy(); c.stderr.on('data', (x) => { err += x; }); c.on('error', () => r({ code: -1, err })); c.on('close', (code) => r({ code, err })); c.stdin.end(p.text); });
        if (closed.code !== open.code || /panicked at/.test(closed.err)) bad.push(name + ': exit ' + closed.code + ' (open ' + open.code + ')' + (/panicked at/.test(closed.err) ? ', panicked' : ''));
      }
      return { value: bad.length + ' hooks fail with stdout closed' + (bad.length ? ' (' + bad.slice(0, 3).join('; ') + ')' : ''), pass: !bad.length };
    })();
  },
  // l2-checks-3: the check grows the memory itself and compares the two draw lists in node (l2-page.mjs), not __tool.growTest
  'FM-29.grow': async (ctx) => { needBuild(); const { fm29grow } = await import('./l2-page.mjs'); return fm29grow(ctx); },
  'FM-30.errors': async (ctx) => {
    needBuild(); const d = await replay(ctx); const n0 = d.consoleLines.filter((l) => /unreachable/.test(l)).length;
    const r = await d.js('(function(){var w=window.__wasm;if(!w)return null;var out=[];Object.keys(w).forEach(function(k){if(typeof w[k]!=="function"||k==="memory")return;[[],[null],["{"],[-1],[1e308],[{}]].forEach(function(a){try{w[k].apply(null,a)}catch(e){if(/unreachable/.test(String(e)))out.push(k)}})});return out})()');
    if (r === null) return { value: 'the page exposes no Wasm exports (window.__wasm)', pass: false };
    const n = d.consoleLines.filter((l) => /unreachable/.test(l)).length;
    return { value: r.length + ' exports trapped on malformed input' + (r.length ? ' (' + [...new Set(r)].slice(0, 3).join(', ') + ')' : '') + ', ' + n + ' "unreachable" in the console', pass: !r.length && n === 0 && n0 === 0 };
  },
  'FM-33.port': async (ctx) => {
    const b = needBuild(); if (!b.debugPort) cannot('not built: targets.json build.debugPort (the WebView2 debugging port the program is started with)');
    const env = { WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=' + b.debugPort };
    // step 0.4 (folded, coordinator's item): the program's page is the one its WebView2 debugging port lists on 127.0.0.1
    const pageOf = async () => { try { const list = await (await fetch('http://127.0.0.1:' + b.debugPort + '/json/list', { signal: AbortSignal.timeout(2000) })).json(); return list.find((x) => x.type === 'page' && /^http:\/\/127\.0\.0\.1:\d+\//.test(x.url)) || null; } catch { return null; } };
    const evalIn = async (expr) => { const p = await pageOf(); if (!p) return null; const ws = new WebSocket(p.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; }); const v = await new Promise((r) => { setTimeout(() => r(null), 10e3); ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.id === 1) r(m.result && m.result.result ? m.result.result.value : null); }; ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: expr, returnByValue: true } })); }); ws.close(); return v; };
    // run 1, 7419 free: the program on its own port; a setting is written in its window
    await target(ctx, 'replay', env); await sleep(3000); const set1 = await evalIn('localStorage.setItem("__checks_kept","yes"),1').catch(() => null); await stopTarget();
    if (set1 !== 1) return { value: 'run 1 (7419 free): the setting could not be written in the window', pass: false };
    // run 2, 7419 held by a silent listener. Before, this start went through target(), which waited 30 s for an answer on
    // build.pageUrl (7419: the check's own listener) and then killed the program. Now the program is started here and the check
    // waits up to 30 s for its debugging port to list a page on 127.0.0.1, and reads the page's address from that list
    const hold = net.createServer(() => {});
    try { await new Promise((r, j) => { hold.once('error', j); hold.listen(7419, '127.0.0.1', r); }); } catch (e) { cannot('port 7419 could not be held for the check (' + (e.code || e.message) + '): stop what runs on it first'); }
    let v = null, seen = null, p = null;
    try {
      p = spawn(b.exe, b.args || [], { env: { ...process.env, ...(b.env || {}), ...env }, stdio: 'ignore', windowsHide: true });
      for (const end = Date.now() + 30e3; Date.now() < end && !seen && p.exitCode === null;) { seen = await pageOf(); if (!seen) await sleep(500); }
      if (seen) { await sleep(3000); v = await evalIn('JSON.stringify({href:location.href,tool:!!(window.__tool&&window.__tool.state),kept:localStorage.getItem("__checks_kept")})').catch(() => null); }
    } finally { if (p && p.exitCode === null) spawnSync('taskkill', ['/PID', String(p.pid), '/T', '/F'], { windowsHide: true }); hold.close(); }
    const o = v ? JSON.parse(v) : {}, port = o.href ? new URL(o.href).port : '';
    return { value: v ? 'with 7419 taken: page at ' + o.href + ', drawn ' + o.tool + ', setting ' + o.kept : 'the window could not be reached with 7419 taken' + (seen ? ' (listed ' + seen.url + ')' : p && p.exitCode !== null ? ' (the program exited, code ' + p.exitCode + ')' : ''), pass: !!(o.tool && o.kept === 'yes' && /^http:\/\/127\.0\.0\.1:\d+\//.test(o.href || '') && port !== '7419') };
  },
};
function hookNames() { const s = fs.readFileSync(path.join(ROOT, '.claude', 'settings.json'), 'utf8'); return [...new Set([...s.matchAll(/hooks\/([a-z-]+)\.mjs/g)].map((m) => m[1]))]; }
