#!/usr/bin/env node
// Self-test of analyse.mjs on synthetic records. It makes its own fixtures (kept in analysis/fixtures/) and checks:
// the numerics against known values, the exact sign-flip test against counted outcomes, one set where the true
// difference is zero (must come out "not shown"), one where it is large (must come out shown), the counting of tokens once
// per message id, the fill and summary detection, a copy's first call. Run: node selftest.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { signFlip, flipInterval, tQuantile, reading, run, slope, shareOf } from './analyse.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
let failed = 0, passed = 0;
const ok = (cond, msg) => { if (cond) passed++; else { failed++; console.log('FAIL: ' + msg); } };
const near = (a, b, tol, msg) => ok(Math.abs(a - b) <= tol, `${msg}: got ${a}, want ${b}`);

// ---- seeded random ----
function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const randn = (r) => Math.sqrt(-2 * Math.log(1 - r())) * Math.cos(2 * Math.PI * r());

// ---- 1. numerics ----
near(tQuantile(0.975, 5), 2.5706, 1e-3, 't 0.975 at 5 df');
near(tQuantile(0.95, 5), 2.0150, 1e-3, 't 0.95 at 5 df');
near(tQuantile(0.8, 5), 0.9195, 1e-3, 't 0.8 at 5 df');
near(tQuantile(0.95, 1000), 1.6464, 2e-3, 't 0.95 at 1000 df');
near(slope([0, 1, 2], [1, 2, 4]), 1.5, 1e-12, 'slope');

// ---- 2. the exact test is a count ----
let s = signFlip([1, 1, 1, 1, 1]);
ok(s.outcomes === 32 && s.k1 === 1 && s.p1 === 1 / 32, 'five equal positives: 1 of 32 outcomes');
s = signFlip([1, 1, 1, 1, 1, 1]);
ok(s.k1 === 1 && s.outcomes === 64 && s.p1 === 1 / 64, 'six equal positives: 1 of 64');
s = signFlip([1, -1]);
ok(s.k1 === 3 && s.outcomes === 4 && s.p1 === 0.75 && s.k2 === 4, 'one up one down');
s = signFlip([3, 1, -2]); // outcomes sums: 6,2,0(?)... counted by hand below
{ // by hand: totals of +-3 +-1 +-2... d=[3,1,-2], total 2; all eight sums: 2,6,-2,... compute directly
  let k = 0;
  for (const a of [1, -1]) for (const b of [1, -1]) for (const c of [1, -1]) if (a * 3 + b * 1 + c * -2 >= 2) k++;
  ok(s.k1 === k, `by-hand count ${k} equals program count ${s.k1}`);
}
ok(!reading([0.1, 0.2, 0.15, 0.3, 0.05], 0.05).canReject === false, 'five donors can reject at 0.05 (1/32 < 0.05)');
ok(reading([0.1, 0.2, 0.15, 0.3], 0.05).canReject === false, 'four donors cannot reject at 0.05 (1/16)');
ok(reading([0.1, 0.2, 0.15, 0.3], 0.05).shown === false, 'four positive donors: not shown');
// the exact interval: with six donors it is inside the data range and holds the median-like centre
{
  const d = [0.3, 0.1, 0.2, 0.25, 0.15, 0.05];
  const c = flipInterval(d, 0.1);
  ok(c && c.lo > 0 && c.hi < 0.3, `exact 90% interval of six positive donors excludes zero: ${JSON.stringify(c)}`);
  const c2 = flipInterval([0.3, -0.2, 0.25, -0.1, 0.15, 0.05], 0.1);
  ok(c2.lo < 0 && c2.hi > 0, 'mixed signs: interval holds zero');
  const c3 = flipInterval([0.1, 0.2, 0.3], 0.1);
  ok(c3.lo === -Infinity && c3.hi === Infinity, 'three donors: the exact test rejects no shift, the interval is unbounded');
}
// level: under a true difference of zero the test shows rarely, and the exact 90% interval covers zero about 90 % or more
{
  const r = rng(11);
  let shown = 0, cover = 0, N = 1500;
  for (let i = 0; i < N; i++) {
    const d = Array.from({ length: 6 }, () => randn(r) * 0.1);
    const rd = reading(d, 0.05);
    if (rd.shown) shown++;
    const ci = flipInterval(d, 0.1);
    if (ci.lo <= 0 && ci.hi >= 0) cover++;
  }
  ok(shown / N <= 0.06, `false 'shown' rate under no difference ${shown / N} (level 0.05)`);
  ok(cover / N >= 0.88, `coverage of the exact 90% interval under no difference ${cover / N}`);
  console.log(`  (level check: shown ${shown}/${N}; interval covers zero ${cover}/${N})`);
}

