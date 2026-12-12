// count-plan.mjs: the counts of METHOD.md sections 2 and 3 on every head's plan that exists.
// usage: node count-plan.mjs --plan <PLAN.json of a head> --authors <authors-<job>.json from count-authors.mjs> --job <job id> [--out <file>]
//        (paths made arguments; the original looped over three jobs and the heads' work folders of this PC)
import fs from 'node:fs'; import path from 'node:path';
import { figures, groups, groupsMatching } from './graph.mjs';
const ARGS = process.argv.slice(2); const flag = (k) => { const i = ARGS.indexOf(k); return i >= 0 ? ARGS[i + 1] : null; };
const strip = (o) => Object.fromEntries(Object.entries(o).filter(([x]) => !x.startsWith('_')));
const last = (s) => String(s).split(/[.:/]/).filter(Boolean).pop() || s;
const median = (a) => { const s = [...a].sort((x, y) => x - y); return s.length ? (s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2) : 1; };

function countPlan(job, plan, A) {
  const P = plan.places, N = P.length, pix = new Map(P.map((x, k) => [x.id, k]));
  const fixed = new Set(); for (const e of plan.entries) for (const q of e.fixes || []) fixed.add(pix.get(q));
  const lean = { outline: 0, inside: 0, doubt: 0, doubtInside: 0, unfixedOutline: 0 };
  const ties = [], doubtTies = [];
  P.forEach((x, a) => { for (const l of x.leans || []) { const b = pix.get(l.on); if (b === undefined || b === a) continue;
    lean[l.what] = (lean[l.what] || 0) + 1; if (l.doubt) lean.doubt++;
    if (l.what === 'inside') { ties.push([a, b]); if (l.doubt) { lean.doubtInside++; doubtTies.push([a, b]); } }
    else if (!fixed.has(b)) { lean.unfixedOutline++; ties.push([a, b]); } } });
  // matching (section 3): authors' definitions by file::key, each used at most once
  const defs = new Map(); A.nodes.forEach((n) => { const k = n.file + '::' + n.key; if (!defs.has(k)) defs.set(k, { file: n.file, key: n.key, nodes: [] }); defs.get(k).nodes.push(n.k); });
  const used = new Set(), match = new Array(N).fill(null), how = [0, 0, 0];
  const byKey = new Map(), byFileLast = new Map();
  for (const [k, d] of defs) { (byKey.get(d.key) || byKey.set(d.key, []).get(d.key)).push(k); const fl = d.file + '::' + last(d.key); (byFileLast.get(fl) || byFileLast.set(fl, []).get(fl)).push(k); }
  const take = (a, k, s) => { match[a] = k; used.add(k); how[s]++; };
  P.forEach((x, a) => { const k = x.file + '::' + x.name; if (defs.has(k) && !used.has(k)) take(a, k, 0); });
  P.forEach((x, a) => { if (match[a]) return; const k = (byKey.get(x.name) || []).find((y) => !used.has(y)); if (k) take(a, k, 1); });
  P.forEach((x, a) => { if (match[a]) return; const k = (byFileLast.get(x.file + '::' + last(x.name)) || []).find((y) => !used.has(y)); if (k) take(a, k, 2); });
  const nodePlace = new Map(); match.forEach((k, a) => { if (k) for (const i of defs.get(k).nodes) nodePlace.set(i, a); });
  const matchedNodes = nodePlace.size;
  // weights: places; lines where they can be had (matched places at the authors' added lines, the rest at the median)
  const addOf = new Map(A.nodes.map((n) => [n.k, n.add])); const wl = match.map((k) => (k ? Math.max(1, defs.get(k).nodes.reduce((s, i) => s + (addOf.get(i) || 0), 0)) : null));
  const med = median(wl.filter((x) => x !== null)); const wL = wl.map((x) => (x === null ? med : x)); const w1 = P.map(() => 1);
  const lower = figures(N, ties, w1), lowerL = figures(N, ties, wL);
  const noDoubt = ties.filter((t) => !doubtTies.includes(t)); const nd = figures(N, noDoubt, w1);
  let doubtBridges = 0; for (const [a, b] of doubtTies) if (nd._find(a) !== nd._find(b)) doubtBridges++;
  // upper (section 3): authors' links between matched places the plan holds in different pieces
  const upper = {}; let addedInfo = {};
  for (const [rn, col] of [['safe', 3], ['optimistic', 2]]) {
    const arcs = [...ties]; const added = { dep: 0, entryUnfixed: 0, doubtful: 0 }; const seen = new Set();
    for (const L of A.links) { const pa = nodePlace.get(L[0]), pb = nodePlace.get(L[1]); if (pa === undefined || pb === undefined || pa === pb) continue;
      if (lower._find(pa) === lower._find(pb)) continue; const c = L[col]; let add = false;
      if (c === 'dep') { add = true; added.dep++; if (rn === 'safe' && L[2] !== 'dep') added.doubtful++; } else if (c === 'entry' && !fixed.has(pb)) { add = true; added.entryUnfixed++; }
      const k = pa + ',' + pb; if (add && !seen.has(k)) { seen.add(k); arcs.push([pa, pb]); } }
    upper[rn] = { byPlaces: strip(figures(N, arcs, w1)), byLines: strip(figures(N, arcs, wL)) }; addedInfo[rn] = added;
    if (rn === 'safe') { const noDoubtUp = []; for (const L of A.links) { const pa = nodePlace.get(L[0]), pb = nodePlace.get(L[1]); if (pa === undefined || pb === undefined || pa === pb || lower._find(pa) === lower._find(pb)) continue;
        if ((L[3] === 'dep' && L[2] === 'dep') || (L[3] === 'entry' && !fixed.has(pb))) noDoubtUp.push([pa, pb]); }
      upper.safeWithoutDoubtful = { byPlaces: strip(figures(N, [...ties, ...noDoubtUp], w1)) }; }
  }
  const entrySets = plan.entries.map((e) => [...(e.fixes || []), ...(e.readers || [])].map((q) => pix.get(q)).filter((x) => x !== undefined));
  const ekinds = {}; for (const e of plan.entries) ekinds[e.kind] = (ekinds[e.kind] || 0) + 1;
  const pkinds = {}; for (const x of P) pkinds[x.kind] = (pkinds[x.kind] || 0) + 1;
  const pact = {}; for (const x of P) pact[x.action] = (pact[x.action] || 0) + 1;
  const rewriteSites = P.filter((x) => x.rewrite).length;
  return { job, places: N, entries: plan.entries.length, entryKinds: ekinds, placeKinds: pkinds, actions: pact, leans: lean, rewriteSites, rewriteShare: rewriteSites / N,
    lower: { byPlaces: strip(lower), byLines: strip(lowerL) }, lowerWithoutDoubts: strip(nd), doubtTies: doubtTies.length, doubtBridges,
    groups: [45, 149].map((fl) => groups(lower, entrySets, fl)), groupsMatched: [45, 149].map((fl) => groupsMatching(lower, entrySets, fl)),
    match: { authorsPlaces: A.nodes.length, authorsNamed: matchedNodes, recall: matchedNodes / A.nodes.length, planMatched: match.filter(Boolean).length, planUnmatchedShare: match.filter((x) => !x).length / N,
      exact: how[0], moved: how[1], lastSegment: how[2], linesKnown: wl.filter((x) => x !== null).length },
    upper, added: addedInfo };
}

