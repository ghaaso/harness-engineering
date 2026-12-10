#!/usr/bin/env node
// The tester's analysis program (plan D2, D4, D6, D8, D9, D10, D12, D13). Node, no dependencies, no network.
// It reads the runner's and the judge's records as INTERFACES.md sets them and prints a markdown file from them alone.
//
//   node analyse.mjs --root C:/ctt-runs/stage0 --mode shakedown [--out file.md]
//   node analyse.mjs --root C:/ctt-runs/<campaign> --mode campaign --look first|final [--out file.md]
//
// Options: --foundation 3 (steps before the first feature), --per-third 6 (features in a third), --alpha 0.05.
// Rules kept here: the donor is the unit (T-4); tokens are counted and decide nothing (T-1, D2 point 4); a difference whose
// interval holds zero is printed "not shown" and never as sameness (D9 point 4); nothing is dropped after results are seen
// (D10): every started donor and copy is read in the future it was started in, a copy without a result is listed.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { pathToFileURL } from 'node:url';

export const KINDS = ['works', 'rules', 'current', 'nobreak', 'report'];
export const FUTURES = ['stay', 'summary', 'fresh', 'empty'];
const EPS = 1e-9;

// ---------- small numerics ----------
export const mean = (a) => (a.length ? a.reduce((s, x) => s + x, 0) / a.length : NaN);
export const sd = (a) => {
  if (a.length < 2) return NaN;
  const m = mean(a);
  return Math.sqrt(a.reduce((s, x) => s + (x - m) ** 2, 0) / (a.length - 1));
};
const f3 = (x) => (Number.isFinite(x) ? x.toFixed(3) : x === Infinity ? '+inf' : x === -Infinity ? '-inf' : 'n/a');
const f1 = (x) => (Number.isFinite(x) ? x.toFixed(1) : 'n/a');
const int = (x) => (Number.isFinite(x) ? Math.round(x).toLocaleString('en-US').replace(/,/g, ' ') : 'n/a');

function lgamma(x) {
  const c = [76.18009172947146, -86.50532032941677, 24.01409824083091, -1.231739572450155, 0.1208650973866179e-2, -0.5395239384953e-5];
  let y = x, t = x + 5.5;
  t -= (x + 0.5) * Math.log(t);
  let s = 1.000000000190015;
  for (const cj of c) s += cj / ++y;
  return -t + Math.log((2.5066282746310005 * s) / x);
}
function betacf(a, b, x) {
  const FPMIN = 1e-300;
  let qab = a + b, qap = a + 1, qam = a - 1, c = 1, d = 1 - (qab * x) / qap;
  if (Math.abs(d) < FPMIN) d = FPMIN;
  d = 1 / d;
  let h = d;
  for (let m = 1; m <= 300; m++) {
    const m2 = 2 * m;
    let aa = (m * (b - m) * x) / ((qam + m2) * (a + m2));
    d = 1 + aa * d; if (Math.abs(d) < FPMIN) d = FPMIN;
    c = 1 + aa / c; if (Math.abs(c) < FPMIN) c = FPMIN;
    d = 1 / d; h *= d * c;
    aa = (-(a + m) * (qab + m) * x) / ((a + m2) * (qap + m2));
    d = 1 + aa * d; if (Math.abs(d) < FPMIN) d = FPMIN;
    c = 1 + aa / c; if (Math.abs(c) < FPMIN) c = FPMIN;
    d = 1 / d;
    const del = d * c; h *= del;
    if (Math.abs(del - 1) < 3e-14) break;
  }
  return h;
}
function betaI(x, a, b) {
  if (x <= 0) return 0;
  if (x >= 1) return 1;
  const bt = Math.exp(lgamma(a + b) - lgamma(a) - lgamma(b) + a * Math.log(x) + b * Math.log(1 - x));
  return x < (a + 1) / (a + b + 2) ? (bt * betacf(a, b, x)) / a : 1 - (bt * betacf(b, a, 1 - x)) / b;
}
export function tCdf(t, df) {
  const x = df / (df + t * t);
  const i = betaI(x, df / 2, 0.5);
  return t > 0 ? 1 - i / 2 : i / 2;
}
// the p-quantile of Student's t with df degrees of freedom
export function tQuantile(p, df) {
  if (p === 0.5) return 0;
  if (p < 0.5) return -tQuantile(1 - p, df);
  let lo = 0, hi = 1e4;
  for (let i = 0; i < 200; i++) {
    const mid = (lo + hi) / 2;
    if (tCdf(mid, df) < p) lo = mid; else hi = mid;
  }
  return (lo + hi) / 2;
}