// ---- 3. fixtures ----
const KINDN = { works: 6, rules: 4, current: 2, nobreak: 6, report: 1 };
function build(name, probs, seed) {
  const root = path.join(here, 'fixtures', name);
  fs.rmSync(root, { recursive: true, force: true });
  const r = rng(seed);
  const steps = Array.from({ length: 21 }, (_, i) => 's' + String(i + 1).padStart(2, '0'));
  const pointSteps = new Set(['s06', 's09', 's12', 's15', 's18', 's21']);
  let clock = Date.UTC(2026, 11, 11, 4, 0, 0), msg = 0, expectedTokens = 0;
  const stamp = () => new Date((clock += 1000)).toISOString();
  const orders = ['ABC', 'BCA', 'CAB'];
  for (let g = 0; g < 6; g++) {
    const donor = 'd' + (g + 1), job = g < 3 ? 'jobA' : 'jobB', order = orders[g % 3];
    const dd = path.join(root, 'runs', donor);
    fs.mkdirSync(dd, { recursive: true });
    const stepsL = [], callsL = [];
    const u = randn(r) * 0.04; // a donor's own level, shared by all its futures
    const mkCalls = (step, future, copy, n, startWin, mode) => {
      let win = startWin;
      for (let k = 0; k < n; k++) {
        let c;
        const id = `${donor}-m${++msg}`;
        if (mode === 'summary' && k === 0) c = { input: 3, cache_creation: 0, cache_read: win, output: 3000 };
        else if (mode === 'summary' && k === 1) { c = { input: 3, cache_creation: 30000, cache_read: 0, output: 300 }; win = 30000; }
        else if (mode === 'fresh' && k === 0) { c = { input: 3, cache_creation: 15000, cache_read: 0, output: 300 }; win = 15000; }
        else if (mode === 'empty' && k === 0) { c = { input: 3, cache_creation: 3000, cache_read: 0, output: 300 }; win = 3000; }
        else if (win + 2003 > 368000) { c = { input: 3, cache_creation: 30000, cache_read: 0, output: 300 }; win = 30000; } // the platform compacts
        else { c = { input: 3, cache_creation: 2000, cache_read: win, output: 400 }; win += 2003; }
        const rec = { donor, step, future, copy, session_id: `${donor}-${future}-${copy}`, message_id: id, model: 'claude-opus-5-5', ...c, time: stamp() };
        callsL.push(rec);
        expectedTokens += c.input + c.cache_creation + c.cache_read + c.output;
        if (g === 0 && step === 's02' && k === 3) callsL.push({ ...rec }); // a repeated message id: must be counted once
        if (mode === 'summary' && k === 1) win = 30000;
        if (mode === 'summary' && k >= 2) { /* continues */ }
      }
      return win;
    };
    let win = 0;
    const third = (st) => { const rk = steps.indexOf(st) - 3; return rk < 0 ? null : Math.min(2, Math.floor(rk / 6)); };
    const judgeWrite = (step, future, copy) => {
      const t = third(step) ?? 0;
      const p = probs[future][t];
      const kinds = {};
      for (const [k, n] of Object.entries(KINDN)) {
        let pk = p;
        if (future === 'empty' && (k === 'rules' || k === 'current')) pk = probs.emptyRules;
        pk = Math.min(1, Math.max(0, pk + u));
        let failed = 0;
        for (let i = 0; i < n; i++) if (r() < pk) failed++;
        kinds[k] = { n, failed };
      }
      const ds = shareOf({ kinds });
      const jd = path.join(root, 'judge', donor, step);
      fs.mkdirSync(jd, { recursive: true });
      fs.writeFileSync(path.join(jd, `${future}-${copy}.json`), JSON.stringify({ donor, step, future, copy, checks: [], kinds, defect_share: ds, leak_hits: [] }));
    };
    for (const st of steps) {
      const isPoint = pointSteps.has(st);
      const started = stamp();
      const startWin = win;
      if (isPoint) {
        for (const [fut, nc] of [['summary', 2], ['fresh', 2], ['empty', 1]]) {
          for (let c = 0; c < nc; c++) {
            const s0 = stamp();
            mkCalls(st, fut, c, fut === 'summary' ? 6 : 8, startWin, fut);
            stepsL.push({ donor, job, order, step: st, point: 'p' + st, future: fut, copy: c, session_id: `${donor}-${fut}-${c}`, started: s0, ended: stamp(), base_sha: 'a', head_sha: 'b', turn_end: 'end_turn', transcript: 't', transcript_sha256: 'x', work_snapshot: 'w', report_file: 'r' });
            judgeWrite(st, fut, c);
          }
        }
      }
      win = mkCalls(st, 'stay', 0, 12, startWin, 'stay');
      stepsL.push({ donor, job, order, step: st, point: isPoint ? 'p' + st : null, future: 'stay', copy: 0, session_id: `${donor}-stay`, started, ended: stamp(), base_sha: 'a', head_sha: 'b', turn_end: 'end_turn', transcript: 't', transcript_sha256: 'x', work_snapshot: 'w', report_file: 'r' });
      judgeWrite(st, 'stay', 0);
    }
    fs.writeFileSync(path.join(dd, 'manifest.json'), JSON.stringify({ model: 'claude-opus-5-5', synthetic: true }));
    fs.writeFileSync(path.join(dd, 'steps.jsonl'), stepsL.map((x) => JSON.stringify(x)).join('\n') + '\n');
    fs.writeFileSync(path.join(dd, 'calls.jsonl'), callsL.map((x) => JSON.stringify(x)).join('\n') + '\n');
  }
  return { root, expectedTokens };
}

