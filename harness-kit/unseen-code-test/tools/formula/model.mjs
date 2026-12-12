// MEASURED COPY (12 December 2026, stage 1c of KIT-PLAN-TO-THE-END-2026-12-11): ../carried/model.mjs with the three inputs
// measured on 11 December put in. setMode('old') gives the carried program's figures exactly (checked by moved.mjs);
// setMode('new') (the default) uses: (1) the planner's time anchored at the measured size, Href at 620 counted places
// (nine plans on three jobs, research-tree/build/units/kit-cut/CUT.md), in place of H350; (2) the plain session's time
// before its first edit, ta, drawn in its measured band (two runs, PACE.md), for the thought kind and the new recall kind;
// (3) the tokens a minute of a plain session, tokm (two runs), wherever tokens are counted (tokens a place = tokm x pace).
// New kind 'recall': code the model recalls, paced from the two timed runs. The form of every term is unchanged.
// The new inputs are drawn from a second generator, so the old inputs' draws are the same draws in both modes.
//
// The carried pipeline's formula: a copy of ../model.mjs (D260 on) with three terms changed for
// KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11 (D272 on). Changed: (1) ck: a session on a group is checkpointed by a
// program place by place (the design of 10 December, D152), so a session that ends early costs a start, not half its group;
// (2) parts: the whole check run in parts side by side (the first kit's kit-check: 3.67 of 4 measured on this PC);
// (3) pat: a share of single places written by a program from one rewrite (D132 lane 3, D138), not counted, 0 unless set.
// With ck 0, parts 1 and pat 0 this file computes exactly what ../model.mjs computes.
// A program that computes. No model is called, nothing is run. Every figure it gives is an estimate.
// Seconds everywhere. Marks: m measured, c counted or computed, fit fitted, assumed.

export const KINDS = {
  cmd:     { name: 'places moved by commands',  b: 0.63, a: 61,  tw: 4.4, vw: 1.05, e: 0.04, d: 1, tokp: 2400,
             src: 'm: one job, one run (the test by hand, 268 s for 328 places)' },
  like:    { name: 'many like places',          b: 1.47, a: 166, tw: 4.4, vw: 1.05, e: 0.04, d: 2, tokp: 26000,
             src: 'm: f1, one run' },
  linked:  { name: 'linked places',             b: 3.98, a: 198, tw: 4.4, vw: 1.3,  e: 0.23, d: 3, tokp: 40000,
             src: 'm: f2, one run' },
  thought: { name: 'places that need thought',  b: 7.0,  a: 150, tw: 7.3, vw: 1.5,  e: 0.30, d: 2, tokp: 60000,
             src: 'the report: 4.4 to 10 s a place on three small jobs; the write at its measured 90th', ta: 1 },
  recall:  { name: 'code the model recalls',    b: 1.29, a: 357, tw: 7.3, vw: 1.5,  e: 0.30, d: 2, tokp: 13300, ta: 1,
             src: 'm: two plain runs of recalled code (PACE.md): (1012.3 - 488)/646 = 0.81 and (1572.3 - 261)/637 = 2.06 s a place with each run own time to first edit, geometric middle 1.29; 1.34 and 2.23 with the old 150 s. The pipeline side as for places that need thought (the jobs were classed so).' },
};
export const KINDS_OLD = ['cmd', 'like', 'linked', 'thought'];

