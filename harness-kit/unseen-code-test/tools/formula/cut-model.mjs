// cut-model.mjs: each plan's measured structure put into the carried model.mjs as it stands (METHOD.md section 6),
// with passline.mjs's settings and draws (same seeds). Estimates; nothing is run.
// usage: node cut-model.mjs --plans <folder> --check <seconds> [--kind K] [--parts N] [--out file]   (paths made arguments; the original held a table of three jobs)
import fs from 'node:fs'; import path from 'node:path';
import { KINDS, withInputs, plain, gate, routeTime, rng, drawInputs, quant } from './carried-model.mjs';
const ARGS = process.argv.slice(2); const flag = (x) => { const i = ARGS.indexOf(x); return i >= 0 ? ARGS[i + 1] : null; };
if (!flag('--plans') || !flag('--check') || ARGS.includes('--help')) {
  console.log(['usage: node cut-model.mjs --plans <folder of plan-*.txt written by count-plan.mjs> --check <seconds of the whole check> [--kind thought] [--parts 1] [--out <file>]',
    '  Puts each plan\'s measured structure into the carried formula (carried-model.mjs) with the settings and draws of the pass line, and prints the route and the median speed-up',
    '  of the plan, and the least plain-session pace that pays, for each kind. Estimates; nothing is run. Needs node only (no package).'].join(String.fromCharCode(10)));
  process.exit(0);
}
const OUT = path.resolve(flag('--plans'));
const KS = Object.keys(KINDS);
const BS = [0.63, 1, 1.47, 2, 3, 3.98, 5, 7, 10, 14];
const ND = 600;
const drawsOf = {}; for (const k of KS) { const r = rng(1000 + KS.indexOf(k)); drawsOf[k] = Array.from({ length: ND }, () => drawInputs(r)); }
const JOB = new Proxy({}, { get: () => ({ C: Number(flag('--check')), kind: flag('--kind') || 'thought', parts: Number(flag('--parts') || 1) }) }); // one job a run: its whole check, kind and parts are arguments (the original held a table of three jobs)
function cell(kind, n, over) { const gt = gate(kind, n, over); const s = []; for (const v of drawsOf[kind]) { const x = withInputs(kind, n, v, over); s.push(plain(x) / routeTime(x, gt.route)); }
  return { route: gt.route, q10: quant(s, 0.1), q50: quant(s, 0.5), q90: quant(s, 0.9) }; }
const rows = [];
for (const f of fs.readdirSync(OUT).filter((x) => /^plan-.*\.json$/.test(x)).sort()) {
  const p = JSON.parse(fs.readFileSync(path.join(OUT, f), 'utf8')); const J = JOB[p.job]; const n = p.places;
  const variants = [['chain, lower', p.lower.byPlaces.chainShare, p.lower.byPlaces.steps], ['piece, lower', p.lower.byPlaces.pieceShare, p.lower.byPlaces.steps],
    ['chain, upper', p.upper.safe.byPlaces.chainShare, p.upper.safe.byPlaces.steps], ['piece, upper', p.upper.safe.byPlaces.pieceShare, p.upper.safe.byPlaces.steps]];
  for (const [name, g, steps] of variants) for (const pat of [0, p.rewriteShare]) {
    if (pat > 0 && name.endsWith('upper')) continue;
    if (pat === p.rewriteShare && pat === 0 && rows.some((r) => r.head === p.head && r.variant === name && r.pat === 0)) continue;
    const over = { g, C: J.C, dq: steps / n, ck: 1, parts: J.parts, pat };
    const own = cell(J.kind, n, over);
    const least = {}; for (const k of KS) { least[k] = null; for (const b of BS) { const c = cell(k, n, { ...over, bq: b / KINDS[k].b }); if (c.route !== 'plain' && c.q50 >= 1.5) { least[k] = b; break; } } }
    const r = { head: p.head, job: p.job, variant: name, g, dq: steps / n, pat, n, own, least }; rows.push(r);
    console.log(`${p.head} ${name} g=${(g * 100).toFixed(1)}% pat=${(pat * 100).toFixed(1)}%: own ${own.route} ${own.q50.toFixed(2)}; least ${KS.map((k) => k + ' ' + (least[k] ?? 'none')).join(', ')}`);
  }
}
fs.writeFileSync(path.resolve(flag('--out') || 'cutmodel.txt'), JSON.stringify(rows, null, 1));
var DONE
DONE