// stay, summary, fresh by third; empty's rules and current
const NULLP = { stay: [0.15, 0.15, 0.15], summary: [0.15, 0.15, 0.15], fresh: [0.15, 0.15, 0.15], empty: [0.15, 0.15, 0.15], emptyRules: 0.75 };
const LARGEP = { stay: [0.08, 0.2, 0.5], summary: [0.08, 0.2, 0.35], fresh: [0.08, 0.08, 0.08], empty: [0.3, 0.4, 0.5], emptyRules: 0.85 };

const nullSet = build('null', NULLP, 7);
const largeSet = build('large', LARGEP, 8);

// ---- 4. shake-down counts ----
{
  const text = run(['--root', nullSet.root, '--mode', 'shakedown']);
  const m = /Whole shake-down, every call once per message id: ([\d ]+) tokens/.exec(text);
  const got = m ? Number(m[1].replace(/ /g, '')) : NaN;
  ok(got === nullSet.expectedTokens, `tokens counted once per message id: got ${got}, expected ${nullSet.expectedTokens}`);
  ok(/repeated message ids dropped 1\b/.test(text), 'the one repeated message id was dropped');
  ok(/summaries behind the window at the end: 1\b/.test(text), 'one summary behind the donor window at the end (one platform compaction placed in the fixture)');
  ok(/fresh-0 \| 0 \| 15 000 \| 3 \| 0\.000/.test(text), 'a fresh copy\'s first call reads no cache');
  ok(/summary-0 \| (\d+ )*\d+ \| 0 \| 3 \| 1\.000/.test(text), 'a summary copy\'s first call is all cache read');
  ok(/started and without a judge result .*: none/.test(text), 'every started copy has a judge result');
    ok(!/no effect|no difference|\b(is|are) the same\b/i.test(text), 'shake-down text never says the same / no effect');
}

// ---- 5. campaign, the true difference is zero ----
{
  const fin = run(['--root', nullSet.root, '--mode', 'campaign', '--look', 'final']);
  ok(/stay less fresh, late: 6 donors/.test(fin), 'null: six donors in the main comparison');
  const main = /stay less fresh, late: .*?\*\*(SHOWN above zero|not shown)\*\*/.exec(fin);
  ok(main && main[1] === 'not shown', `null: main comparison is not shown (got ${main && main[1]})`);
  ok(/\(the interval holds zero\)/.test(fin), 'null: says the interval holds zero');
  ok(!/no effect|no difference|\b(is|are) the same\b/i.test(fin), 'null: never says the same / no effect');
  ok(!/The switch pays/.test(fin), 'null: does not say the switch pays');
  ok(/1\/64 = 0\.016|= \d\/64/.test(fin) || /\/64 =/.test(fin), 'null: exact test counted out of 64 outcomes');
  const first = run(['--root', nullSet.root, '--mode', 'campaign', '--look', 'first']);
  ok(!/main comparison/i.test(first.replace(/D9 point 5[^\n]*/g, '')) , 'first look prints no main comparison');
  ok(/The spread between donors/.test(first) && /six donors show a paired difference of about/.test(first), 'first look prints the spread and what six show');
  let threw = false;
  try { run(['--root', nullSet.root, '--mode', 'campaign']); } catch { threw = true; }
  ok(threw, 'campaign mode without --look is refused');
}

// ---- 6. campaign, a large true difference ----
{
  const fin = run(['--root', largeSet.root, '--mode', 'campaign', '--look', 'final']);
  const g = (re) => { const m = re.exec(fin); return m && m[1]; };
  ok(g(/stay less fresh, late: .*?\*\*(SHOWN above zero|not shown)\*\*/) === 'SHOWN above zero', 'large: main comparison shown');
  ok(g(/\(iv\) empty less fresh, all points: .*?\*\*(SHOWN above zero|not shown)\*\*/) === 'SHOWN above zero', 'large: instrument shown');
  ok(g(/\(i\) stay: .*?\*\*(SHOWN above zero|not shown)\*\*/) === 'SHOWN above zero', 'large: (i) stay worsens, shown');
  ok(g(/\(ii\) stay less fresh: .*?\*\*(SHOWN above zero|not shown)\*\*/) === 'SHOWN above zero', 'large: (ii) shown');
  ok(/1\/64 = 0\.016/.test(fin), 'large: all six donors agree in sign, p = 1/64');
  ok(/The switch pays/.test(fin), 'large: the rule reads "the switch pays"');
  ok(/earliest third in which stay less fresh is shown above zero: [23]/.test(fin), 'large: where it turns positive is a later third');
}

console.log(`${passed} passed, ${failed} failed`);
process.exit(failed ? 1 : 0);