// Every input: centre, low, high, how it is known, where from. log: drawn on a log scale.
export const INPUTS_OLD = [
  // the plain session
  { k: 'bq',   c: 1,     lo: 0.74,  hi: 1.35,  log: 1, mark: 'm',       what: 'the plain session\'s seconds a place, as a factor on its kind\'s figure', src: 'two runs of one job differed 1.83 times (three pairs)' },
  { k: 'z',    c: 1,     lo: 1,     hi: 1.3,   log: 0, fixed: 1, mark: 'assumed', what: 'slowing of the plain session past 22 minutes (factor on the part beyond)', src: 'nothing longer than 22 minutes is measured; flat to 200 K' },
  // widths
  { k: 'serve',c: 1,     lo: 0.5,   hi: 1,     log: 0, mark: 'assumed', what: 'share of the lanes set that are really served', src: 'not measured with one sender; with a process a request 32 were not served as 32' },
  // one request
  { k: 'twq',  c: 1,     lo: 0.7,   hi: 1.66,  log: 1, mark: 'm',       what: 'a write\'s seconds through one sender, factor on 4.4 s (7.3 s for thought)', src: 'C1-LOGS: model part mean 4.4, median 3.1, 90th 7.3' },
  { k: 'tr',   c: 2.5,   lo: 1.9,   hi: 7.6,   log: 1, mark: 'm',       what: 'a look\'s seconds', src: 'C1-LOGS: model part 1.9; 7.6 with the old process start' },
  { k: 'vwq',  c: 1,     lo: 0.95,  hi: 1.35,  log: 1, mark: 'assumed', what: 'writes a place, factor on 1.05, 1.3, 1.5 by kind', src: 'tries 1.0 to 1.12 with two writers [m]; one writer never run' },
  // checks
  { k: 'sf',   c: 1,     lo: 0.3,   hi: 3,     log: 1, mark: 'assumed', what: 'the fast check of one place', src: 'field 1, D185: not measured on any codebase' },
  { k: 'C',    c: 300,   lo: 100,   hi: 1300,  log: 1, mark: 'm',       what: 'the whole check', src: '99 to 370 s (the kit v3 jobs); suites 275, 424, 1,256 s (Hono, Black, Vue core)' },
  { k: 'ushare',c: 0.6,  lo: 0.3,   hi: 1,     log: 0, mark: 'assumed', what: 'the tests that reach the job, as a share of the whole check', src: 'reach counted on 38 large jobs; seconds not' },
  { k: 'rhot', c: 0.8,   lo: 0.4,   hi: 1,     log: 0, mark: 'c',       what: 'share of those tests that can run only when nearly all places are in', src: 'MEASURED-HERE M2: the median test reaches 58 to 82 % of the reached places' },
  { k: 'rhog', c: 0.2,   lo: 0.05,  hi: 0.5,   log: 1, mark: 'assumed', what: 'share of the tests run again for one remake generation', src: 'none' },
  { k: 'G',    c: 2,     lo: 1,     hi: 3,     log: 0, mark: 'assumed', what: 'test generations (the first and the remakes)', src: 'field 1, D186: at most two remake generations' },
  { k: 'shard',c: 1,     lo: 1,     hi: 4,     log: 0, mark: 'assumed', what: 'slots the whole check is spread over', src: 'as built one; four heavy runs at once gave 3.67 of 4 [m]' },
  // places that fail, plan entries that are wrong
  { k: 'phi',  c: 0.006, lo: 0.002, hi: 0.037, log: 1, mark: 'm',       what: 'share of places one request and one remake leave', src: 'rounds redo: 6 to 8 of 1,044 with the build\'s faults out; 39 of 1,044 as built' },
  { k: 'ga',   c: 0.25,  lo: 0.0,   hi: 0.6,   log: 0, mark: 'assumed', what: 'share of those a writer with tools also leaves', src: 'field 3, D207: bound 0.21 from 0 of 13; 0.6 from a weaker session' },
  { k: 'salt', c: 150,   lo: 60,    hi: 600,   log: 1, mark: 'assumed', what: 'seconds of a writer with tools on one place', src: 'field 3: a start, 40 s, three checks; never run' },
  { k: 'thard',c: 300,   lo: 60,    hi: 1200,  log: 1, mark: 'assumed', what: 'seconds the last session needs for a place still open', src: 'none; the owner\'s "how often the last session also fails"' },
  { k: 'psi',  c: 0.004, lo: 0.002, hi: 0.017, log: 1, mark: 'm',       what: 'plan entries found wrong, a place', src: 'rounds redo: 2 to 6 of 1,044; 14 of 810 asked for something not given' },
  { k: 'ram',  c: 17,    lo: 5,     hi: 60,    log: 1, mark: 'fit',     what: 'places written again for one amended entry', src: 'one round of one job' },
  { k: 'late', c: 0.5,   lo: 0,     hi: 1,     log: 0, mark: 'assumed', what: 'share of amendments that come late in the writing', src: 'D256 writes risky entries first; not measured' },
  // the plan
  { k: 'kp',   c: 0.7,   lo: 0.4,   hi: 1.2,   log: 1, mark: 'm',       what: 'a plan request against the fitted law 17.1 n^0.55', src: 'eight logged plan requests: 129 to 371 s at 275 and 348 places' },
  { k: 'beta', c: 0.55,  lo: 0.4,   hi: 0.8,   log: 0, mark: 'fit',     what: 'how a plan request grows with the places (exponent)', src: 'fitted on 5 to 352 places; outside that range above' },
  { k: 'h',    c: 1.4,   lo: 1,     hi: 2,     log: 0, mark: 'm',       what: 'plan tries before the first place', src: '1, 2, 2, 2, 1, 1, 1, 1 over eight runs' },
  { k: 'tfirst',c: 17,   lo: 8,     hi: 60,    log: 1, mark: 'assumed', what: 'seconds before a plan request\'s first entry', src: 'field 4, D218: the law at one place' },
  { k: 'F0',   c: 61,    lo: 30,    hi: 250,   log: 1, mark: 'assumed', what: 'the first reading (scan) inside the job', src: 'field 5, D230: 61 s; 112 to 249 s as built [m]' },
  { k: 'w',    c: 0.05,  lo: 0.03,  hi: 0.14,  log: 1, mark: 'm',       what: 'time in no phase', src: '4.8 to 13.7 % as built' },
  { k: 'pi',   c: 0.1,   lo: 0,     hi: 0.3,   log: 0, mark: 'assumed', what: 'chance the whole check fails on a consistent result', src: '0 of 5 such rounds and 0 of 1 joined result failed [m]' },
  { k: 'mend', c: 0.03,  lo: 0.01,  hi: 0.05,  log: 1, mark: 'assumed', what: 'share of the places a mending session touches', src: 'the architecture design, D245' },
  // the cut
  { k: 'g',    c: 0.12,  lo: 0.06,  hi: 0.31,  log: 1, mark: 'c',       what: 'the largest connected piece, as a share of the work', src: 'PIECES-COUNT, outlines trusted: median 0.12 to 0.20, the nine hour-long jobs 0.06; cautious reading 0.64 shown apart' },
  { k: 'dq',   c: 0,     lo: 0,     hi: 0.03,  log: 0, fixed: 1, mark: 'c', what: 'the longest chain of places that must wait for one another, as a share of the places', src: 'counted depth: median 2, 90th 4, largest 14 levels on 900 changes; at most 4 in the logged rounds' },
  // sessions as workers
  { k: 'su',   c: 100,   lo: 46,    hi: 198,   log: 1, mark: 'm',       what: 'a session worker\'s start', src: 'four plain starts 46 to 198 s; 79 to 116 s derived on the test by hand' },
  { k: 'xu',   c: 1.1,   lo: 1,     hi: 1.5,   log: 1, mark: 'assumed', what: 'a session worker\'s seconds a place over the plain session\'s', src: 'D242\'s own line; on a small job 2 to 4 with its start in' },
  { k: 't',    c: 0.35,  lo: 0.25,  hi: 0.5,   log: 0, mark: 'assumed', what: 'share of a session\'s time that is build and test commands', src: 'one run' },
  { k: 'i0',   c: 1.15,  lo: 1.05,  hi: 1.5,   log: 1, mark: 'assumed', what: 'the largest group of places over the mean', src: 'packing of small pieces; not counted' },
  { k: 'H350', c: 300,   lo: 223,   hi: 360,   log: 1, mark: 'm',       what: 'the head\'s cut and seams at 350 places', src: 'the test by hand: 223, 356, 360 s at 328, 219, 465 places' },
  { k: 'betah',c: 0.55,  lo: 0.3,   hi: 0.8,   log: 0, mark: 'assumed', what: 'how the head\'s seams grow with the places (exponent)', src: 'the plan law\'s exponent; three sizes show no growth' },
  { k: 'rel',  c: 0.5,   lo: 0.3,   hi: 1,     log: 0, mark: 'assumed', what: 'share of the seams\' time before the first group starts', src: 'D243: released when its borders are fixed' },
  { k: 'chi',  c: 0.1,   lo: 0,     hi: 0.2,   log: 0, mark: 'assumed', what: 'share of session workers that do not finish their group', src: '0 of 4 measured; D242\'s line is one in five' },
  { k: 'sland',c: 30,    lo: 27,    hi: 40,    log: 1, mark: 'm',       what: 'one landing\'s program seconds', src: 'the test by hand: 27 to 40 s' },
  { k: 'piU',  c: 0.3,   lo: 0,     hi: 0.8,   log: 0, mark: 'assumed', what: 'chance of a fault where two groups meet', src: '0 of 1 measured; D245\'s band' },
];