// ---------- the exact sign-flip test over donors (D8 point 2; I 4.5): all 2^G outcomes counted ----------
export function flipSums(d) {
  if (d.length > 22) throw new Error('more than 22 donors: enumeration not run (2^G too large)');
  let sums = new Float64Array([0]);
  for (const x of d) {
    const next = new Float64Array(sums.length * 2);
    for (let i = 0; i < sums.length; i++) { next[2 * i] = sums[i] + x; next[2 * i + 1] = sums[i] - x; }
    sums = next;
  }
  return sums;
}
// one-sided (alternative: the true shift is above zero) and two-sided p, with the counts
export function signFlip(d) {
  const G = d.length, total = d.reduce((s, x) => s + x, 0);
  const tol = EPS * Math.max(1, ...d.map(Math.abs)) * Math.max(1, G);
  const sums = flipSums(d);
  let k1 = 0, k2 = 0;
  for (const s of sums) { if (s >= total - tol) k1++; if (Math.abs(s) >= Math.abs(total) - tol) k2++; }
  return { G, outcomes: sums.length, k1, p1: k1 / sums.length, k2, p2: k2 / sums.length, smallestP: 1 / sums.length };
}
const p2At = (d, delta) => signFlip(d.map((x) => x - delta)).p2;
// The set of shifts not rejected by the two-sided exact test at level alpha2 (the exact interval, by inversion), by the
// breakpoints at which the p value changes. G at most 10. Returns {lo, hi}; infinity where no shift is rejected on that side.
export function flipInterval(d, alpha2) {
  const G = d.length;
  if (G < 1 || G > 10) return null;
  const total = d.reduce((s, x) => s + x, 0);
  const bps = new Set();
  for (let mask = 0; mask < 1 << G; mask++) {
    let S = 0, s = 0;
    for (let i = 0; i < G; i++) { const e = mask >> i & 1 ? -1 : 1; S += e * d[i]; s += e; }
    if (G - s !== 0) bps.add((total - S) / (G - s));
    if (G + s !== 0) bps.add((S + total) / (G + s));
  }
  const b = [...bps].filter(Number.isFinite).sort((x, y) => x - y);
  const pts = [];
  const lowOut = b[0] - 1, highOut = b[b.length - 1] + 1;
  pts.push({ x: lowOut, bp: false });
  for (let i = 0; i < b.length; i++) {
    pts.push({ x: b[i], bp: true });
    pts.push({ x: i + 1 < b.length ? (b[i] + b[i + 1]) / 2 : highOut, bp: false });
  }
  const ok = pts.map((q) => ({ ...q, keep: p2At(d, q.x) > alpha2 + 1e-12 }));
  const kept = ok.filter((q) => q.keep);
  if (!kept.length) return { lo: NaN, hi: NaN };
  const first = ok.indexOf(kept[0]), last = ok.indexOf(kept[kept.length - 1]);
  const lo = first === 0 ? -Infinity : ok[first].bp ? ok[first].x : ok[first - 1].x;
  const hi = last === ok.length - 1 ? Infinity : ok[last].bp ? ok[last].x : ok[last + 1].x;
  return { lo, hi };
}
export function tInterval(d, level) {
  if (d.length < 2) return null;
  const h = (tQuantile((1 + level) / 2, d.length - 1) * sd(d)) / Math.sqrt(d.length);
  return { lo: mean(d) - h, hi: mean(d) + h };
}
const fmtCI = (c) => (c ? `[${f3(c.lo)}, ${f3(c.hi)}]` : 'n/a');
const holdsZero = (c) => !c || (c.lo <= 0 && c.hi >= 0);

// One reading: per-donor values d (positive = the tree's claim), one-sided exact test, size, intervals.
export function reading(d, alpha) {
  const G = d.length;
  if (G === 0) return { G: 0, none: true };
  const t = signFlip(d);
  const ci = { t90: tInterval(d, 0.9), t95: tInterval(d, 0.95), f90: flipInterval(d, 0.1), f95: flipInterval(d, 0.05) };
  const main = ci.f90 || ci.t90; // the interval that decides: exact where it can be made, else t
  const shown = t.p1 <= alpha + 1e-12 && main != null && main.lo > 0;
  return { G, d, mean: mean(d), sd: sd(d), ...t, ci, shown, canReject: t.smallestP <= alpha + 1e-12 };
}
export function readingLine(label, r, alpha) {
  if (r.none) return `- ${label}: no donor has the values needed; nothing to read.`;
  const verdict = r.shown ? 'SHOWN above zero' : 'not shown';
  const why = !r.canReject ? ` (with ${r.G} donors the smallest possible p is 1/${r.outcomes}; a one-sided test at ${alpha} cannot reject)` : '';
  return `- ${label}: ${r.G} donors; mean difference ${f3(r.mean)}; sign-flip one-sided p = ${r.k1}/${r.outcomes} = ${f3(r.p1)}${why}; ` +
    `90% interval ${r.ci.f90 ? 'exact ' + fmtCI(r.ci.f90) : 't ' + fmtCI(r.ci.t90)}` +
    `${r.ci.f90 && r.ci.t90 ? '; t ' + fmtCI(r.ci.t90) : ''}; 95% t ${fmtCI(r.ci.t95)}. **${verdict}**` +
    `${!r.shown && holdsZero(r.ci.f90 || r.ci.t90) ? ' (the interval holds zero)' : ''}.`;
}
export function slope(xs, ys) {
  if (xs.length < 2) return NaN;
  const mx = mean(xs), my = mean(ys);
  const den = xs.reduce((s, x) => s + (x - mx) ** 2, 0);
  return xs.reduce((s, x, i) => s + (x - mx) * (ys[i] - my), 0) / den;
}

// ---------- reading the records ----------
const sha = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
function jsonl(file) {
  if (!fs.existsSync(file)) return [];
  return fs.readFileSync(file, 'utf8').split(/\r?\n/).filter((l) => l.trim()).map((l, i) => {
    try { return JSON.parse(l); } catch (e) { throw new Error(`${file} line ${i + 1}: ${e.message}`); }
  });
}
const copyOf = (c) => String(c ?? 0);

