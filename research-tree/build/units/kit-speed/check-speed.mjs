// The kit speed-first round's acceptance (D71 to D77 of the hypothesis). Helper C of designer session 470516f5, 1 December
// 2026, folding helpers A and B (research-tree/build/units/kit-speed/fast/A-TAIL.md, fast/B-PATH.md). Every one of count 7's
// 558 held writing jobs is judged with its own W, F, p and c against the speed-first pass criterion, fixed in
// research-tree/build/KIT-SPEED-STATE.md before any design of the round. "Before" is the repaired design (D68, D69) rerun
// under the same drawn starts. The machine checker and tools/check-hypothesis.mjs are kept. Exit 0 only if every check passes.
// The repair's version of this file is in git history; its result stays in per-job-repair.json.
// Run: node research-tree/build/units/kit-speed/check-speed.mjs  (writes per-job-fast.json)
//   KIT_SPEED_REUSE=1: the numbers from per-job-fast.json, then all checks. KIT_SPEED_SMOKE=1: 14 jobs, few runs, no file.
import fs from 'node:fs'; import path from 'node:path'; import { execFileSync } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)); const REPO = path.resolve(HERE, '../../../..');
const OUT = (n) => JSON.parse(fs.readFileSync(path.join(HERE, 'measure/out', n + '.json'), 'utf8'));
// ---- Counted terms
const START_FRESH = OUT('count5-start').summary.all.seconds;                       // 208 s, median of 1,955 writing helpers (count 5)
const STARTS = OUT('count5-start').rows.filter((r) => r.wrote).map((r) => r.t).sort((x, y) => x - y);   // the 1,955 starts
const q = OUT('count2-redo').summary.all.perHelper.anyStrict;                      // 0.096 of helpers redone, strict (count 2)
const RHO = OUT('count2b-redo-size').summary.pairs.all.after.mean;                 // a redo is 0.52 of a piece (count 2b, upper figure)
const CAP = OUT('count8-width').summary.all.max;                                   // 20 sessions at once, helpers of helpers counted (count 8)
const C11 = OUT('count11-concurrent').summary, ICC = C11.icc.value;                // starts spawned together: ICC of log start 0.94 (count 11)
const SIGMA = (Math.log(C11.spread.p90) - Math.log(C11.spread.p10)) / (2 * 1.2815515655446004);   // work spread of alike pieces, lognormal fit to p10/p90 (count 11)
const C12 = OUT('count12-path'), G = C12.summary.a_naming.secondsPerBrief.med, G_HI = C12.summary.a_naming.secondsPerBrief.p90;  // naming 1.0 s a piece, 20 s beside (count 12a)
const WARM = 1 - C12.summary.b_sharedReading.siblingSharedTime.mean;               // a warm pool could take about a tenth of a start (count 12b)
const K = 4;                                                                       // the check lane's slots here (r57-0159)
const SMOKE = !!process.env.KIT_SPEED_SMOKE;
const N_JOB = SMOKE ? 60 : 2000, N_VAR = SMOKE ? 30 : 400, N_TAB = SMOKE ? 60 : 400, TICK = 2, EPS = 1e-9;
// ---- Random streams: one per job and replay, shared by every design (common random numbers)
const hash = (...v) => { let h = 2166136261; for (const x of v) { h ^= x >>> 0; h = Math.imul(h, 16777619); h ^= h >>> 13; h = Math.imul(h, 0x5bd1e995); h ^= h >>> 15; } return h >>> 0; };
function rng(seed) { let x = seed >>> 0 || 1; const f = () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x / 4294967296; }; for (let i = 0; i < 8; i++) f(); return f; }
const nrm = (u) => Math.sqrt(-2 * Math.log(1 - u())) * Math.cos(2 * Math.PI * u());
function phi(x) { const z = Math.abs(x) / Math.SQRT2, t = 1 / (1 + 0.3275911 * z); const y = 1 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * Math.exp(-z * z); return x >= 0 ? 0.5 * (1 + y) : 0.5 * (1 - y); }
// Each session's start: count 5's measured marginal, one shared factor per job at count 11's correlation (Gaussian copula).
function streams(j, r, o) {
  const us = rng(hash(j, r, 1)), uf = rng(hash(j, r, 2)), uw = rng(hash(j, r, 3)), rho = o.icc ?? ICC, zJob = nrm(us), cache = [];
  const startOf = (k) => { while (cache.length <= k) { const z = Math.sqrt(rho) * zJob + Math.sqrt(1 - rho) * nrm(us); let s = STARTS[Math.min(STARTS.length - 1, Math.floor(phi(z) * STARTS.length))]; if (o.fixedStart) s = START_FRESH; cache.push(s * (o.warm ? WARM : 1)); } return cache[k]; };
  return { startOf, fail: uf, work: uw };
}
// A's residual: the mean remaining start of a session that has started for t seconds (count 5's rows; above the largest, the last value)
const SUF = (() => { const s = new Float64Array(STARTS.length + 1); for (let i = STARTS.length - 1; i >= 0; i--) s[i] = s[i + 1] + STARTS[i]; return s; })();
function resid(t) { if (t < 0) return resid(0) - t; let lo = 0, hi = STARTS.length; while (lo < hi) { const m = (lo + hi) >> 1; if (STARTS[m] > t) hi = m; else lo = m + 1; } const n = STARTS.length - lo; return n ? (SUF[lo] - n * t) / n : STARTS[STARTS.length - 1] - STARTS[STARTS.length - 2]; }