// The new inputs. Href replaces H350 at its place in the list (same draw); ta and tokm are drawn from the second generator.
const HREF = { k: 'Href', c: 453, lo: 329, hi: 680, log: 1, mark: 'm', what: 'the head cut and seams at 620 counted places (the measured size)',
  src: 'nine plans, three jobs (CUT.md): middles 361, 468, 551 s on jobs of 646, 637, 573 counted places (179 to 285 plan places, factor 2.0 to 3.6, middle 2.7); range 329 to 680 s. Old: H350 300 (223 to 360) from the test by hand. At 350 places and the exponent 0.55 the new centre is 331.' };
export const INPUTS_NEW = INPUTS_OLD.map((i) => (i.k === 'H350' ? HREF : i));
export const EXTRA = [
  { k: 'ta', c: 357, lo: 261, hi: 488, log: 1, mark: 'm', what: 'the plain session seconds before its first edit (thought and recall kinds)', src: 'two runs (PACE.md): 488 s Hono, 261 s Vue core; both recalled code. Old: 150 s assumed (the thought kind a).' },
  { k: 'tokm', c: 600500, lo: 509700, hi: 707500, log: 1, mark: 'm', what: 'tokens a minute of a plain session (counted: input, cache reads and writes, output)', src: 'two runs (PACE.md): 8.60 M in 16.87 min, 18.54 M in 26.21 min. Old: tokens a place by kind, 2,400 to 60,000.' },
];
export let INPUTS = INPUTS_NEW;
export let MODE = 'new';
export function setMode(m) { MODE = m; INPUTS = m === 'old' ? INPUTS_OLD : INPUTS_NEW; }
export const SETTINGS = { p: 16, c: 4, Kmax: 16, ck: 1, parts: 1, pat: 0 };
const T22 = 1320;