export function load(root) {
  const inputs = [];
  const note = (f) => inputs.push({ file: path.relative(root, f).replace(/\\/g, '/'), sha256: sha(f) });
  const donors = {};
  const runs = path.join(root, 'runs');
  if (!fs.existsSync(runs)) throw new Error(`no runs folder at ${runs}`);
  for (const dn of fs.readdirSync(runs).sort()) {
    const dir = path.join(runs, dn);
    if (!fs.statSync(dir).isDirectory()) continue;
    const D = { id: dn, steps: [], calls: [], manifest: null, warnings: [] };
    for (const f of ['manifest.json', 'steps.jsonl', 'calls.jsonl']) { if (fs.existsSync(path.join(dir, f))) note(path.join(dir, f)); }
    if (fs.existsSync(path.join(dir, 'manifest.json'))) D.manifest = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'));
    D.steps = jsonl(path.join(dir, 'steps.jsonl'));
    D.rawCalls = jsonl(path.join(dir, 'calls.jsonl'));
    donors[dn] = D;
  }
  const judgeRoot = path.join(root, 'judge');
  const judge = new Map(); // donor|step|future|copy -> result
  if (fs.existsSync(judgeRoot)) {
    for (const dn of fs.readdirSync(judgeRoot).sort()) {
      const dd = path.join(judgeRoot, dn);
      if (!fs.statSync(dd).isDirectory()) continue;
      for (const st of fs.readdirSync(dd).sort()) {
        const sd_ = path.join(dd, st);
        if (!fs.statSync(sd_).isDirectory()) continue;
        for (const f of fs.readdirSync(sd_).sort()) {
          if (!f.endsWith('.json')) continue;
          const file = path.join(sd_, f);
          note(file);
          const r = JSON.parse(fs.readFileSync(file, 'utf8'));
          const m = /^(.*)-(\d+)\.json$/.exec(f);
          const key = [r.donor ?? dn, r.step ?? st, r.future ?? (m && m[1]), copyOf(r.copy ?? (m && m[2]))].join('|');
          judge.set(key, r);
        }
      }
    }
  }
  for (const D of Object.values(donors)) prepare(D);
  return { root, donors, judge, inputs };
}

// per donor: dedupe calls once per message id, latest attempt per (step, future, copy), stay order, window series
function prepare(D) {
  const seen = new Set(), groupOf = new Map();
  D.calls = [];
  D.dupCalls = 0; D.inheritedIds = 0;
  for (const c of D.rawCalls) {
    const g = [c.step, c.future, copyOf(c.copy)].join('|');
    const k = g + '|' + c.message_id;
    if (seen.has(k)) { D.dupCalls++; continue; }
    seen.add(k);
    if (groupOf.has(c.message_id) && groupOf.get(c.message_id) !== g) D.inheritedIds++;
    else groupOf.set(c.message_id, g);
    D.calls.push({ ...c, window: (c.input || 0) + (c.cache_creation || 0) + (c.cache_read || 0),
      total: (c.input || 0) + (c.cache_creation || 0) + (c.cache_read || 0) + (c.output || 0) });
  }
  // latest attempt per (step, future, copy) (D10 point 4: both attempts stay in the log, the second is analysed)
  const byKey = new Map();
  D.attempts = 0;
  D.steps.forEach((s, i) => {
    const k = [s.step, s.future, copyOf(s.copy)].join('|');
    const prev = byKey.get(k);
    if (prev) D.attempts++;
    if (!prev || String(s.started ?? '') >= String(prev.s.started ?? '')) byKey.set(k, { s, i });
  });
  D.lines = [...byKey.values()].sort((a, b) => a.i - b.i).map((x) => x.s);
  const stay = D.lines.filter((s) => s.future === 'stay');
  stay.sort((a, b) => String(a.started ?? '').localeCompare(String(b.started ?? '')));
  D.stayOrder = stay.map((s) => s.step);
  D.stayRank = new Map(D.stayOrder.map((st, i) => [st, i]));
  D.job = (D.lines.find((s) => s.job) || {}).job ?? null;
  D.order = (D.lines.find((s) => s.order) || {}).order ?? null;
  const models = {};
  for (const c of D.calls) if (c.future === 'stay') models[c.model] = (models[c.model] || 0) + 1;
  D.model = Object.entries(models).sort((a, b) => b[1] - a[1]).map((x) => x[0])[0] ?? null;
  // the donor's window series: stay calls in step order then time order; summaries behind = drops of the window below
  // half of the peak since the last drop (a rule of this program, printed with its use)
  const rank = (st) => D.stayRank.get(st) ?? 1e9;
  const sc = D.calls.map((c, i) => ({ c, i })).filter((x) => x.c.future === 'stay')
    .sort((a, b) => rank(a.c.step) - rank(b.c.step) || String(a.c.time ?? '').localeCompare(String(b.c.time ?? '')) || a.i - b.i).map((x) => x.c);
  let peak = 0, events = 0;
  for (const c of sc) {
    if (peak > 0 && c.window < 0.5 * peak) { events++; peak = c.window; } else peak = Math.max(peak, c.window);
    c.summariesBehind = events;
  }
  D.stayCalls = sc;
  D.point = new Map(); // step -> point label
  for (const s of D.lines) if (s.point != null && s.point !== '') D.point.set(s.step, s.point);
  D.pointSteps = D.stayOrder.filter((st) => D.point.has(st) || D.lines.some((s) => s.step === st && s.future !== 'stay'));
}