if (!flag('--plan') || !flag('--authors') || !flag('--job') || ARGS.includes('--help')) {
  console.log(['usage: node count-plan.mjs --plan <PLAN.json> --authors <authors-<job>.json> --job <job id> [--out <file>]', '  Counts a head\'s plan (its places, entries and leans) against the authors\' counted change: the lower figure (ties the plan itself shows),', '  the upper figure (the authors\' links between places the plan holds in different pieces), groups, and the match of the plan to the authors\' places.', '  Writes the figures to --out (default ./plan-<job>.txt, JSON inside) and prints one line. Needs node only (no package).'].join('\n'));
  process.exit(0);
}
const job = flag('--job');
const A = JSON.parse(fs.readFileSync(path.resolve(flag('--authors')), 'utf8'));
const plan = JSON.parse(fs.readFileSync(path.resolve(flag('--plan')), 'utf8'));
const r = { head: path.basename(flag('--plan')), ...countPlan(job, plan, A) };
const outFile = path.resolve(flag('--out') || `plan-${job}.txt`);
fs.writeFileSync(outFile, JSON.stringify(r, null, 1));
const pc = (x) => Math.round(x * 1000) / 10 + '%';
console.log(`${r.head}: ${r.places} places, ${r.entries} entries; lower chain ${pc(r.lower.byPlaces.chainShare)} piece ${pc(r.lower.byPlaces.pieceShare)} ring ${pc(r.lower.byPlaces.ringShare)} steps ${r.lower.byPlaces.steps} pieces ${r.lower.byPlaces.pieces} width ${r.lower.byPlaces.width}; upper safe chain ${pc(r.upper.safe.byPlaces.chainShare)} piece ${pc(r.upper.safe.byPlaces.pieceShare)}; plan places matched ${r.match.planMatched} of ${r.places}; written to ${outFile}`);
var DONE
DONE