export function centre(kind, n, over = {}) {
  const K = KINDS[kind];
  const x = { kind, n, ...SETTINGS };
  for (const i of INPUTS) x[i.k] = i.c;
  if (MODE === 'new') for (const i of EXTRA) x[i.k] = i.c;
  Object.assign(x, over);
  return finish(x, K);
}
function finish(x, K) {
  x.b = K.b * x.bq; x.a = MODE === 'new' && K.ta && x.ta ? x.ta : K.a; x.tw = K.tw * x.twq; x.vw = K.vw * x.vwq; x.e = K.e; x.d = K.d; x.tokp = K.tokp;
  return x;
}
export function withInputs(kind, n, vals, over = {}) {
  const K = KINDS[kind];
  const x = { kind, n, ...SETTINGS, ...vals, ...over };
  return finish(x, K);
}

export function placesFor(kind, plainSeconds) {
  const K = KINDS[kind];
  const a = MODE === 'new' && K.ta ? EXTRA[0].c : K.a;
  return Math.max(5, Math.round((plainSeconds - a) / K.b));
}

// The plain session: a start, then seconds a place; past the measured 22 minutes an assumed slowing.
export function plain(x) {
  const base = x.a + x.b * x.n;
  const zeff = 1 + (x.z - 1) * Math.max(0, 1 - T22 / base);
  return x.a + x.b * x.n * zeff;
}

const harm = (N) => Math.max(1, 0.5772 + Math.log(Math.max(N, 1)) + 1 / (2 * Math.max(N, 1)));
const some = (N) => 1 - Math.exp(-N); // chance that at least one of a Poisson N happens