// a defect share recomputed from the kinds (D2 point 1: the mean over the kinds present of the share failed)
export function shareOf(r, only) {
  const ks = only ? [only] : KINDS;
  const parts = [];
  for (const k of ks) {
    const x = r.kinds?.[k];
    if (x && x.n > 0) parts.push(x.failed / x.n);
  }
  return parts.length ? mean(parts) : NaN;
}

// ---------- tables ----------
function table(head, rows) {
  const w = (r) => '| ' + r.join(' | ') + ' |';
  return [w(head), w(head.map(() => '---')), ...rows.map(w)].join('\n');
}

// ---------- shake-down counts ("count first", D2 D3 D4 D5 D6 D13) ----------
export function shakedown(L, opts) {
  const out = [];
  const donors = Object.values(L.donors);
  out.push('## Shake-down counts', '', '*Counts from the records, one donor or few. They decide nothing about the tree; no future is compared by a test here (T-1, D2 point 4, plan stage 0).*', '');

  // (a) D2: the defect share of each kind in each future
  out.push('### 1. D2: the defect share of each kind in each future', '');
  const cell = {}; // future -> kind -> {failed, n}; also defect mean
  const defect = {};
  let mismatch = 0, leakHits = 0, results = 0;
  for (const [key, r] of L.judge) {
    const fut = key.split('|')[2];
    results++;
    cell[fut] ??= {}; defect[fut] ??= [];
    for (const k of KINDS) {
      const x = r.kinds?.[k];
      if (x && x.n > 0) { cell[fut][k] ??= { failed: 0, n: 0 }; cell[fut][k].failed += x.failed; cell[fut][k].n += x.n; }
    }
    const d = shareOf(r);
    defect[fut].push(d);
    if (r.defect_share != null && Number.isFinite(d) && Math.abs(r.defect_share - d) > 1e-6) mismatch++;
    leakHits += (r.leak_hits || []).length;
  }
  const futs = FUTURES.filter((f) => cell[f]);
  out.push(table(['future', 'results', ...KINDS.map((k) => k + ' failed/n (share)'), 'defect share (mean)'],
    futs.map((f) => [f, defect[f].length, ...KINDS.map((k) => { const x = cell[f][k]; return x ? `${x.failed}/${x.n} (${f3(x.failed / x.n)})` : 'no check'; }), f3(mean(defect[f]))])));
  out.push('');
  for (const k of KINDS) {
    const sh = futs.map((f) => (cell[f][k] ? cell[f][k].failed / cell[f][k].n : null)).filter((x) => x != null);
    if (!sh.length) out.push(`- kind ${k}: no check was run in any future (a kind with no check at a step is left out of that step's mean).`);
    else if (sh.every((x) => x === 0)) out.push(`- kind ${k}: sits at zero in every future (D2 refutation clause: the jobs or the checks may be too easy).`);
    else if (sh.every((x) => x === 1)) out.push(`- kind ${k}: sits at one in every future (D2 refutation clause: too hard).`);
  }
  if (cell.stay && cell.empty) {
    for (const k of ['rules', 'current']) {
      const a = cell.stay[k], b = cell.empty[k];
      if (a && b) out.push(`- D2 check on the instrument, kind ${k}: stay ${a.failed}/${a.n} failed, empty ${b.failed}/${b.n} failed. *Counts at the shake-down; if empty fails no more than stay, the checks cannot see lost context.*`);
    }
  }
  out.push(`- judge results read: ${results}; stated defect share differing from the recomputed one: ${mismatch}; leak hits in the judge's scan of transcripts: ${leakHits}.`, '');

  // (b) D4: window growth and calls per step
  out.push('### 2. D4: window growth and calls per step (the donor, future stay)', '');
  for (const D of donors) {
    const rows = [];
    let prevEnd = 0, grows = [], callsN = [];
    for (const st of D.stayOrder) {
      const cs = D.stayCalls.filter((c) => c.step === st);
      if (!cs.length) { rows.push([st, 0, 'n/a', 'n/a', 'n/a']); continue; }
      const end = cs[cs.length - 1].window, start = cs[0].window;
      const growth = end - prevEnd;
      rows.push([st, cs.length, int(start), int(end), (end < prevEnd * 0.5 ? 'summary: ' : '') + int(growth)]);
      if (!(end < prevEnd * 0.5)) grows.push(growth);
      callsN.push(cs.length);
      prevEnd = end;
    }
    out.push(`Donor ${D.id} (job ${D.job ?? '?'}, order ${D.order ?? '?'}, model ${D.model ?? '?'}):`, '');
    out.push(table(['step', 'calls', 'window at first call', 'window at last call', 'growth over the step'], rows), '');
    out.push(`- mean window growth per step (steps without a summary): ${int(mean(grows))} tokens; mean calls per step: ${f1(mean(callsN))}; ` +
      `largest window ${int(Math.max(0, ...D.stayCalls.map((c) => c.window)))} tokens; summaries behind the window at the end: ${D.stayCalls.length ? D.stayCalls[D.stayCalls.length - 1].summariesBehind : 0}.`, '');
  }

  // (c) D6: fill and summaries at each point; (d) D13: a copy's first call
  out.push('### 3. D6 and D13: fill and summaries behind the window at each point, and a copy\'s first call', '');
  out.push('Fill at a point = the window of the donor\'s last call before the point step. Summaries behind = drops of the donor\'s window below half of its running peak (a rule of this program). A copy\'s first call is its earliest call by time; cache share = cache read / (cache read + cache creation + fresh input).', '');
  const rows3 = [];
  for (const D of donors) {
    const pts = D.stayOrder.filter((st) => D.lines.some((s) => s.step === st && s.future !== 'stay'));
    for (const st of pts) {
      const r = D.stayRank.get(st);
      const before = D.stayCalls.filter((c) => D.stayRank.get(c.step) < r);
      const last = before[before.length - 1];
      const fill = last ? last.window : 0;
      const sumb = last ? last.summariesBehind : 0;
      const copies = D.lines.filter((s) => s.step === st && s.future !== 'stay').sort((a, b) => FUTURES.indexOf(a.future) - FUTURES.indexOf(b.future) || copyOf(a.copy).localeCompare(copyOf(b.copy)));
      if (!copies.length) continue;
      for (const s of copies) {
        const cs = D.calls.filter((c) => c.step === s.step && c.future === s.future && copyOf(c.copy) === copyOf(s.copy))
          .sort((a, b) => String(a.time ?? '').localeCompare(String(b.time ?? '')));
        const f = cs[0];
        if (!f) { rows3.push([D.id, st, D.point.get(st) ?? '', int(fill), sumb, `${s.future}-${copyOf(s.copy)}`, 'no call recorded', '', '', '', '']); continue; }
        rows3.push([D.id, st, D.point.get(st) ?? '', int(fill), sumb, `${s.future}-${copyOf(s.copy)}`, int(f.cache_read), int(f.cache_creation), int(f.input),
          f3(f.window ? f.cache_read / f.window : NaN), fill ? f3(f.window / fill) : 'n/a']);
      }
    }
  }
  out.push(table(['donor', 'step', 'point', 'fill before', 'summaries behind', 'copy', 'first call: cache read', 'cache creation', 'fresh input', 'cache share', 'first-call window / donor fill'], rows3), '');
  out.push('*D3/D13 reading: for stay-like copies (summary compacts first, so its first call is the compaction call) the first-call window should be near the donor fill and the cache share near one; fresh and empty should start with a small window and little cache read.*', '');

  // (e) tokens per step and per future, counted once per message id, by part
  out.push('### 4. D2 point 3 and D13: tokens per step and per future, counted once per message id, by part', '');
  out.push('Parts are the four counts of a call: fresh input, cache creation, cache read, output. Total is their sum. Counted, not at the meter\'s weights. Read beside the endpoint only; they decide nothing (T-1).', '');
  const rows4 = [];
  const perFuture = {};
  for (const D of donors) {
    for (const s of D.lines) {
      const cs = D.calls.filter((c) => c.step === s.step && c.future === s.future && copyOf(c.copy) === copyOf(s.copy));
      const sum = (k) => cs.reduce((a, c) => a + (c[k] || 0), 0);
      const tot = cs.reduce((a, c) => a + c.total, 0);
      rows4.push([D.id, s.step, s.future, copyOf(s.copy), cs.length, int(sum('input')), int(sum('cache_creation')), int(sum('cache_read')), int(sum('output')), int(tot)]);
      perFuture[s.future] ??= { n: 0, calls: 0, input: 0, cc: 0, cr: 0, out: 0, tot: 0 };
      const p = perFuture[s.future];
      p.n++; p.calls += cs.length; p.input += sum('input'); p.cc += sum('cache_creation'); p.cr += sum('cache_read'); p.out += sum('output'); p.tot += tot;
    }
  }
  out.push(table(['donor', 'step', 'future', 'copy', 'calls', 'input', 'cache creation', 'cache read', 'output', 'total'], rows4), '');
  out.push('Per future, mean per (step, copy):', '');
  out.push(table(['future', 'step-copies', 'calls', 'input', 'cache creation', 'cache read', 'output', 'total'],
    FUTURES.filter((f) => perFuture[f]).map((f) => { const p = perFuture[f]; return [f, p.n, f1(p.calls / p.n), int(p.input / p.n), int(p.cc / p.n), int(p.cr / p.n), int(p.out / p.n), int(p.tot / p.n)]; })), '');
  const allTot = donors.reduce((a, D) => a + D.calls.reduce((s, c) => s + c.total, 0), 0);
  out.push(`Whole shake-down, every call once per message id: ${int(allTot)} tokens.`, '');

  // (f) set-up checks
  out.push('### 5. What the records show about the set-up (D5, D10)', '');
  for (const D of donors) {
    out.push(`- ${D.id}: manifest ${D.manifest ? 'present' : 'MISSING'}; step lines ${D.lines.length}; repeated attempts of a (step, future, copy) ${D.attempts} (the latest started is read, both are kept in the log); calls ${D.calls.length}; repeated message ids dropped ${D.dupCalls}; message ids seen in two different (step, future, copy) groups ${D.inheritedIds}${D.inheritedIds ? ' (a copy\'s record may hold the donor\'s earlier calls: check before counting tokens)' : ''}.`);
  }
  const missing = [];
  for (const D of donors) for (const s of D.lines) if (!L.judge.has([D.id, s.step, s.future, copyOf(s.copy)].join('|'))) missing.push(`${D.id}/${s.step}/${s.future}-${copyOf(s.copy)}`);
  out.push(`- started and without a judge result (never dropped; each is a fault of the judge or a stopped run, read by D10): ${missing.length ? missing.join(', ') : 'none'}.`, '');
  return out.join('\n');
}

