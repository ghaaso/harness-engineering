// The owner's corrected floors (record r57-0083, CHECKS.md), written by step 0.4. Pure judging, no page, so the tests can
// feed it made-up numbers.
//   smoothness (C-004, C-006, C-011, C-013 e): against today's tool measured in the same run on the same machine: no slower
//     frame, no more frames over 34 ms, no more missed refreshes than today's;
//   timing (C-040, C-041 (b) to the page, C-043, C-044, C-052; C-041 (a) to the event: lineFloor below): the median of five runs of the build no slower (no
//     larger) than the slowest (largest) of five runs of today's tool, both measured in the same run.
// sides(ctx): with the build as target, today's tool is the reference, measured in the same run. With --target today, today
// is judged against itself (one measurement on both sides: it holds by construction; its values are in the run record).
// A break-it test sets ctx.inject (a script that breaks one thing of the page) on a today target: the reference is then
// today's tool without it.

export const median = (a) => { const b = [...a].sort((x, y) => x - y); return b.length ? (b.length % 2 ? b[(b.length - 1) / 2] : (b[b.length / 2 - 1] + b[b.length / 2]) / 2) : NaN; };
export const RUNS = 5;
export function sides(ctx) {
  if (ctx.target === 'today' && !ctx.inject) return { same: true, ref: ctx, cand: ctx };
  return { same: false, ref: { ...ctx, target: 'today', inject: null, baselineMode: false }, cand: ctx };
}
// how many runs (or frame tries) a side gets: the floor's five (three for frames); a test may lower it with ctx.testRuns
export const runsOf = (ctx, n = RUNS) => Math.max(1, Math.min(n, Number(ctx.testRuns) || n));

// timing: cand and ref are lists of run times (ms or bytes); null is a run that did not finish
export function timesFloor(cand, ref) {
  const ok = (a) => a.length > 0 && a.every((x) => typeof x === 'number' && Number.isFinite(x));
  if (!ok(cand) || !ok(ref)) return { median: null, worst: null, pass: false, text: 'a run did not finish (' + JSON.stringify(cand) + ' against ' + JSON.stringify(ref) + ')' };
  const m = median(cand), w = Math.max(...ref);
  return { median: m, worst: w, pass: m <= w, text: 'median ' + round(m) + ' of (' + cand.map(round).join(', ') + '), today slowest ' + round(w) + ' of (' + ref.map(round).join(', ') + ')' };
}
const round = (x) => Math.round(x * 10) / 10;

// C-041 (a), a hook line to the event (tr-U14; owner records r58-1010, r58-1014): not today's tool measured in the same run
// (its slowest of five, 3 ms in tr-U12's run), but the line the repair's design set for itself before anything was measured
// (tr-U2 under FM-10: the system's change reports as hints, a rescan every RESCAN_MS behind them; phaseA-data.md D1 and the
// test a_hook_line_arrives_within_20_ms in server live.rs): a hook line reaches the event within 20 ms. The statistic stays
// the timing floor's (r57-0083): the median of the five runs' worst of 12 lines. A polling design of 100 ms, whose worst of
// 12 lines lands near 100 ms, fails it. It is not a measured value with a margin added.
export const HOOK_LINE_MS = 20;
export function lineFloor(cand, line = HOOK_LINE_MS) {
  const ok = cand.length > 0 && cand.every((x) => typeof x === 'number' && Number.isFinite(x));
  if (!ok) return { median: null, pass: false, text: 'a run did not finish (' + JSON.stringify(cand) + ')' };
  const m = median(cand);
  return { median: m, pass: m <= line, text: 'median ' + round(m) + ' of (' + cand.map(round).join(', ') + "), the design's line " + line + ' ms (tr-U2)' };
}

// frames: one try is perf() of the page with the elapsed ms: { frames, slowest, over34, ms }
export const missed = (p) => Math.max(0, round(p.ms / 16.7 - p.frames));
export function framesFloor(cand, ref) {
  if (!cand.length || !ref.length) return { pass: false, text: 'no frame reading' };
  const worst = { slowest: Math.max(...ref.map((p) => p.slowest)), over34: Math.max(...ref.map((p) => p.over34)), missed: Math.max(...ref.map(missed)) };
  const mid = { slowest: median(cand.map((p) => p.slowest)), over34: median(cand.map((p) => p.over34)), missed: median(cand.map(missed)) };
  const worse = Object.keys(worst).filter((k) => mid[k] > worst[k]);
  return { pass: !worse.length, worse, mid, worst, text: 'slowest ' + mid.slowest + ' ms, over 34 ms ' + mid.over34 + ', missed refreshes ' + mid.missed + ' (median of ' + cand.length + '); today ' + worst.slowest + ', ' + worst.over34 + ', ' + worst.missed + ' (worst of ' + ref.length + ')' + (worse.length ? ': worse in ' + worse.join(', ') : '') };
}
// the sweeps of the fix group (C-004) give no elapsed ms: slowest frame and frames over 34 ms only
export function sweepsFloor(cand, ref) {
  if (!cand.length || !ref.length) return { pass: false, text: 'no frame reading in the sweeps' };
  const worst = { slowest: Math.max(...ref.map((p) => p.slowest)), over34: Math.max(...ref.map((p) => p.over34)) };
  const mid = { slowest: median(cand.map((p) => p.slowest)), over34: median(cand.map((p) => p.over34)) };
  const worse = Object.keys(worst).filter((k) => mid[k] > worst[k]);
  return { pass: !worse.length, text: 'sweeps: slowest ' + mid.slowest + ' ms, over 34 ms ' + mid.over34 + ' (median of ' + cand.length + '); today ' + worst.slowest + ', ' + worst.over34 + (worse.length ? ': worse in ' + worse.join(', ') : '') };
}
// memory (C-044): the samples of one 10-minute run; median and largest no larger than today's largest (CHECKS.md C-044)
export function memoryFloor(cand, ref) {
  if (!cand.length || !ref.length) return { pass: false, text: 'no working-set reading' };
  const mb = (x) => Math.round(x / 1048576), m = median(cand), mx = Math.max(...cand), w = Math.max(...ref);
  return { pass: m <= w && mx <= w, median: m, max: mx, worst: w, text: 'median ' + mb(m) + ' MB, largest ' + mb(mx) + ' MB; today largest ' + mb(w) + ' MB (median ' + mb(median(ref)) + ')' };
}