// ---- Before: D68 (online width) and D69 (take-back), as built in the repair, the starts now drawn as above.
function design(job, o) {
  const W = job.W, F = job.F, c = job.c, p = Math.max(1, Math.round(job.p)), a = (W - F) / p;
  const replay = Array.isArray(o.spawns), qq = o.q; let nsp = 0;
  const lead = { lead: true, st: 'free', ws: F, end: 0, item: null, work: F };
  const sess = [lead], redo = [], spawned = [];
  let unstarted = p, done = 0, sumPart = 0, last = F, helperLanded = false, now = F, tick = F, sp = 0;
  const active = () => { let n = 0; for (const s of sess) if (s.st === 'working' || s.st === 'starting') n++; return n; };
  const begin = (s, item, cost) => { s.st = 'working'; s.ws = now + cost; s.end = now + cost + item.size; s.work += cost + item.size; s.item = item; };
  const take = (k) => {
    let own = null;
    for (const r of redo) if (r.rel <= now + EPS && r.holder === k && (!own || r.rel < own.rel)) own = r;
    if (own) { redo.splice(redo.indexOf(own), 1); begin(k, own, 0); return true; }
    for (const r of [...redo].sort((x, y) => x.rel - y.rel)) {
      if (r.rel > now + EPS || r.holder.st === 'free') continue;
      const byHolder = Math.max(r.holder.st === 'working' ? r.holder.end : now, r.rel) + r.size;
      if (now + START_FRESH + r.size <= byHolder) { redo.splice(redo.indexOf(r), 1); begin(k, r, START_FRESH); return true; }
    }
    if (unstarted > 0) { unstarted--; begin(k, { kind: 'part', size: a }, 0); return true; }
    let h = null; for (const s of sess) if (s.st === 'starting' && (!h || (o.tbVisible ? s.spawn < h.spawn : s.ready > h.ready))) h = s;
    if (h) { h.st = 'stopped'; h.work += now - h.spawn; begin(k, { kind: 'part', size: a }, 0); return true; }   // take-back
    return false;
  };
  const dispatch = () => { let moved = true; while (moved) { moved = false; for (const s of sess) if (s.st === 'free' && take(s)) moved = true; } };
  const land = (s) => {
    if (s.end > last) last = s.end;
    if (s.item.kind === 'part') { done++; sumPart += s.item.size; }
    if (!s.lead) helperLanded = true;
    if (qq > 0 && o.fail() < qq) redo.push({ kind: 'redo', size: RHO * a, rel: s.end + c, holder: s });
    s.st = 'free'; s.item = null;
  };
  const spawn = () => {
    const s0 = o.draw ? o.startOf(nsp++) : START_FRESH; unstarted--;
    sess.push({ lead: false, st: 'starting', spawn: now, ready: now + s0, s0, ws: 0, end: 0, item: { kind: 'part', size: a }, work: 0 }); spawned.push(now);
  };
  const predict = (extra) => {
    const ah = done ? sumPart / done : (lead.st === 'working' ? now - lead.ws : 0);
    const L = [], e = []; let helpers = 0;
    for (const s of sess) {
      if (s.st === 'stopped') continue;
      if (!s.lead) helpers++;
      if (s.st === 'free') { e.push(now); continue; }
      const t = s.st === 'starting' ? s.ready + ah : Math.max(now, s.ws + (s.item.kind === 'part' ? ah : s.item.size));
      L.push(t); e.push(t);
    }
    let U = unstarted; if (extra) { helpers++; const t = now + START_FRESH + ah; L.push(t); e.push(t); U--; }
    for (let i = 0; i < U; i++) { let k = 0; for (let j = 1; j < e.length; j++) if (e[j] < e[k]) k = j; e[k] += ah; L.push(e[k]); }
    let Tl = now; for (const t of L) if (t > Tl) Tl = t;
    if (!helpers) return Tl;
    L.sort((x, y) => y - x); let r = 0, pk = q;
    for (const t of L) { const d = t + c + RHO * ah - Tl; if (d <= 0) break; r += pk * d; pk *= 1 - q; }
    return Tl + c + r;
  };
  dispatch();
  for (;;) {
    let tn = Infinity;
    for (const s of sess) { if (s.st === 'working' && s.end < tn) tn = s.end; else if (s.st === 'starting' && s.ready < tn) tn = s.ready; }
    for (const r of redo) if (r.rel > now + EPS && r.rel < tn) tn = r.rel;
    if (replay) { if (sp < o.spawns.length && o.spawns[sp] < tn) tn = o.spawns[sp]; }
    else if (unstarted > 0 && active() < CAP && tick < tn) tn = tick;
    if (tn === Infinity) break;
    now = Math.max(now, tn);
    for (const s of sess) if (s.st === 'working' && s.end <= now + EPS) land(s);
    for (const s of sess) if (s.st === 'starting' && s.ready <= now + EPS) { s.st = 'working'; s.ws = s.ready; s.end = s.ready + s.item.size; s.work += s.s0 + s.item.size; }
    dispatch();
    if (replay) { while (sp < o.spawns.length && o.spawns[sp] <= now + EPS) { if (unstarted > 0 && active() < CAP) spawn(); sp++; } }
    else if (tick <= now + EPS) {
      while (unstarted > 0 && active() < CAP && predict(true) < predict(false) - EPS) spawn();
      while (tick <= now + EPS) tick += TICK;
    }
  }
  let paid = 0; for (const s of sess) if (!s.lead) paid += s.work;
  if (!helperLanded) return { T: W, paid: W + paid, spawned };
  return { T: last + c, paid: paid + lead.work + c, spawned };
}
function before(job, j, N, tbVisible = false) {
  if (job.p < 2 || job.W - job.F <= 0) return { T: job.W, paid: job.W };
  const pre = design(job, { spawns: null, q: 0 }); if (!pre.spawned.length) return { T: job.W, paid: job.W };
  let sT = 0, sP = 0;
  for (let r = 0; r < N; r++) { const st = streams(j, r, {}); const x = design(job, { spawns: pre.spawned, q, fail: st.fail, startOf: st.startOf, draw: true, tbVisible }); sT += x.T; sP += x.paid; }
  return { T: sT / N, paid: sP / N };
}

