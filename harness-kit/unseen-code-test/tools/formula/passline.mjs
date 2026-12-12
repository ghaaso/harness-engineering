// The pass line for any job, with the three inputs measured on 11 December (12 December 2026; stage 1c).
// "Pays": the gate leaves the plain session and the median speed-up over 600 draws is at least the target (1.5, the
// gate of FORMULA-PAPER-PLAN 2d). The pass line is the least plain-session pace (seconds a counted place) at which a job
// pays, with the job's own places, share through one hand and whole check fixed, every other input drawn.
// A program that computes: estimates, nothing is run.
//
// For a later program:
//   import { passLine, speedup } from './passline.mjs';
//   passLine({ places: 900, share: 0.12, check: 400 })            -> { pace, plainMinutes, route, median, tenth } (pace null: none up to 60 s)
//   passLine({ places, share, check, lanes: 50, slots: 16, kind: 'linked', target: 2, parts: 3.67, mode: 'old' })
//   speedup({ places, share, check }, pace)                        -> { route, median, q10, q90 }
// places are counted places (parts of a definition); a plan's places (definitions) are about 2.7 times fewer (2.0 to 3.6).
// Command line (added for this folder): see the usage printed by `node passline.mjs`.
import fs from 'node:fs'; import path from 'node:path';
import * as M from './model.mjs';

const ND = 600;
const PACES = [0.3, 0.5, 1, 2, 3, 5, 8, 13, 21, 34, 60];
const drawCache = new Map();
function drawsOf(kind) {
  const key = M.MODE + ':' + kind;
  if (!drawCache.has(key)) { const KS = Object.keys(M.KINDS); const r = M.rng(1000 + KS.indexOf(kind)); drawCache.set(key, Array.from({ length: ND }, () => M.drawInputs(r))); }
  return drawCache.get(key);
}
function overOf(job, pace) {
  const K = M.KINDS[job.kind || 'thought'];
  return { g: job.share, C: job.check, p: job.lanes || 16, c: job.slots || 4, ck: 1, parts: job.parts || 1, ...(pace ? { bq: pace / K.b } : {}) };
}
export function speedup(job, pace) {
  if (job.mode) M.setMode(job.mode);
  const kind = job.kind || 'thought', n = job.places, over = overOf(job, pace);
  const gt = M.gate(kind, n, over); const s = [];
  for (const v of drawsOf(kind)) { const x = M.withInputs(kind, n, v, over); s.push(M.plain(x) / M.routeTime(x, gt.route)); }
  return { route: gt.route, median: M.quant(s, 0.5), q10: M.quant(s, 0.1), q90: M.quant(s, 0.9) };
}
const pays = (r, target) => r.route !== 'plain' && r.median >= target;
export function passLine(job) {
  const target = job.target || 1.5;
  let prev = null, hit = null, hitR = null;
  for (const b of PACES) { const r = speedup(job, b); if (pays(r, target)) { hit = b; hitR = r; break; } prev = b; }
  if (hit === null) return { pace: null, upTo: PACES[PACES.length - 1] };
  if (prev !== null) {
    let lo = prev, hi = hit;
    for (let i = 0; i < 6; i++) { const mid = Math.sqrt(lo * hi); const r = speedup(job, mid); if (pays(r, target)) { hi = mid; hitR = r; } else lo = mid; }
    hit = hi;
  }
  const K = M.KINDS[job.kind || 'thought'];
  const x = M.centre(job.kind || 'thought', job.places, overOf(job, hit));
  return { pace: hit, plainMinutes: M.plain(x) / 60, route: hitR.route, median: hitR.median, tenth: hitR.q10, a: x.a, kindPace: K.b };
}