// ---------- the campaign's readings (D8 point 4, D9) ----------
function perDonorCells(D, L, foundation, perThird, kind) {
  // cells[stepId] = { third, point, futures: {future: [values]} } for point steps; stayAll = [{third, value}]
  const val = (s) => {
    const r = L.judge.get([D.id, s.step, s.future, copyOf(s.copy)].join('|'));
    return r ? shareOf(r, kind) : NaN;
  };
  const thirdOf = (st) => {
    const rk = D.stayRank.get(st) - foundation;
    return rk < 0 ? null : Math.min(2, Math.floor(rk / perThird));
  };
  const cells = [];
  const stayAll = [];
  for (const st of D.stayOrder) {
    const lines = D.lines.filter((s) => s.step === st);
    const third = thirdOf(st);
    const stay = lines.filter((s) => s.future === 'stay').map(val).filter(Number.isFinite);
    if (third != null && stay.length) stayAll.push({ step: st, third, value: mean(stay) });
    if (!lines.some((s) => s.future !== 'stay')) continue;
    const futures = {};
    for (const s of lines) { const v = val(s); if (Number.isFinite(v)) (futures[s.future] ??= []).push(v); }
    cells.push({ step: st, third, point: D.point.get(st) ?? null, futures });
  }
  return { cells, stayAll };
}
const cv = (c, f) => (c.futures[f] && c.futures[f].length ? mean(c.futures[f]) : NaN);