// ---- After: the speed-first design (D71 to D76), one event simulation per replay.
// D71 naming gate: the lead works piece 1 from F as stock does and names the pieces (g a line) only once the part time it sees,
//   a-hat, reaches A*(U): the smallest part time at which naming now beats stock in expectation (thr below, from the counts).
// D72 eager start, late binding: at naming one helper per named piece up to the cap; no piece is bound until a session is
//   ready; a ready helper takes the far-end unstarted piece, the lead works front to back. A2's residual rule starts more
//   sessions after the commit while a piece is unstarted and a seat is free (each costs the lead g).
// D73 commit gate (B1): finished helper pieces are held; the lead keeps the stock path, skipping none, until the gate opens:
//   T_up (sessions past their start only, + lane wait + c_run + redo at 2 c_run over 1 - q) < T_stock, and while a-hat is a
//   lower bound the gain must not fall as the part time rises. Never committed: T = the lead's own finish.
// D74 the check: every landing a lane item; K slots; a free slot runs c_run over all waiting (Zuul's prefix); a failing item's
//   redo goes to its holder at the run's end (+ c_run if the run covered more than one). The lead has one slot of its own for
//   its in-piece tests until the commit; in-piece tests stretch a piece by 1 + (c/W)(max(1, n/K') - 1) (B, least favourable).
// D75 idle sessions: own redo, another's redo if sooner (after a fresh start), the far-end piece, else stay on the seat. No
//   copies in the pass run (A1); the first landing of a piece id is kept, a later one dropped (A4).
function fast(job, o, j, r) {
  const F = job.F, g = o.g ?? G, st = streams(j, r, o), cw = o.freeCheck ? 0 : job.cw;
  // sensitivity overrides (KIT_SPEED_SENS); every default leaves the judged run as it was
  const Q = o.q ?? q, KK = o.freeCheck ? 1e9 : K, CAPv = o.cap ?? CAP, SF = o.startFixed ?? START_FRESH * (o.startMul ?? 1);
  const rsd = (t) => (o.startFixed != null ? Math.max(0, o.startFixed - t) : o.startMul != null && o.startMul !== 1 ? (o.startMul === 0 ? 0 : resid(t / o.startMul) * o.startMul) : resid(t));
  let p = job.p, a = job.a; if (o.pDouble) { p *= 2; a /= 2; }
  const laneOn = !o.laneOff, chk = o.freeCheck ? 0 : laneOn ? (o.shards ? job.crun * 1.15 / KK : job.crun) : job.c, rdel = laneOn ? 2 * chk : chk;
  const size = job.sizes ? job.sizes.slice() : new Array(p).fill(a); let norm = 1;
  if (o.spread) { const f = size.map(() => Math.exp(SIGMA * nrm(st.work))); norm = f.reduce((x, y) => x + y, 0) / p; for (let i = 0; i < p; i++) size[i] = a * f[i] / norm; }
  const pc = size.map(() => ({ by: [], fin: -1, finBy: null, valid: false, copied: false }));
  const lead = { lead: true, st: 'working', spawn: 0, ws: F, end: F + size[0], item: { t: 'p', k: 0 }, s0: 0, stopAt: -1 };
  pc[0].by.push(lead);
  const S = [lead], redo = [], waiting = [], runs = [];
  let ln = 1, lo = 1, hi = p - 1, committed = false, named = false, now = F, tick = F, nsp = 0, nFin = 0, sumFin = 0, busy = 0, lastLand = F, T = -1, nTop = 0;
  const unst = () => Math.max(0, hi - lo + 1);
  const ahat = () => (o.aKnown ? a : nFin ? sumFin / nFin : Math.max(0, now - lead.ws));
  const stretch = (s) => {
    if (!cw) return 1; let n = 1, nh = s.lead ? 0 : 1;
    for (const x of S) if (x !== s && x.st === 'working') { n++; if (!x.lead) nh++; }
    if (!committed && !o.leadSlotOff) return s.lead ? 1 : 1 + cw * (Math.max(1, nh / (KK - 1)) - 1);
    return 1 + cw * (Math.max(1, n / KK) - 1);
  };
  const work = (s, k) => (o.startSplit && !s.lead ? s.s0 : 0) + size[k] * stretch(s);
  const begin = (s, item, dur) => { s.st = 'working'; s.item = item; s.ws = now; s.end = now + dur; };
  const spawnAt = (t) => {
    const s0 = st.startOf(nsp++), s = { lead: false, st: 'starting', spawn: t, ready: o.startSplit ? t : t + s0, s0, ws: 0, end: 0, item: null, res: -1, stopAt: -1 };
    if (o.lateOff && unst() > 0) { const k = hi--; s.res = k; pc[k].by.push(s); }
    S.push(s);
  };
  const alive = () => { let n = 0; for (const s of S) if (s.st !== 'stopped') n++; return n; };
  const startRuns = () => { while (busy < KK && waiting.length) { runs.push({ end: now + chk, items: waiting.splice(0) }); busy++; } };
  const landItem = (k, holder, defer) => {
    lastLand = now;
    if (!laneOn) { if (st.fail() < Q) redo.push({ k, size: RHO * size[k], rel: now + chk, holder }); else pc[k].valid = true; return; }
    waiting.push({ k, holder }); if (!defer) startRuns();
  };
  const runEnd = (R) => {
    busy--;
    for (const it of R.items) { if (st.fail() < Q) redo.push({ k: it.k, size: RHO * size[it.k], rel: now + (R.items.length > 1 ? chk : 0), holder: it.holder }); else pc[it.k].valid = true; }
  };
  const drop = (x) => { x.st = 'free'; x.item = null; };
  const doCommit = () => {
    committed = true;
    for (let k = 0; k < p; k++) if (pc[k].fin >= 0) landItem(k, pc[k].finBy, true);
    startRuns();
    for (const x of S) if (x.st === 'working' && x.item.t === 'p' && pc[x.item.k].fin >= 0) { const P = pc[x.item.k]; P.by.splice(P.by.indexOf(x), 1); drop(x); }
  };
  const fin = (s) => {
    const it = s.item; drop(s);
    if (it.t === 'r') { landItem(it.k, s); return; }
    const P = pc[it.k]; P.by.splice(P.by.indexOf(s), 1);
    if (P.fin >= 0) return;                                            // a later finish of a finished piece: discarded (A4)
    P.fin = now; P.finBy = s; nFin++; sumFin += now - s.ws - (o.startSplit && !s.lead ? s.s0 : 0);
    for (const x of [...P.by]) if (committed || !x.lead) { P.by.splice(P.by.indexOf(x), 1); drop(x); }   // copies stop; the uncommitted lead goes on
    if (committed) landItem(it.k, s);
  };
  const estEnd = (x) => Math.max(now, x.ws + (x.item.t === 'p' ? ahat() : x.item.size));
  const takeRedo = (s) => {
    let own = null; for (const x of redo) if (x.rel <= now + EPS && x.holder === s && (!own || x.rel < own.rel)) own = x;
    if (own) { redo.splice(redo.indexOf(own), 1); begin(s, { t: 'r', k: own.k, size: own.size }, own.size); return true; }
    for (const x of [...redo].sort((u, v) => u.rel - v.rel)) {
      if (x.rel > now + EPS || x.holder.st !== 'working') continue;   // a free holder takes its own redo
      if (now + SF + x.size <= Math.max(estEnd(x.holder), x.rel) + x.size) { redo.splice(redo.indexOf(x), 1); begin(s, { t: 'r', k: x.k, size: x.size }, SF + x.size); return true; }
    }
    return false;
  };
  const takeBack = (s) => {
    let h = null; for (const x of S) if (x.st === 'starting' && x.res >= 0 && (!h || x.spawn < h.spawn)) h = x;   // by elapsed start: what a session sees
    if (!h) return false;
    h.st = 'stopped'; h.stopAt = now; const k = h.res; h.res = -1; const P = pc[k]; P.by.splice(P.by.indexOf(h), 1); P.by.push(s); begin(s, { t: 'p', k }, work(s, k)); return true;
  };
  const copy = (s) => {
    let best = null;
    for (const x of S) if (x !== s && x.st === 'working' && x.item.t === 'p' && !(x.lead && !committed)) { const P = pc[x.item.k]; if (P.copied || P.fin >= 0 || P.by.length > 1) continue; if (!best || x.ws > best.ws) best = x; }
    if (!best) return false;
    const k = best.item.k; pc[k].copied = true; pc[k].by.push(s);
    begin(s, { t: 'p', k }, (o.startSplit ? s.s0 : 0) + a * Math.exp(SIGMA * nrm(st.work)) / norm * stretch(s)); return true;
  };
  const takeH = (s) => {
    if (s.res >= 0) { const k = s.res; s.res = -1; if (pc[k].fin < 0) { begin(s, { t: 'p', k }, work(s, k)); return true; } pc[k].by.splice(pc[k].by.indexOf(s), 1); }
    if (committed && takeRedo(s)) return true;
    if (unst() > 0) { const k = hi--; pc[k].by.push(s); begin(s, { t: 'p', k }, work(s, k)); return true; }
    if (o.lateOff && takeBack(s)) return true;
    if (o.copies && copy(s)) return true;
    s.st = 'idle'; return false;
  };
  const takeLead = () => {
    if (!committed) {
      if (ln >= p) { T = now; return false; }                          // the stock path is done: never committed
      const k = ln++; if (k === lo) lo++; pc[k].by.push(lead); begin(lead, { t: 'p', k }, work(lead, k)); return true;
    }
    if (takeRedo(lead)) return true;
    if (unst() > 0) { const k = lo++; pc[k].by.push(lead); begin(lead, { t: 'p', k }, work(lead, k)); return true; }
    if (o.lateOff && takeBack(lead)) return true;
    lead.st = 'idle'; return false;
  };
  const dispatch = () => {
    if ((lead.st === 'free' || lead.st === 'idle') && !takeLead() && T >= 0) return;
    for (const s of S) if (!s.lead && (s.st === 'free' || s.st === 'idle')) takeH(s);
  };
  // B1's gate: the upper value with the helpers past their start, against the stock path's own finish.
  const gate = () => {
    let past = false; for (const s of S) if (!s.lead && s.st !== 'starting' && s.st !== 'stopped') { past = true; break; }
    if (!past) return;
    const ah = ahat(); if (!(ah > 0)) return;
    const leadEnd = Math.max(now, lead.ws + ah), Tst = leadEnd + ah * (p - ln);
    const e = [], hold = [], L = []; let U = unst();
    const dup = lead.st === 'working' && pc[lead.item.k].fin >= 0;
    e.push(dup ? now : leadEnd); hold.push(dup ? 0 : 1); if (!dup) L.push(leadEnd);
    for (const s of S) {
      if (s.lead || s.st === 'stopped') continue;
      if (s.st === 'starting') { if (s.res >= 0) U++; continue; }
      if (s.st === 'working' && s.item.t === 'p' && pc[s.item.k].fin < 0) { const t = estEnd(s); e.push(t); hold.push(1); L.push(t); } else { e.push(now); hold.push(0); }
    }
    for (let i = 0; i < U; i++) { let k = 0; for (let m = 1; m < e.length; m++) if (e[m] < e[k]) k = m; e[k] += ah; hold[k]++; L.push(e[k]); }
    if (nFin) L.push(now);
    let Tl = now; for (const t of L) if (t > Tl) Tl = t;
    let wait = 0; if (laneOn && chk > 0) { let n = 0; for (const t of L) if (t >= Tl - chk) n++; if (n >= KK) wait = chk; }
    L.sort((x, y) => y - x); let rr = 0, pk = Q; for (const t of L) { const d = t + rdel + RHO * ah - Tl; if (d <= 0) break; rr += pk * d; pk *= 1 - Q; }
    let ok = Tl + wait + chk + rr / (1 - Q) < Tst - EPS;
    if (ok && !nFin && !o.aKnown) { let mh = 0; for (const h of hold) if (h > mh) mh = h; ok = 1 + (p - ln) > mh + Q * RHO / (1 - Q); }
    if (ok) { doCommit(); dispatch(); }
  };
  const name = () => {
    named = true; const U = p - ln, cost = U * g; lead.ws += cost; lead.end += cost;
    if (!o.eagerOff) for (let i = 0, h = Math.min(U, CAPv - 1); i < h; i++) spawnAt(now + cost);
    if (o.gateOff) doCommit();
  };
  const maybeName = () => { if (ln >= p) return; const ah = ahat(); if (ah > 0 && ah >= thr(p - ln, o.freeCheck ? 0 : job.crun, g, o.thrOpts) - 1e-6) name(); };
  // A2's online rule with the residual (after the commit; before it too when eager start is off): one more session while it
  // brings the predicted finish forward.
  const predictTop = (extra) => {
    const ah = ahat(), L = [], e = []; let helpers = 0;
    for (const s of S) {
      if (s.st === 'stopped') continue; if (!s.lead) helpers++;
      if (s.st === 'idle' || s.st === 'free') { e.push(now + (s.lead && extra ? g : 0)); continue; }
      if (s.st === 'starting') {
        const t = o.residualOff ? Math.max(now, s.spawn + SF) : now + rsd(now - s.spawn);
        if (s.res >= 0) { L.push(t + ah); e.push(t + ah); } else e.push(t); continue;
      }
      const t = estEnd(s) + (s.lead && extra ? g : 0); L.push(t); e.push(t);
    }
    if (extra) { helpers++; e.push(now + (o.residualOff ? SF : rsd(0))); }
    for (let i = 0, U = unst(); i < U; i++) { let k = 0; for (let m = 1; m < e.length; m++) if (e[m] < e[k]) k = m; e[k] += ah; L.push(e[k]); }
    let Tl = now; for (const t of L) if (t > Tl) Tl = t;
    if (!helpers) return Tl;
    L.sort((x, y) => y - x); let rr = 0, pk = Q; for (const t of L) { const d = t + rdel + RHO * ah - Tl; if (d <= 0) break; rr += pk * d; pk *= 1 - Q; }
    return Tl + chk + rr;
  };
  const topUps = () => {
    if (o.topUpOff || !named || (!committed && !o.eagerOff)) return;
    while (unst() > 0 && alive() < CAPv && predictTop(true) < predictTop(false) - EPS) { spawnAt(now); nTop++; if (lead.st === 'working') { lead.ws += g; lead.end += g; } }
  };
  const over = () => {
    if (!committed) return false;
    for (const P of pc) if (!P.valid) return false;
    if (redo.length || waiting.length || runs.length) return false;
    for (const s of S) if (s.st === 'working' && s.item.t === 'r') return false;
    return true;
  };
  if (o.namingAtF) name();
  for (let guard = 0; guard < 5e6; guard++) {
    for (const s of S) if (s.st === 'working' && s.end <= now + EPS) fin(s);
    for (let i = runs.length - 1; i >= 0; i--) if (runs[i].end <= now + EPS) runEnd(runs.splice(i, 1)[0]);
    startRuns();
    for (const s of S) if (s.st === 'starting' && s.ready <= now + EPS) s.st = 'free';
    dispatch(); if (T >= 0) break;
    if (named && !committed) { if (o.log) o.log.push(now); if (o.never) { /* never commit */ } else if (o.commitAt !== undefined) { if (now >= o.commitAt - EPS) { doCommit(); dispatch(); } } else gate(); }
    if (!named) { maybeName(); dispatch(); }
    if (tick <= now + EPS) { topUps(); dispatch(); tick = now + TICK; }
    if (T >= 0) break;
    if (over()) { T = laneOn ? now : lastLand + chk; break; }
    let tn = Infinity;
    for (const s of S) { if (s.st === 'working' && s.end < tn) tn = s.end; else if (s.st === 'starting' && s.ready < tn) tn = s.ready; }
    for (const x of redo) if (x.rel > now + EPS && x.rel < tn) tn = x.rel;
    for (const R of runs) if (R.end < tn) tn = R.end;
    if (!named) { if (!nFin && !o.aKnown && ln < p) { const tN = lead.ws + thr(p - ln, o.freeCheck ? 0 : job.crun, g, o.thrOpts); if (tN > now + EPS && tN < tn) tn = tN; } }   // the instant a-hat reaches A*
    else if ((!committed || (!o.topUpOff && unst() > 0 && alive() < CAPv)) && tick < tn) tn = Math.max(tick, now);
    if (tn === Infinity) throw new Error(`stalled: job ${j} replay ${r}`);
    now = Math.max(now, tn);
  }
  if (T < 0) throw new Error(`no end: job ${j} replay ${r}`);
  let paid = T; for (const s of S) if (!s.lead && s.spawn < T) paid += (s.stopAt >= 0 ? Math.min(s.stopAt, T) : T) - s.spawn;
  return { T, paid, named, committed, helpers: nsp, top: nTop };
}
// D71's threshold: the smallest part time a at which naming now (U pieces left, the lead's current piece ending now, a-hat = a)
// beats stock's U·a in expectation by two standard errors, over N_TAB replays of the design itself.
const TAB = new Map();
function thr(U, crun, g, to) {
  const key = U + '|' + crun + '|' + g + (to ? '|' + JSON.stringify(to) : ''); if (TAB.has(key)) return TAB.get(key);
  const cond = (a) => {
    const jt = { W: U * a, F: 0, p: U + 1, a, sizes: [0, ...new Array(U).fill(a)], c: crun, crun, cw: 0 }; let s = 0, s2 = 0;
    for (let r = 0; r < N_TAB; r++) { const x = U * a - fast(jt, { namingAtF: true, aKnown: true, g, ...to }, 900001 + U, r).T; s += x; s2 += x * x; }
    const m = s / N_TAB, sd = Math.sqrt(Math.max(0, s2 / N_TAB - m * m)); return m - 2 * sd / Math.sqrt(N_TAB) > 0;
  };
  let lo = 0.5, hi = 4e4, A = Infinity;
  if (cond(hi)) { for (let it = 0; it < 12; it++) { const mid = Math.sqrt(lo * hi); if (cond(mid)) hi = mid; else lo = mid; } A = hi; }
  TAB.set(key, A); return A;
}
// Sensitivity row i: the commit gate told the truth. A never-commit run gives the finish without a commit and the moments the gate would
// look; 13 evenly spread moments are tried (a commit too late gains nothing, so the benefit is not monotone in the moment), the first at
// which committing gives a true finish below the never-commit one is refined by bisection back to the last moment that did not, and the
// result is that finish (the never-commit one if none). Nested runs share the draws of the replay (the prefix before a commit is the same).
function fastTruth(job, o, j, r) {
  const lg = [], base = fast(job, { ...o, truth: false, never: true, log: lg }, j, r), c = [...new Set(lg)];
  if (!c.length) return base;
  const at = (i) => fast(job, { ...o, truth: false, commitAt: c[i] }, j, r), better = (x) => x.T < base.T - EPS;
  const step = Math.max(1, Math.ceil((c.length - 1) / 12)); let prev = -1;
  for (let i = 0; ; i = Math.min(c.length - 1, i + step)) {
    const x = at(i);
    if (better(x)) { let lo = prev + 1, hi = i, xh = x; while (lo < hi) { const m = (lo + hi) >> 1, xm = at(m); if (better(xm)) { hi = m; xh = xm; } else lo = m + 1; } return xh; }
    if (i === c.length - 1) return base; prev = i;
  }
}
function after(job, o, N) {
  if (job.p < 2 || job.W - job.F <= 0) return { T: job.W, paid: job.W, named: 0, committed: 0, helpers: 0, T400: job.W };
  let sT = 0, sP = 0, nN = 0, nC = 0, nH = 0, T400 = null;
  for (let r = 0; r < N; r++) { const x = (o.truth ? fastTruth : fast)(job, o, job.i, r); sT += x.T; sP += x.paid; nN += x.named; nC += x.committed; nH += x.helpers; if (r + 1 === N_VAR) T400 = sT / N_VAR; }
  return { T: sT / N, paid: sP / N, named: nN / N, committed: nC / N, helpers: nH / N, T400: T400 ?? sT / N };
}