function whole(x) {
  const U = x.ushare * x.C;
  const inParts = x.parts > 1 ? Math.min(x.parts * Math.min(x.c, 5.4) / 4, x.c) : 1; // 3.67 at 4 slots, 4.95 at 8 or more [m, one suite]
  return { U, w: (x.C / Math.max(x.shard, inParts)) * (1 + x.pi) + x.pi * (x.su + 2 * x.b * x.mend * x.n) };
}

// The fine grain: one request a place; the connected piece to one session; no rounds.
export function reqGrain(x) {
  const n = x.n, pSet = Math.max(1, x.p * x.serve), c = x.c;
  const vr = 1 + Math.min(0.3, 57 / n);
  const l = x.vw * x.tw + vr * x.tr;                  // lane seconds a place
  const nI = x.g * n >= 2 ? x.g * n : 0;              // the connected piece
  const nr = Math.max(1, n - nI);
  const island = nI ? x.su + x.b * x.xu * nI : 0;
  const pe = Math.max(1, pSet - (nI ? 1 : 0));
  const { U, w: wholeT } = whole(x);
  const planOne = (m) => x.h * x.kp * 17.1 * Math.pow(Math.max(m, 1), x.beta);
  const Nalt = x.phi * nr, Nam = x.psi * nr;
  const tau = l + x.sf;
  const L = Math.max(x.d, x.dq * n) * (1.7 * x.tw + x.sf);
  let best = null;
  const kMax = Math.max(1, Math.min(Math.floor(Math.sqrt(nr)), Math.floor(nr / 5)));
  for (let k = 1; k <= kMax; k++) {
    const top = k > 1 ? planOne(k) : 0;
    const Ps = top + planOne(nr / k);
    const Lp = top + k * planOne(nr / k);
    const laneWork = nr * l * (1 - (x.pat || 0) * 0.9) + Lp + x.e * n * x.tw + Nam * (x.ram * l + planOne(x.ram)) + Nalt * x.salt;
    const slotWork = nr * x.vw * x.sf + (1 - x.rhot) * U + Nalt * 3 * x.sf + (nI ? x.t * x.b * x.xu * nI : 0);
    const A = laneWork / pe, B = slotWork / c;
    const lo = Math.max(A, B, L), hi = A + B + L;
    const W = Math.min(hi, Math.max(lo, tau + Math.max(A, B) * (nr - 1) / nr));
    const first = x.tfirst * (k > 1 ? 2 : 1);
    const R1 = Math.max(first + W, Ps + tau, island ? x.tfirst + island : 0);
    if (!best || R1 < best.R1 - 1e-9) best = { k, A, B, L, W, lo, hi, Ps, R1, first, laneWork, slotWork };
  }
  const R1 = best.R1;
  const overAlt = some(Nalt) * Math.max(0, x.salt - R1 / (Nalt + 1));
  const Sam = planOne(x.ram) + tau + x.ram * l / pe;
  const overAm = x.late * some(Nam) * Math.max(0, Sam - R1 / (Nam + 1));
  const Nopen = x.ga * Nalt;
  const fin1 = some(Nopen) * x.salt * harm(Nopen);
  const N2 = x.ga * Nopen;
  const fin2 = some(N2) * (x.su + Math.max(1, N2) * x.thard);
  const Ttt = x.rhot * U / c + (x.G - 1) * (x.tw + x.sf + x.rhog * U / c);
  const parts = { front: x.F0, writing: R1, tails: Math.max(overAlt, overAm) + fin1 + fin2, tests: Ttt, whole: wholeT };
  const sum = parts.front + parts.writing + parts.tails + parts.tests + parts.whole;
  const binds = R1 === (island ? x.tfirst + island : -1) ? 'the connected piece'
    : R1 === best.Ps + tau ? 'the plan' : best.A >= best.B && best.A >= best.L ? 'the lanes' : best.B >= best.L ? 'the slots' : 'the chain';
  return { T: (1 + x.w) * sum, parts, k: best.k, l, binds, A: best.A, B: best.B, L: best.L, W: best.W, lo: best.lo, hi: best.hi,
           Ps: best.Ps, island, Nalt, Nopen, N2, laneWork: best.laneWork, slotWork: best.slotWork };
}