// ---------- command line (added for this folder; the original wrote the tables only) ----------
const isMain = (process.argv[1] || '').toLowerCase().endsWith('passline.mjs');
if (isMain) {
  const a = process.argv.slice(2);
  const flag = (k) => { const i = a.indexOf(k); return i >= 0 ? a[i + 1] : null; };
  const num = (k) => (flag(k) === null ? undefined : Number(flag(k)));
  if (a.includes('--tables')) { // the original's table writer: every kind, both widths; slow (minutes)
    const mode = a.includes('--old') ? 'old' : 'new';
    M.setMode(mode);
    const OUT = path.resolve(flag('--tables')); fs.mkdirSync(OUT, { recursive: true });
    const NS = [100, 200, 350, 600, 1000, 1500, 2000, 3000];
    const GS = [0.03, 0.06, 0.12, 0.2, 0.31, 0.45, 0.58, 0.7];
    const CS = [100, 300, 600, 1300];
    const CFGS = [{ id: '16/4', lanes: 16, slots: 4 }, { id: '50/16', lanes: 50, slots: 16 }];
    const KS = mode === 'old' ? M.KINDS_OLD : Object.keys(M.KINDS);
    const cells = [];
    const t0 = Date.now();
    for (const cf of CFGS) for (const kind of KS) for (const check of CS) for (const places of NS) for (const share of GS) {
      const r = passLine({ places, share, check, lanes: cf.lanes, slots: cf.slots, kind });
      cells.push({ cfg: cf.id, kind, check, places, share, pace: r.pace, plainMinutes: r.plainMinutes ?? null, route: r.route ?? null, median: r.median ?? null, tenth: r.tenth ?? null });
    }
    fs.writeFileSync(path.join(OUT, `passline-${mode}.txt`), JSON.stringify({ made: new Date().toISOString(), mode, paces: PACES, NS, GS, CS, cells }));
    console.log(mode, cells.length, 'cells', ((Date.now() - t0) / 1000).toFixed(0), 's');
  } else if (!a.includes('--places') || !a.includes('--share') || !a.includes('--check') || a.includes('--help')) {
    console.log(`usage: node passline.mjs --places N --share S --check C [--kind thought] [--lanes 16] [--slots 4] [--target 1.5] [--parts 1] [--old]
       node passline.mjs --places N --share S --check C --pace B [same options]
       node passline.mjs --tables <folder> [--old]      (the whole set of tables; takes minutes)
  --places N   the job's counted places outside tests (what ../count/count-job.mjs prints), not a plan's count of definitions
  --share S    the share of the work that goes through one hand (0 to 1), e.g. 0.12
  --check C    the seconds one whole check of the job takes
  --kind K     thought (places that need thought; the default, and the kind to read for unseen code), linked, like, cmd, recall
  --lanes, --slots   sessions side by side and checks side by side (default 16 and 4)
  --target T   the median speed-up that counts as paying (default 1.5)
  --pace B     the plain session's measured seconds a counted place; prints the speed-up there instead of the pass line
  --old        the earlier inputs (before the three measured on 11 December 2026), for comparison
  Without --pace: the least plain-session pace (seconds a counted place) at which the gate leaves the plain session
  and the median speed-up over 600 draws reaches the target. A computation: nothing is run, nothing is timed.`);
    process.exit(0);
  } else {
    if (a.includes('--old')) M.setMode('old');
    const job = { places: num('--places'), share: num('--share'), check: num('--check'), kind: flag('--kind') || 'thought', lanes: num('--lanes'), slots: num('--slots'), target: num('--target'), parts: num('--parts') };
    if (!M.KINDS[job.kind]) { console.log('unknown kind ' + job.kind + '; kinds: ' + Object.keys(M.KINDS).join(', ')); process.exit(2); }
    const f1 = (x) => (Math.abs(x) >= 10 ? x.toFixed(0) : x.toFixed(2));
    if (flag('--pace') !== null) {
      const r = speedup(job, Number(flag('--pace')));
      console.log(`at ${flag('--pace')} s a place: route ${r.route}, median speed-up ${f1(r.median)}, 10th ${f1(r.q10)}, 90th ${f1(r.q90)} (${job.places} places, ${job.share} through one hand, whole check ${job.check} s, kind ${job.kind}; estimate, nothing run)`);
    } else {
      const r = passLine(job);
      if (r.pace === null) console.log(`pass line: none up to ${r.upTo} s a place (${job.places} places, ${job.share} through one hand, whole check ${job.check} s, kind ${job.kind}): the plain session is kept at every pace tried`);
      else console.log(`pass line: ${r.pace.toFixed(1)} s a place (a plain session of about ${r.plainMinutes.toFixed(0)} minutes on the places); route ${r.route}, median speed-up ${f1(r.median)}, 10th ${f1(r.tenth)} (${job.places} places, ${job.share} through one hand, whole check ${job.check} s, kind ${job.kind}, target ${job.target || 1.5}; estimate, nothing run)`);
    }
  }
}
var DONE
DONE