// ---- The jobs, the line, the pass and the variants
function lineOf(W, F, grain, c) { const span = F + (W - F) / grain + c; const P = Math.max(1, Math.min(grain, Math.floor(W / span))); return { P, line: Math.max(1, W / (W / P + span)) }; }
const METHODS = [['eagerOff', 'eager start off (online start, D68 with the residual)', { eagerOff: true }], ['gateOff', 'commit gate off (merged as landed)', { gateOff: true }],
  ['laneOff', 'per-piece runs off (one final check c, redo at landing + c)', { laneOff: true }], ['lateOff', 'late binding off (bound at spawn, take-back by elapsed start)', { lateOff: true }],
  ['residualOff', 'residual predictor off (a start ends at spawn + 208 s)', { residualOff: true }], ['topUpOff', 'top-up sessions off', { topUpOff: true }],
  ['namingAtF', 'naming gate off (every piece named at F, as B wrote it)', { namingAtF: true }], ['leadSlotOff', 'lead slot off (the lead shares the lane)', { leadSlotOff: true }]];
const VARIANTS = [['indep', 'starts independent (no shared factor)', { icc: 0 }], ['startSplit', 'the start all piece reading (A ii)', { startSplit: true }],
  ['spread', 'work spread as counted (count 11)', { spread: true }], ['spreadCopies', 'work spread, copies on idle seats (A iii)', { spread: true, copies: true }],
  ['shards', 'final run in 4 shards (c_run 1.15/4)', { shards: true }], ['g20', 'naming 20 s a piece (count 12a p90)', { g: G_HI }],
  ['warm', 'warm pool: every start 10 % shorter (count 12b)', { warm: true }], ['fixed', 'start fixed at 208 s', { fixedStart: true }],
  ['aKnown', 'told the true piece time', { aKnown: true }], ['pDouble', 'pieces doubled (favourable bound)', { pDouble: true }]];