// The coarse grain: sessions with tools on groups of places; seams first; landings; no rounds.
// The number of groups is the one that gives the shortest time, up to the widths and the smallest group.
export function unitGrain(x) {
  const n = x.n, c = x.c, pSet = Math.max(1, x.p * x.serve);
  const mmin = 3 * x.su / (x.b * x.xu);
  const kTop = Math.floor(Math.min(x.Kmax, pSet, n / mmin));
  if (kTop < 2 && !x.kForce) return { T: Infinity, k: kTop, mmin };
  const work = x.b * x.xu * n;
  const Hs = MODE === 'new' ? x.Href * Math.pow(n / 620, x.betah) : x.H350 * Math.pow(n / 350, x.betah);
  const { U, w: wholeT } = whole(x);
  const seam = x.piU * (60 + 2 * x.b * x.mend * n + x.rhog * U / c);
  let best = null;
  for (let k = x.kForce || 2; k <= (x.kForce || kTop); k++) {
    const smax = Math.max(x.i0 / k, x.g, x.dq);
    const Tbig = x.su + work * smax, Tsm = x.su + work * Math.min(smax, x.i0 / k);
    const Wu = Math.max(Tbig, x.t * work / c);
    const R1 = Math.max(x.rel * Hs + Wu, Hs + x.su + work / (2 * k));
    const again = x.ck ? x.chi * x.su + (1 - x.chi) * (1 - Math.pow(1 - x.chi, k - 1)) * Math.max(0, Tsm + x.su - Tbig)
      : x.chi * 0.5 * Tbig + (1 - x.chi) * (1 - Math.pow(1 - x.chi, k - 1)) * Math.max(0, 1.5 * Tsm - Tbig);
    const land = k * x.sland / c + x.rhot * U / c;
    const sum = x.F0 + R1 + again + seam + land + wholeT;
    if (!best || sum < best.sum - 1e-9) {
      const binds = R1 !== x.rel * Hs + Wu ? 'the seams' : Wu !== Tbig ? 'the slots' : smax === x.g ? 'the connected piece' : smax === x.dq ? 'the chain' : 'the sessions at once';
      best = { sum, k, smax, Wu, R1, binds, parts: { front: x.F0, writing: R1, tails: again + seam, tests: land, whole: wholeT } };
    }
  }
  return { T: (1 + x.w) * best.sum, parts: best.parts, k: best.k, mmin, smax: best.smax, Hs, Wu: best.Wu, binds: best.binds };
}

// The gate: a program computes the routes before the job from what it can know (the job's size and kind, the
// widths set, and every other input only as a range). It draws from the ranges, takes the grain with the higher
// median, and leaves the plain session only if that grain is faster in nine of its draws in ten.
const gateCache = new Map();
function gateDraws(kind) {
  const key = MODE + ':' + kind;
  if (!gateCache.has(key)) { const r = rng(77 + Object.keys(KINDS).indexOf(kind)); gateCache.set(key, Array.from({ length: 120 }, () => drawInputs(r))); }
  return gateCache.get(key);
}
export function gate(kind, n, over = {}) {
  const xc = centre(kind, n, over);
  const tp = plain(xc), tr = reqGrain(xc).T, tu = unitGrain(xc).T;
  const sr = [], su = [];
  for (const v of gateDraws(kind)) {
    const x = withInputs(kind, n, v, over); const p = plain(x);
    sr.push(p / reqGrain(x).T); const u = unitGrain(x).T; su.push(Number.isFinite(u) ? p / u : 0);
  }
  const mr = quant(sr, 0.5), mu = quant(su, 0.5);
  const pick = mr >= mu ? 'req' : 'unit';
  const tenth = quant(pick === 'req' ? sr : su, 0.1);
  return { route: tenth >= 1 ? pick : 'plain', tp, tr, tu, median: Math.max(mr, mu), tenth };
}
export function routeTime(x, route) {
  if (route === 'plain') return plain(x);
  if (route === 'req') return reqGrain(x).T;
  return unitGrain(x).T;
}

