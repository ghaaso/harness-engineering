// predict-pace.mjs (kit-plain, written 11 Dec 2026; not yet run): the predictions added before the plain-session runs,
// for each job the split measurement leaves open. From each of its plans (runs2/formula/final/cut/plan-<head>.json, as
// cut-model.mjs reads them) and the carried formula as it stands (no change, the same draws and seeds as cut-model.mjs):
// the formula's speed-up (10th, median, 90th, route) at each plain-session pace of the grid, for the heaviest chain at
// the plan's lower and upper figure, with the job's assumed kind; and the least pace at which it pays (gate leaves the
// plain session, median >= 1.5) under each kind. Output: ../PREDICTIONS-ADDED.json and ../PREDICTIONS-ADDED.md.
// usage: node predict-pace.mjs <open job> [<open job> ...]
import fs from 'node:fs'; import path from 'node:path'; import { pathToFileURL } from 'node:url';
const SANDBOX = 'C:/Users/User/Documents/projects/kit-sandbox';
const { KINDS, withInputs, plain, gate, routeTime, rng, drawInputs, quant } =
  await import(pathToFileURL(`${SANDBOX}/scripts/v2/formula/final/carried/model.mjs`).href);
const CUT = `${SANDBOX}/runs2/formula/final/cut`;
const HERE = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..');
const KS = Object.keys(KINDS); const ND = 600;
const BS = [0.63, 1, 1.47, 2, 3, 3.98, 5, 7, 10, 14];
const drawsOf = {}; for (const k of KS) { const r = rng(1000 + KS.indexOf(k)); drawsOf[k] = Array.from({ length: ND }, () => drawInputs(r)); }
const JOB = { 'hono-w1-3': { C: 275, kind: 'thought', parts: 1, ns: 646 }, 'core-w2-4': { C: 1256, kind: 'thought', parts: 1, ns: 637 }, 'black-w2-4': { C: 424, kind: 'linked', parts: 4, ns: 573 } };
function cell(kind, n, over) { const gt = gate(kind, n, over); const s = []; for (const v of drawsOf[kind]) { const x = withInputs(kind, n, v, over); s.push(plain(x) / routeTime(x, gt.route)); }
  return { route: gt.route, q10: quant(s, 0.1), q50: quant(s, 0.5), q90: quant(s, 0.9) }; }
const open = process.argv.slice(2); if (!open.length) { console.error('usage: node predict-pace.mjs <open job> ...'); process.exit(2); }
const rows = []; const md = ['# Predictions added before the plain-session runs', '', 'Computed by `tools/predict-pace.mjs` from the split measurement\'s plans and the carried formula, unchanged. Estimates.', ''];
for (const f of fs.readdirSync(CUT).filter((x) => /^plan-.*\.json$/.test(x)).sort()) {
  const p = JSON.parse(fs.readFileSync(path.join(CUT, f), 'utf8')); if (!open.includes(p.job)) continue;
  const J = JOB[p.job]; const n = J.ns; // fix of 11 Dec (session 17fa27e1): counted places n_s, the unit of the measured b (was p.places, the plan's count: CUT.md, stage 3, unit mismatch)
  for (const [name, g, steps] of [['chain, lower', p.lower.byPlaces.chainShare, p.lower.byPlaces.steps], ['chain, upper', p.upper.safe.byPlaces.chainShare, p.upper.safe.byPlaces.steps]]) {
    const over = { g, C: J.C, dq: steps / n, ck: 1, parts: J.parts, pat: 0 };
    const byPace = BS.map((b) => ({ b, ...cell(J.kind, n, { ...over, bq: b / KINDS[J.kind].b }) }));
    const least = {}; for (const k of KS) { least[k] = null; for (const b of BS) { const c = cell(k, n, { ...over, bq: b / KINDS[k].b }); if (c.route !== 'plain' && c.q50 >= 1.5) { least[k] = b; break; } } }
    rows.push({ head: p.head, job: p.job, variant: name, g, n, byPace, least });
    md.push(`## ${p.head}, ${name}: ${(g * 100).toFixed(1)} % through one hand, ${n} places`, '',
      `Least pace that pays: ${KS.map((k) => `${k} ${least[k] ?? 'none to 14'} s`).join('; ')}.`, '',
      '| pace (s a place) | ' + BS.join(' | ') + ' |', '|---|' + BS.map(() => '---|').join(''),
      '| speed-up, median (route) | ' + byPace.map((c) => `${c.q50.toFixed(2)} (${c.route})`).join(' | ') + ' |',
      '| 10th to 90th | ' + byPace.map((c) => `${c.q10.toFixed(2)} to ${c.q90.toFixed(2)}`).join(' | ') + ' |', '');
  }
}
fs.writeFileSync(path.join(HERE, 'PREDICTIONS-ADDED.json'), JSON.stringify(rows, null, 1));
fs.writeFileSync(path.join(HERE, 'PREDICTIONS-ADDED.md'), md.join('\n') + '\nDONE\n');
console.log(`${rows.length} rows for ${open.join(', ')}`);