const OUTF = path.join(HERE, 'per-job-fast.json'); const SENS = !!process.env.KIT_SPEED_SENS;
let rows;
if (process.env.KIT_SPEED_REUSE && fs.existsSync(OUTF)) rows = JSON.parse(fs.readFileSync(OUTF, 'utf8')).rows;
else if (!SENS) {
  const C7R = OUT('count7-fourhour').rows, CR = C12.cRun; const t0 = Date.now();
  let jobs = C7R.map((x, i) => { const p = Math.max(1, Math.round(x.p)), a = (x.W - x.F) / p, cr = CR[i]; return { i, cls: x.cls, W: x.W, F: x.F, p, a, c: x.c, crun: cr && cr.matched && cr.longestFull > 0 ? cr.longestFull : x.c, cw: x.W > 0 ? x.c / x.W : 0 }; });
  if (SMOKE) jobs = jobs.filter((x) => x.p >= 2).filter((_, k) => k % 26 === 0);
  rows = [];
  for (const job of jobs) {
    const { P, line } = lineOf(job.W, job.F, job.p, job.c), exempt = q * (job.c + RHO * job.a) > job.W / P, Tlim = Math.min(job.W, job.F + Math.ceil(job.p / CAP) * job.a + job.c);
    const n = after(job, {}, N_JOB), b = before(job, job.i, N_JOB), bv = before(job, job.i, N_VAR, true);
    const row = { i: job.i, cls: job.cls, W: job.W, F: job.F, p: job.p, a: job.a, c: job.c, crun: job.crun, P, line, exempt, Tlim, T: n.T, T400: n.T400, paid: n.paid, named: n.named, committed: n.committed, helpers: n.helpers, bT: b.T, bPaid: b.paid, bvT: bv.T, m: {}, v: {} };
    for (const [k, , o] of METHODS) row.m[k] = after(job, o, N_VAR).T;
    for (const [k, , o] of VARIANTS) row.v[k] = after(job, o, N_VAR).T;
    rows.push(row);
    if (rows.length % 25 === 0) console.log(`... ${rows.length} of ${jobs.length} jobs, ${Math.round((Date.now() - t0) / 1000)} s, thresholds ${TAB.size}`);
  }
  if (!SMOKE) fs.writeFileSync(OUTF, JSON.stringify({ terms: { START_FRESH, q, RHO, CAP, K, ICC, SIGMA, G, G_HI, WARM, N_JOB, N_VAR, N_TAB, TICK }, thresholds: Object.fromEntries(TAB), rows }, null, 1));
}