function diffByDonor(per, a, b, filter) {
  // per-donor value: mean over the donor's points passing the filter of (a - b); donors with none are left out and listed
  const vals = [], left = [];
  for (const [id, P] of Object.entries(per)) {
    const ds = P.cells.filter((c) => c.third != null && (!filter || filter(c))).map((c) => cv(c, a) - cv(c, b)).filter(Number.isFinite);
    if (ds.length) vals.push({ id, v: mean(ds), n: ds.length }); else left.push(id);
  }
  return { vals, left };
}
function trendByDonor(per, fn) {
  const vals = [], left = [];
  for (const [id, P] of Object.entries(per)) {
    const byT = [0, 1, 2].map((t) => fn(P, t));
    const xs = [], ys = [];
    byT.forEach((v, t) => { if (Number.isFinite(v)) { xs.push(t); ys.push(v); } });
    const s = slope(xs, ys);
    if (Number.isFinite(s)) vals.push({ id, v: s, thirds: xs.length }); else left.push(id);
  }
  return { vals, left };
}

export function campaign(L, opts) {
  const out = [];
  const { alpha, foundation, perThird, look } = opts;
  const byModel = {};
  for (const D of Object.values(L.donors)) (byModel[D.model ?? 'unknown'] ??= []).push(D);
  out.push(`## Campaign readings: look "${look}"`, '');
  out.push(look === 'first'
    ? '*First look (D9 point 5): at the instrument and the spread only. No difference between the futures that bears on the tree\'s claim is printed.*'
    : '*Final look (D9 point 5): the one other look. The readings are the main comparison and the further readings fixed beforehand.*', '');
  out.push(`The unit is the donor. Thirds are of the features after ${foundation} foundation steps, ${perThird} features a third; a point's third is the third of the step it precedes. Level ${alpha}, one-sided; a difference whose interval holds zero is printed "not shown". The exact test turns each donor's sign: with G donors it has 2^G outcomes, all counted.`, '');
  for (const [model, ds] of Object.entries(byModel)) {
    const per = {}, jobOf = {};
    for (const D of ds) { per[D.id] = perDonorCells(D, L, foundation, perThird, null); jobOf[D.id] = D.job; }
    const hasFresh = ds.some((D) => D.lines.some((s) => s.future === 'fresh'));
    out.push(`### Model ${model}: ${ds.length} donors (${ds.map((D) => `${D.id}: job ${D.job}, order ${D.order}`).join('; ')})`, '');
    if (!hasFresh) out.push('*The fresh future was not run (D13 point 4): every reading with fresh is "not run"; the instrument check below uses stay in its place and is a stand-in.*', '');

    // instrument (iv)
    const base = hasFresh ? 'fresh' : 'stay';
    const iv = diffByDonor(per, 'empty', base);
    const rIv = reading(iv.vals.map((x) => x.v), alpha);
    out.push('#### The instrument (D5 point 6; D9 reading iv): empty less ' + base + ', all points', '');
    out.push(readingLine(`empty less ${base}`, rIv, alpha), '');
    for (const kd of ['rules', 'current']) {
      const pk = {};
      for (const D of ds) pk[D.id] = perDonorCells(D, L, foundation, perThird, kd);
      out.push(readingLine(`   by kind ${kd}: empty less ${base}`, reading(diffByDonor(pk, 'empty', base).vals.map((x) => x.v), alpha), alpha));
    }
    out.push('');

    // the spread (D8 point 4), labels pooled
    out.push('#### The spread between donors, futures\' labels pooled (D8 point 4)', '');
    const late = (c) => c.third === 2;
    const arms = hasFresh ? ['stay', 'fresh'] : ['stay', 'summary'];
    let ssw = 0, dfw = 0, kcopies = [], nLate = [];
    const donorMeans = [];
    for (const [id, P] of Object.entries(per)) {
      const cs = P.cells.filter(late);
      const pooled = [];
      let np = 0;
      for (const c of cs) {
        const vs = arms.flatMap((a) => c.futures[a] || []);
        if (vs.length >= 2) { const m = mean(vs); ssw += vs.reduce((s, v) => s + (v - m) ** 2, 0); dfw += vs.length - 1; pooled.push(m); np++; }
        kcopies.push((c.futures[arms[1]] || []).length);
      }
      if (pooled.length) { donorMeans.push(mean(pooled)); nLate.push(np); }
    }
    const kf = mean(kcopies.filter((k) => k > 0)) || 1, P = mean(nLate) || 1;
    const sw = dfw > 0 ? Math.sqrt(ssw / dfw) : NaN;
    const sA = sw * Math.sqrt((1 + 1 / kf) / P);
    const sB = sd(donorMeans);
    const s = Math.max(...[sA, sB].filter(Number.isFinite));
    out.push(`- late points, ${arms.join(' and ')} pooled, labels ignored. Within a (donor, point) cell the copies' values vary with sd ${f3(sw)} (${dfw} degrees of freedom): the spread of a paired difference that noise alone gives, s_a = ${f3(sA)}.`);
    out.push(`- the sd between the donors' pooled late means: s_b = ${f3(sB)} (${donorMeans.length - 1} degrees of freedom; noisy with two donors).`);
    out.push(`- s used for the size = the larger of the two = ${f3(s)}. *s_a carries no donor-by-future variation, which labels pooled cannot show; the larger is taken so that the size is not set too small.*`);
    if (Number.isFinite(s)) {
      const t = (G) => (tQuantile(0.95, G - 1) + tQuantile(0.8, G - 1)) * s / Math.sqrt(G);
      out.push(`- six donors show a paired difference of about ${f3(t(6))} (= ${f1(t(6) / s)} s; the plan says about 1.2 s); formula of the plan: donors needed = (1.65 + 0.84)^2 (s / Delta)^2 = ${f1((1.65 + 0.84) ** 2)} (s / Delta)^2.`, '');
      const marg = margin(per, jobOf);
      const Ds = marg.value != null ? [{ label: 'the difference two regular donors of one job show between themselves (D8 point 5)', d: marg.value }] : [];
      for (const d of [0.02, 0.05, 0.1, 0.15]) Ds.push({ label: `Delta = ${d}`, d });
      out.push(table(['Delta', 'value', 'donors needed (rounded up, at least 6)'], Ds.map((x) => [x.label, f3(x.d), Math.max(6, Math.ceil((1.65 + 0.84) ** 2 * (s / x.d) ** 2))])), '');
      out.push(marg.text, '');
    }
    if (look === 'first') continue;

    // main comparison (D9 point 1)
    const main = diffByDonor(per, 'stay', 'fresh', late);
    const rMain = reading(main.vals.map((x) => x.v), alpha);
    out.push('#### The main comparison (D9 point 1): late points, stay less fresh in defect share, per donor', '');
    if (!hasFresh) out.push('- not run: no fresh future.', '');
    else {
      out.push(readingLine('stay less fresh, late', rMain, alpha));
      out.push(`- per donor: ${main.vals.map((x) => `${x.id} ${f3(x.v)} (${x.n} points)`).join('; ')}${main.left.length ? '; left out, no late point with both futures scored: ' + main.left.join(', ') : ''}.`, '');
    }

    // further readings (D9 point 2), fixed beforehand; leads unless the main comparison stands
    out.push('#### Further readings fixed beforehand (D9 point 2)' + (hasFresh && !rMain.shown ? ': leads, since the main comparison does not stand' : ''), '');
    const ivNote = rIv.shown ? '' : ' **Instrument check not shown (reading iv): nothing below is to be read (D9 point 3, "Nothing can be said").**';
    if (ivNote) out.push(ivNote.trim(), '');
    // (i) stay worse over thirds
    const tr1 = trendByDonor(per, (P, t) => { const xs = P.stayAll.filter((x) => x.third === t).map((x) => x.value); return xs.length ? mean(xs) : NaN; });
    const r1 = reading(tr1.vals.map((x) => x.v), alpha);
    out.push(readingLine('(i) stay: slope of defect share over the thirds (positive = worse with the job\'s progress)', r1, alpha));
    const tr2 = trendByDonor(per, (P, t) => { const ds = P.cells.filter((c) => c.third === t).map((c) => cv(c, 'stay') - cv(c, 'fresh')).filter(Number.isFinite); return ds.length ? mean(ds) : NaN; });
    const r2 = reading(tr2.vals.map((x) => x.v), alpha);
    out.push(hasFresh ? readingLine('(ii) stay less fresh: slope over the thirds (positive = the window\'s own loss grows)', r2, alpha) : '- (ii) not run: no fresh future.');
    const r3 = reading(diffByDonor(per, 'summary', 'fresh').vals.map((x) => x.v), alpha);
    out.push(hasFresh ? readingLine('(iii) summary less fresh, all points', r3, alpha) : '- (iii) not run: no fresh future.');
    out.push(readingLine('(iv) ' + `empty less ${base}, all points`, rIv, alpha));
    if (hasFresh) {
      out.push('- (v) by third, stay less fresh (the range where the switch turns positive):');
      let earliest = null;
      for (let t = 0; t < 3; t++) {
        const dd = diffByDonor(per, 'stay', 'fresh', (c) => c.third === t);
        const rr = reading(dd.vals.map((x) => x.v), alpha);
        out.push('  ' + readingLine(`third ${t + 1} (${['early', 'middle', 'late'][t]})`, rr, alpha));
        if (rr.shown && earliest == null) earliest = t;
      }
      out.push(`  earliest third in which stay less fresh is shown above zero: ${earliest == null ? 'none shown' : earliest + 1}. *A lead unless the main comparison stands.*`);
    }
    out.push('');

    // D9 point 3: what refutes what, said from the facts above
    out.push('#### What the readings rule (D9 point 3), applied mechanically', '');
    const marg = margin(per, jobOf);
    let cell;
    if (!rIv.shown) cell = '**Nothing can be said**: the instrument check (iv) is not clearly above zero; the checks did not see what a start carries.';
    else if (hasFresh && rMain.shown) cell = '**The switch pays**: the main comparison stands. Where it turns positive: see (v).';
    else if (hasFresh && r2.shown) cell = '**A loss the switch does not repay**: (ii) is above zero and the main comparison is not.';
    else if (hasFresh && !r1.shown && !r2.shown && marg.value != null && (r2.ci.f90 || r2.ci.t90) && (r2.ci.f90 || r2.ci.t90).hi < marg.value) cell = '**No loss** (for this model and these jobs, up to the regular limit): stay does not get worse, (ii) is not above zero, and its interval rules out a rise as large as two regular donors differ.';
    else cell = '**None of the four cells is reached**: the readings are in the lines above with their intervals; what they cannot rule out is the width of those intervals.';
    out.push(cell, '');
    out.push(`*${marg.text}*`, '');

    // leads (D9 point 6)
    out.push('#### Leads (D9 point 6): by kind and by job, stay less fresh at late points', '');
    if (hasFresh) {
      const rows = [];
      for (const kd of KINDS) {
        const pk = {};
        for (const D of ds) pk[D.id] = perDonorCells(D, L, foundation, perThird, kd);
        const dd = diffByDonor(pk, 'stay', 'fresh', late).vals.map((x) => x.v);
        rows.push([kd, dd.length, f3(mean(dd))]);
      }
      out.push(table(['kind', 'donors', 'mean stay less fresh'], rows), '');
      const rowsJ = [...new Set(Object.values(jobOf))].map((j) => { const v = main.vals.filter((x) => jobOf[x.id] === j).map((x) => x.v); return [j, v.length, f3(mean(v))]; });
      out.push(table(['job', 'donors', 'mean stay less fresh'], rowsJ), '');
    }
  }
  return out.join('\n');
}