// Tokens (counted: input, cache reads and writes, output). Wide estimates.
export function tokens(x) {
  const n = x.n;
  const vr = 1 + Math.min(0.3, 57 / n);
  const nI = x.g * n >= 2 ? x.g * n : 0, nr = n - nI;
  const NEW = MODE === 'new';
  const perPlace = NEW ? x.tokm * x.b / 60 : x.tokp;   // tokens a place of a session working at the plain pace
  const plainTok = NEW ? x.tokm * plain(x) / 60 : n * x.tokp;
  const rq = reqGrain(x);
  const reqTok = 1.0e6 + nr * (x.vw * 23000 + vr * 11000) + x.h * rq.k * 130000 + x.e * n * 23000
    + rq.Nalt * 150000 + nI * perPlace * x.xu + x.psi * nr * (x.ram * 34000 + 60000);
  const ug = unitGrain(x);
  const scale = Math.pow(n / 328, x.betah);
  const unitTok = Number.isFinite(ug.T) ? (0.94e6 + 0.98e6) * scale + n * perPlace * x.xu + ug.k * 0.1e6 : Infinity;
  return { plainTok, reqTok, unitTok };
}

// Limits for very large jobs (the fixed parts gone).
export function limits(x) {
  const pe = Math.max(1, x.p * x.serve - 1);
  const l = x.vw * x.tw + x.tr;
  const uBot = Math.max((1 - x.g) * (l + x.phi * x.salt + x.psi * x.ram * l) / pe, (1 - x.g) * x.vw * x.sf / x.c);
  const serial = x.ga * x.ga * x.phi * (1 - x.g) * x.thard + 2 * x.pi * x.b * x.mend;
  const req = x.b / ((1 + x.w) * (Math.max(uBot, x.g * x.b * x.xu, x.dq * (1.7 * x.tw + x.sf)) + serial));
  let per = Infinity;
  for (let k = 2; k <= Math.floor(Math.min(x.Kmax, x.p * x.serve)); k++) {
    const smax = Math.max(x.i0 / k, x.g, x.dq), sm = Math.min(smax, x.i0 / k);
    const v = x.b * x.xu * (Math.max(smax, x.t / x.c) + (x.ck ? 0 : x.chi * 0.5 * smax) + (1 - x.chi) * (1 - Math.pow(1 - x.chi, k - 1)) * Math.max(0, (x.ck ? 1 : 1.5) * sm - smax)) + (x.piU + x.pi) * 2 * x.b * x.mend;
    per = Math.min(per, v);
  }
  const unit = x.b / ((1 + x.w) * per);
  return { req, unit };
}

// A small seeded generator, and a triangular draw between an input's ends with its mode at the centre.
export function rng(seed) {
  let s = seed >>> 0;
  const f = () => { s += 0x6D2B79F5; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  f.seed = seed >>> 0; return f;
}
function tri(u, lo, c, hi) {
  if (hi <= lo) return c;
  const f = (c - lo) / (hi - lo);
  return u < f ? lo + Math.sqrt(u * (hi - lo) * (c - lo)) : hi - Math.sqrt((1 - u) * (hi - lo) * (hi - c));
}
export function drawInputs(r) {
  const v = {};
  for (const i of INPUTS) {
    const u = r();
    if (i.fixed) { v[i.k] = i.c; continue; }
    v[i.k] = i.log && i.lo > 0 ? Math.exp(tri(u, Math.log(i.lo), Math.log(i.c), Math.log(i.hi))) : tri(u, i.lo, i.c, i.hi);
  }
  if (MODE === 'new') {
    if (!r.x) r.x = rng(((r.seed || 1) ^ 0x5bd1e995) >>> 0);
    for (const i of EXTRA) { const u = r.x(); v[i.k] = Math.exp(tri(u, Math.log(i.lo), Math.log(i.c), Math.log(i.hi))); }
  }
  return v;
}
export const quant = (arr, q) => { const s = [...arr].sort((a, b) => a - b); const i = (s.length - 1) * q; const lo = Math.floor(i), hi = Math.ceil(i); return s[lo] + (s[hi] - s[lo]) * (i - lo); };
var DONE
DONE