// ---- The numbers
const f2 = (x) => (Number.isFinite(x) ? (+x).toFixed(2) : '-');
const qt = (arr, f) => { const b = arr.filter(Number.isFinite).sort((x, y) => x - y); return b.length ? b[Math.min(b.length - 1, Math.floor(f * b.length))] : NaN; };
const BINS = [['under 7', 0, 7], ['7-20', 7, 20], ['20-40', 20, 40], ['40-98', 40, 98], ['98-240', 98, 240], ['over 240', 240, Infinity]];
const bin = (r) => BINS.find(([, l, h]) => r.W / 60 >= l && r.W / 60 < h)[0];
const slower = (r, T) => T > r.W * (1 + 1e-9), reaches = (r, T) => r.W / T >= r.line - 1e-9, up = (r) => r.line > 1 + 1e-9;
function stats(rs, get) {
  const T = rs.map(get), ok = rs.map((r, k) => Number.isFinite(T[k]));
  const sc = rs.map((r, k) => r.Tlim / T[k]), su = rs.map((r, k) => r.W / T[k]), need = rs.filter((r) => up(r) && !r.exempt);
  return { jobs: rs.length, slower: rs.filter((r, k) => ok[k] && slower(r, T[k])).length, lineUp: rs.filter(up).length, exempt: rs.filter((r) => up(r) && r.exempt).length,
    need: need.length, reach: need.filter((r) => reaches(r, get(r))).length, scoreMed: qt(sc, 0.5), scoreP10: qt(sc, 0.1), speedMed: qt(su, 0.5), speedMean: su.reduce((x, y) => x + y, 0) / su.length,
    faster: rs.filter((r, k) => T[k] < r.W * (1 - 1e-9)).length };
}
if (SENS) {
  // ---- Sensitivity (KIT_SPEED_SENS=1): the speed-first design with one simulated cost changed; N_VAR replays a job as the printed-beside rows
  const C7R = OUT('count7-fourhour').rows, CR = C12.cRun;
  let jobs = C7R.map((x, i) => { const p = Math.max(1, Math.round(x.p)), a = (x.W - x.F) / p, cr = CR[i]; return { i, cls: x.cls, W: x.W, F: x.F, p, a, c: x.c, crun: cr && cr.matched && cr.longestFull > 0 ? cr.longestFull : x.c, cw: x.W > 0 ? x.c / x.W : 0 }; });
  if (SMOKE) jobs = jobs.filter((x) => x.p >= 2).filter((_, k) => k % 26 === 0);
  const all0 = { startMul: 0, q: 0, g: 0, freeCheck: true };
  const SROWS = [['a', 'the design itself (same replays)', {}], ['b', 'every start 0', { startMul: 0 }], ['c', 'every start halved', { startMul: 0.5 }], ['d', 'every start a fixed 30 s', { startFixed: 30 }],
    ['e', 'redo off (q = 0)', { q: 0 }], ['f', 'naming cost 0 (g = 0)', { g: 0 }], ['g', 'the check free (c_run 0, no lane wait, no in-piece stretch)', { freeCheck: true }], ['h', 'no limit on sessions at once', { cap: 1e9 }],
    ['i', 'commit gate told the truth (bisection over true finishes)', { truth: true }], ['j', 'b, e, f, g together (all overheads off)', all0], ['k', 'b alone, D71 threshold recomputed for start 0', { startMul: 0, thrOpts: { startMul: 0 } }]];
  const rs = jobs.map((job) => { const { P, line } = lineOf(job.W, job.F, job.p, job.c), exempt = Q0() * (job.c + RHO * job.a) > job.W / P, Tlim = Math.min(job.W, job.F + Math.ceil(job.p / CAP) * job.a + job.c); return { job, i: job.i, cls: job.cls, W: job.W, F: job.F, p: job.p, P, line, exempt, Tlim, S: {}, N: {}, C: {} }; });
  function Q0() { return q; }
  const t0 = Date.now();
  for (const [k, , o] of SROWS) { for (const r of rs) { const x = after(r.job, o, N_VAR); r.S[k] = x.T; r.N[k] = x.named; r.C[k] = x.committed; } console.log(`... row ${k} done, ${Math.round((Date.now() - t0) / 1000)} s, thresholds ${TAB.size}`); }
  const grp = [['all', rs], ...BINS.map(([n]) => [n, rs.filter((r) => bin(r) === n)])];
  console.log(`Sensitivity: the speed-first design with one simulated cost changed, ${rs.length} jobs, ${N_VAR} replays a job (same streams as the printed-beside rows). W/T = job's stock time over the simulated time.`);
  console.log('columns: slower, reach (of line>1 not exempt), score T_lim/T median and p10, W/T median by size (' + BINS.map(([n]) => n).join(' | ') + '), W/T mean by size then overall');
  for (const [k, label, ] of SROWS) { const gt = (r) => r.S[k], s = Object.fromEntries(grp.map(([n, x]) => [n, stats(x, gt)]));
    console.log(`${k}. ${label.padEnd(58)} slower ${String(s.all.slower).padStart(3)} reach ${String(s.all.reach).padStart(3)} score ${f2(s.all.scoreMed)} p10 ${f2(s.all.scoreP10)} | W/T median ${BINS.map(([n]) => f2(s[n].speedMed)).join(' ')} all ${f2(s.all.speedMed)} | W/T mean ${BINS.map(([n]) => f2(s[n].speedMean)).join(' ')} all ${f2(s.all.speedMean)}`); }
  { const s = Object.fromEntries(grp.map(([n, x]) => [n, stats(x, (r) => r.Tlim)]));
    console.log(`l. ${'the job own speed limit T_lim (no simulation, the ceiling)'.padEnd(58)} slower ${String(s.all.slower).padStart(3)} reach   - score 1.00 p10 1.00 | W/T median ${BINS.map(([n]) => f2(s[n].speedMed)).join(' ')} all ${f2(s.all.speedMed)} | W/T mean ${BINS.map(([n]) => f2(s[n].speedMean)).join(' ')} all ${f2(s.all.speedMean)}`); }
  { const sp = rs.filter((r) => r.p >= 2 && r.W - r.F > 0), md = (v) => f2(qt(v, 0.5));
    for (const k of ['a', 'j']) console.log(`diagnosis row ${k}: ${sp.length} split jobs; mean share of replays named ${f2(sp.reduce((x, r) => x + r.N[k], 0) / sp.length)}, committed ${f2(sp.reduce((x, r) => x + r.C[k], 0) / sp.length)}; median T/T_lim ${md(sp.map((r) => r.S[k] / r.Tlim))}; median (T - T_lim)/a ${md(sp.map((r) => (r.S[k] - r.Tlim) / r.job.a))}; jobs with T within 1 % of T_lim ${sp.filter((r) => r.S[k] <= r.Tlim * 1.01).length}`); }
  process.exit(0);
}
const groups = [['all', rows], ...BINS.map(([n]) => [n, rows.filter((r) => bin(r) === n)])];
const DESIGNS = [['after', (r) => r.T], ['before', (r) => r.bT], ['beforeVisible', (r) => r.bvT], ...METHODS.map(([k]) => ['m:' + k, (r) => r.m[k]]), ...VARIANTS.map(([k]) => ['v:' + k, (r) => r.v[k]]), ['after400', (r) => r.T400]];
const summary = Object.fromEntries(DESIGNS.map(([k, get]) => [k, Object.fromEntries(groups.map(([n, rs]) => [n, stats(rs, get)]))]));
const paidBy = Object.fromEntries(groups.map(([n, rs]) => [n, { after: qt(rs.map((r) => r.paid / r.W), 0.5), afterMax: Math.max(...rs.map((r) => r.paid / r.W)), before: qt(rs.map((r) => r.bPaid / r.W), 0.5) }]));
if (!process.env.KIT_SPEED_REUSE && !SMOKE) { const j = JSON.parse(fs.readFileSync(OUTF, 'utf8')); j.summary = summary; j.paidBy = paidBy; fs.writeFileSync(OUTF, JSON.stringify(j, null, 1)); }