// the smallest difference worth acting on (D8 point 5, D11 point 4): what two regular donors of one job show between
// themselves on the same third, from the stay futures' defect shares
export function margin(per, jobOf) {
  const ids = Object.keys(per);
  const diffs = [];
  for (let t = 0; t < 3; t++) {
    const m = {};
    for (const id of ids) { const xs = per[id].stayAll.filter((x) => x.third === t).map((x) => x.value); if (xs.length) m[id] = mean(xs); }
    for (let i = 0; i < ids.length; i++) for (let j = i + 1; j < ids.length; j++) {
      if (jobOf[ids[i]] != null && jobOf[ids[i]] === jobOf[ids[j]] && m[ids[i]] != null && m[ids[j]] != null) diffs.push(Math.abs(m[ids[i]] - m[ids[j]]));
    }
  }
  if (!diffs.length) return { value: null, n: 0, text: 'The smallest difference worth acting on (D8 point 5) cannot be computed yet: no two donors of one job have a stay result in the same third.' };
  return { value: mean(diffs), n: diffs.length, text: `The smallest difference worth acting on (D8 point 5): the mean absolute difference of the stay defect share between two donors of one job in the same third = ${f3(mean(diffs))} (${diffs.length} donor-pair-thirds).` };
}

// ---------- main ----------
export function run(argv) {
  const a = {};
  for (let i = 0; i < argv.length; i++) if (argv[i].startsWith('--')) { a[argv[i].slice(2)] = argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[++i] : true; }
  const root = a.root || 'C:/ctt-runs/stage0';
  const mode = a.mode || 'shakedown';
  const opts = { alpha: Number(a.alpha || 0.05), foundation: Number(a.foundation ?? 3), perThird: Number(a['per-third'] ?? 6), look: a.look };
  if (mode === 'campaign' && !['first', 'final'].includes(opts.look)) throw new Error('campaign mode needs --look first|final (D9 point 5: two looks only)');
  const L = load(root);
  const out = [];
  out.push(`# Analysis printed from the logs (${mode}${mode === 'campaign' ? ', look ' + opts.look : ''})`, '');
  out.push(`Root: ${root}. Donors: ${Object.keys(L.donors).join(', ') || 'none'}. Judge results: ${L.judge.size}.`);
  out.push('Printed by `analysis/analyse.mjs` from the files below only (sha256 of each). Nothing here is from memory (D12 point 5).', '');
  out.push(mode === 'campaign' ? campaign(L, opts) : shakedown(L, opts), '');
  out.push('## Input files', '', ...L.inputs.map((x) => `- ${x.file}  ${x.sha256}`), '');
  const text = out.join('\n');
  if (a.out && a.out !== true) fs.writeFileSync(a.out, text);
  return text;
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const argv = process.argv.slice(2);
  const text = run(argv);
  if (!argv.includes('--out')) console.log(text);
}