console.log(`terms: starts drawn from count 5's ${STARTS.length} (median ${START_FRESH} s), shared factor per job ICC ${ICC} (count 11); q ${q}, rho ${f2(RHO)}; cap ${CAP}; lane ${K} slots; naming ${G} s a piece; c_run per job (count 12c); decisions every ${TICK} s; ${N_JOB} replays a job (${N_VAR} for each variant), thresholds over ${N_TAB}`);
const sA = summary.after, sB = summary.before;
console.log('Every held job (count 7) by size W in minutes; before = the repaired design (D68, D69) under the same drawn starts; after = the speed-first design.');
console.log('size        jobs  line>1 exempt | slower b/a | reach b/a (of line>1 not exempt) | score T_lim/T median b/a | p10 b/a   | W/T median b/a | W/T mean b/a | paid/W median b/a');
for (const [n] of groups) { const a = sA[n], b = sB[n]; console.log(`${n.padEnd(10)} ${String(a.jobs).padStart(5)} ${String(a.lineUp).padStart(6)} ${String(a.exempt).padStart(6)} | ${String(b.slower).padStart(4)} ${String(a.slower).padStart(4)}  | ${String(b.reach).padStart(4)} ${String(a.reach).padStart(4)} of ${String(a.need).padStart(3)}                 | ${f2(b.scoreMed)} ${f2(a.scoreMed)}                | ${f2(b.scoreP10)} ${f2(a.scoreP10)} | ${f2(b.speedMed)} ${f2(a.speedMed)}      | ${f2(b.speedMean)} ${f2(a.speedMean)}  | ${f2(paidBy[n].before)} ${f2(paidBy[n].after)} (max ${f2(paidBy[n].afterMax)})`); }
const named = rows.filter((r) => r.p >= 2); console.log(`split jobs (p >= 2): ${named.length}; mean share of replays named ${f2(named.reduce((x, r) => x + r.named, 0) / named.length)}, committed ${f2(named.reduce((x, r) => x + r.committed, 0) / named.length)}; before with the take-back by elapsed start (visible): slower ${summary.beforeVisible.all.slower}, reach ${summary.beforeVisible.all.reach}, score median ${f2(summary.beforeVisible.all.scoreMed)}`);
console.log(`Each method's share (criterion 3): the design with that method off, ${N_VAR} replays a job; the design itself over the same replays: score median ${f2(summary.after400.all.scoreMed)}, p10 ${f2(summary.after400.all.scoreP10)}, slower ${summary.after400.all.slower}, reach ${summary.after400.all.reach}`);
const lineOfD = (k, label) => { const s = summary[k]; console.log(`${label.padEnd(64)} slower ${String(s.all.slower).padStart(3)}  reach ${String(s.all.reach).padStart(3)}  score ${f2(s.all.scoreMed)} p10 ${f2(s.all.scoreP10)}  W/T median by size ${BINS.map(([n]) => f2(s[n].speedMed)).join(' ')}`); };
lineOfD('after400', 'the design (same replays)');
for (const [k, label] of METHODS) lineOfD('m:' + k, label);
console.log('Printed beside, no pass:');
for (const [k, label] of VARIANTS) lineOfD('v:' + k, label);
if (process.env.KIT_SPEED_NUMBERS || SMOKE) process.exit(0);

// ---- The speed-first pass criterion (fixed in the state file before any design of the round)
let ok = true; const fail = (m) => { ok = false; console.log('FAIL ' + m); };
const nm = (r, T) => `${r.cls} job W ${Math.round(r.W)} s p ${r.p} line ${f2(r.line)} W/T ${f2(r.W / T)}`;
const c1 = rows.filter((r) => slower(r, r.T)), c2 = rows.filter((r) => up(r) && !r.exempt && !reaches(r, r.T));
if (c1.length) fail(`criterion 1, never slower than stock: ${c1.length} of ${rows.length} slower (${c1.slice(0, 3).map((r) => nm(r, r.T)).join('; ')})`); else console.log(`PASS criterion 1, never slower than stock: 0 of ${rows.length} slower`);
if (c2.length) fail(`criterion 2, every job with a line above 1 reaches it: ${sA.all.reach} of ${sA.all.need} do, ${c2.length} do not (${c2.slice(0, 3).map((r) => nm(r, r.T)).join('; ')}); exempt ${sA.all.exempt}`); else console.log(`PASS criterion 2, every job with a line above 1 reaches it: ${sA.all.need} of ${sA.all.need} (exempt ${sA.all.exempt})`);
console.log(`criterion 3 (reported, no threshold): score T_lim/T median ${f2(sA.all.scoreMed)}, p10 ${f2(sA.all.scoreP10)} (before ${f2(sB.all.scoreMed)}, ${f2(sB.all.scoreP10)})`);

// ---- Form checks on the hypothesis and the state file
const H = path.join(REPO, 'docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md');
const ST = path.join(REPO, 'research-tree/build/KIT-SPEED-STATE.md');
const h = fs.existsSync(H) ? fs.readFileSync(H, 'utf8') : ''; const st = fs.readFileSync(ST, 'utf8');
if (!h) fail('hypothesis missing');
for (const mName of ['throughput', 'efficiency', 'token count', 'token cost', 'time taken', 'quality', 'hallucinations'])
  if (!new RegExp('^\\|\\s*' + mName + '\\s*\\|[^\\n]*\\|', 'im').test(h)) fail('no line row for measure: ' + mName); else console.log('PASS measure line: ' + mName);
if (!/^## The speed-first pass criterion/m.test(st)) fail('the speed-first pass criterion not in the state file'); else console.log('PASS the speed-first pass criterion written in the state file');
if (!/^## The speed-first pass criterion/m.test(h)) fail('the speed-first pass criterion not copied into the hypothesis'); else console.log('PASS the speed-first pass criterion copied into the hypothesis');
try { const out = execFileSync('node', [path.join(REPO, 'research-tree/build/units/kit-design/machine/check-machine.mjs')], { encoding: 'utf8', timeout: 170000 }); const last = out.trim().split('\n').pop(); if (/ALL PASS/.test(out)) console.log('PASS machine checker: ' + last); else fail('machine checker: ' + last); } catch (e) { fail('machine checker exited ' + e.status); }
try { const out = execFileSync('node', [path.join(REPO, 'tools/check-hypothesis.mjs'), H], { encoding: 'utf8', timeout: 60000 }); console.log('PASS check-hypothesis: ' + out.trim().split('\n').pop()); } catch (e) { fail('check-hypothesis: ' + String(e.stdout || e.message).trim().split('\n').slice(-3).join(' | ')); }
console.log(ok ? 'ALL PASS' : 'NOT PASSED'); process.exit(ok ? 0 : 1);
