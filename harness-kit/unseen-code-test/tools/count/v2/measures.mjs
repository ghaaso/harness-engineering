// The recount's measuring program. Input: R1 records (one change each; brief section 5). No model, no guessing:
// a reading (a table of switches) decides which candidate links count, and every verdict names its clause.
//
//   import { READINGS, judge, measure, tables, switchTable } from './measures.mjs'
//   node measures.mjs --tables [--run black,hono,core] [--readings count1,optimistic,safe,paranoid]
//   node measures.mjs --switches [--run ...]
//   node measures.mjs --explain <sha> --reading <name> [--run <name> | --records <file>]
import fs from 'node:fs';
import path from 'node:path';
import { components, metrics } from '../lib/graph.mjs';

// ---------------------------------------------------------------- readings
// how: highest link level that exists (0 resolved, 1 hierarchy, 2 floor); thin: 'all' | 'any' | null; computed: an
// outline computed from the body (inferred result, decorator) is a body read; inherit: inherit links tie; tests:
// 'direct' | 'reach' | null; effects: null (off) or the level 3 | 4 (links through closed effects exist up to that level,
// and a changed closed effect is a one-line template entry); thinState: a state read of an untyped location is a
// dependence; trustTypedState: a typed location's declaration is the contract (off: every state link is a dependence).
export const READINGS = {
  count1: { name: 'count1', trustOutline: false, how: 0, thin: null, computed: false, inherit: false, tests: null, effects: null, thinState: false, trustTypedState: false },
  optimistic: { name: 'optimistic', trustOutline: true, how: 0, thin: 'all', computed: false, inherit: true, tests: 'direct', effects: null, thinState: false, trustTypedState: true },
  safe: { name: 'safe', trustOutline: true, how: 2, thin: 'any', computed: true, inherit: true, tests: 'reach', effects: 3, thinState: true, trustTypedState: true },
  paranoid: { name: 'paranoid', trustOutline: true, how: 2, thin: 'any', computed: true, inherit: true, tests: 'reach', effects: 4, thinState: true, trustTypedState: false },
};
// the switches that differ between readings (the table of what each moves): name -> how a reading's value is set
export const SWITCHES = ['how', 'thin', 'computed', 'tests', 'effects', 'thinState', 'inherit', 'trustTypedState', 'trustOutline'];

// places that can be written into the template first (an outline read of one of them reads its entry)
const ENTRY_KINDS = new Set(['face', 'shape', 'conf', 'delete', 'rename', 'entry', 'new']);
const OUTLINE_KINDS = new Set(['list', 'conf']); // the design's readings treat these first-count kinds as outline reads

const lines = n => Math.max(1, n.add || 0);

// ---------------------------------------------------------------- the policy: one verdict per link
// class: 'none' | 'entry' (target goes to the template) | 'dep' (u after v; tie: both ways) | 'effect-entry'
export function judge(record, R) {
  const byI = new Map(record.nodes.map(n => [n.i, n]));
  const out = [];
  const push = (l, cls, clause, tie = false) => out.push({ link: l, class: cls, clause, tie });
  for (const l of record.links) {
    const u = byI.get(l.u), v = byI.get(l.v);
    if (!u || !v || l.u === l.v) { push(l, 'none', 'link to itself or to no place of the change'); continue; }
    if ((l.how || 0) > R.how) { push(l, 'none', `how ${l.how} above the reading's threshold ${R.how}`); continue; }
    if (l.eff != null && (R.effects == null || l.eff > R.effects)) { push(l, 'none', `exists only through effects level ${l.eff}; the reading's level is ${R.effects == null ? 'off' : R.effects}`); continue; }
    if (!R.trustOutline) { push(l, 'dep', 'outline not trusted: every link is a dependence, pieces undirected', true); continue; }
    const part = OUTLINE_KINDS.has(l.kind) ? 'outline' : l.part;
    if (part === 'outline') {
      if (ENTRY_KINDS.has(v.kind)) push(l, 'entry', `outline read: the target's ${v.kind === 'new' ? 'face' : 'outline'} is written first in the template`);
      else push(l, 'dep', `outline link into a ${v.kind} place, which cannot be a template entry: kept as a dependence (safe)`);
      continue;
    }
    if (part === 'state') {
      if (!R.trustTypedState) push(l, 'dep', 'state read, typed state not trusted: dependence', !!l.ww);
      else if (R.thinState && l.thinState) push(l, 'dep', 'state read of a location with no declared type: depends on the writer', !!l.ww);
      else if (R.effects != null && v.effChanged && v.effChanged[R.effects]) push(l, 'effect-entry', `state read of a typed location, no dependence, but the writer's closed effect changed at level ${R.effects}: one template line`);
      else push(l, 'none', 'state read of a typed location: its declaration is the contract (no dependence)');
      continue;
    }
    // body part
    if (l.kind === 'call' || l.kind === 'new' || l.kind === 'ref' || l.ref) { // a function used as a value (ref) is a possible call
      const o = v.outline || {};
      const thin = R.thin === 'all' ? o.thinAll : R.thin === 'any' ? o.thinAny : false;
      if (thin) { push(l, 'dep', `body read: the target's outline is thin (${R.thin})`); continue; }
      if (R.computed && (o.returnInferred || o.decorated)) { push(l, 'dep', `body read: the target's outline is computed from its body (${o.returnInferred ? 'inferred result' : 'decorator'})`); continue; }
      if (R.inherit && l.viaThis && (l.hier !== 'same' || o.overridden)) { push(l, 'dep', 'body read: inheritance ties the two bodies (call through this/self/super across the hierarchy or into an overridden method)'); continue; }
      if (R.effects != null && v.effChanged && v.effChanged[R.effects]) push(l, 'effect-entry', `call into a changed body, outline unchanged, but its closed effect changed at level ${R.effects}: one template line`);
      else push(l, 'none', 'call into a changed body with an unchanged outline: no dependence');
      continue;
    }
    if (l.kind === 'inherit') {
      if (R.inherit) push(l, 'dep', 'inheritance ties the two bodies', true); else push(l, 'none', 'inheritance rule off');
      continue;
    }
    if (l.kind === 'test') {
      if (R.tests === 'reach') push(l, 'dep', 'test reads the body (reach)');
      else if (R.tests === 'direct' && l.direct) push(l, 'dep', 'test calls the body directly');
      else push(l, 'none', R.tests === 'direct' ? 'test reaches the body only through other calls (direct only)' : 'tests rule off');
      continue;
    }
    push(l, 'dep', `body link of kind ${l.kind} with no rule in the policy: kept as a dependence (safe)`);
  }
  return out;
}

// ---------------------------------------------------------------- graph pieces
function scc(n, adj) { // iterative Tarjan; comp numbers: a component's successors have smaller numbers
  const idx = new Array(n).fill(-1), low = new Array(n).fill(0), on = new Array(n).fill(false), comp = new Array(n).fill(-1);
  let counter = 0, nc = 0; const stack = [];
  for (let s = 0; s < n; s++) {
    if (idx[s] !== -1) continue;
    const work = [[s, 0]]; idx[s] = low[s] = counter++; stack.push(s); on[s] = true;
    while (work.length) {
      const top = work[work.length - 1], v = top[0];
      if (top[1] < adj[v].length) {
        const w = adj[v][top[1]++];
        if (idx[w] === -1) { idx[w] = low[w] = counter++; stack.push(w); on[w] = true; work.push([w, 0]); }
        else if (on[w]) low[v] = Math.min(low[v], idx[w]);
      } else {
        if (low[v] === idx[v]) { let w; do { w = stack.pop(); on[w] = false; comp[w] = nc; } while (w !== v); nc++; }
        work.pop();
        if (work.length) { const p = work[work.length - 1][0]; low[p] = Math.min(low[p], low[v]); }
      }
    }
  }
  return { comp, nc };
}

// smallest set of places whose removal leaves a ring (strongly connected group) without a circle; exact up to 20 places
function openingSet(members, adjSets) { // members: array of node ids; adjSets: Map id -> Set of successors
  const m = members.length;
  const pos = new Map(members.map((x, k) => [x, k]));
  if (m <= 20) {
    const inMask = new Int32Array(m);
    for (const x of members) for (const y of adjSets.get(x) || []) if (pos.has(y)) inMask[pos.get(y)] |= 1 << pos.get(x);
    const ok = new Uint8Array(1 << m); ok[0] = 1;
    let best = 0;
    for (let mask = 1; mask < (1 << m); mask++) {
      for (let v = 0; v < m; v++) if ((mask >> v) & 1 && (mask & inMask[v]) === 0 && ok[mask ^ (1 << v)]) { ok[mask] = 1; break; }
      if (ok[mask]) { let c = 0, x = mask; while (x) { x &= x - 1; c++; } if (c > best) best = c; }
    }
    return { size: m - best, exact: true };
  }
  // greedy: remove the place with most in times out links inside the ring until no circle is left
  const alive = new Set(members); let removed = 0;
  for (;;) {
    const ids = [...alive], ix = new Map(ids.map((x, k) => [x, k]));
    const adj = ids.map(x => [...(adjSets.get(x) || [])].filter(y => ix.has(y)).map(y => ix.get(y)));
    const { comp, nc } = scc(ids.length, adj);
    const sizes = new Array(nc).fill(0); comp.forEach(c => sizes[c]++);
    if (!sizes.some(s => s > 1)) break;
    const indeg = new Array(ids.length).fill(0); adj.forEach(a => a.forEach(y => indeg[y]++));
    let bi = -1, bs = -1;
    ids.forEach((x, k) => { if (sizes[comp[k]] > 1) { const sc = indeg[k] * adj[k].length; if (sc > bs) { bs = sc; bi = k; } } });
    alive.delete(ids[bi]); removed++;
  }
  return { size: removed, exact: false };
}

function twExact(n, adj) { // n <= 9, adj: array of bit masks
  const dp = new Int8Array(1 << n).fill(127); dp[0] = 0;
  for (let mask = 1; mask < (1 << n); mask++) {
    for (let v = 0; v < n; v++) {
      if (!((mask >> v) & 1)) continue;
      const S = mask ^ (1 << v);
      let seen = 1 << v, outside = 0; const st = [v];
      while (st.length) { const x = st.pop(); let nb = adj[x] & ~seen; while (nb) { const y = 31 - Math.clz32(nb & -nb); nb &= nb - 1; seen |= 1 << y; if ((S >> y) & 1) st.push(y); else outside |= 1 << y; } }
      let q = 0, o = outside; while (o) { o &= o - 1; q++; }
      const val = Math.max(dp[S], q);
      if (val < dp[mask]) dp[mask] = val;
    }
  }
  return dp[(1 << n) - 1];
}
function twMinDegree(n, nb) { // nb: array of Sets (modified)
  const alive = new Set(Array.from({ length: n }, (_, i) => i)); let w = 0;
  while (alive.size) {
    let bv = -1, bd = Infinity;
    for (const v of alive) if (nb[v].size < bd) { bd = nb[v].size; bv = v; }
    w = Math.max(w, bd);
    const ns = [...nb[bv]];
    for (const a of ns) { nb[a].delete(bv); for (const b of ns) if (a !== b) nb[a].add(b); }
    alive.delete(bv);
  }
  return w;
}
// width of the decomposition of an undirected graph given as node count and edge pairs: exact per piece up to 9 places
export function treewidth(n, edges) {
  const comps = components(n, edges);
  const nbAll = Array.from({ length: n }, () => new Set());
  for (const [a, b] of edges) if (a !== b) { nbAll[a].add(b); nbAll[b].add(a); }
  let w = 0, approx = false;
  for (const c of comps) {
    if (c.length < 2) continue;
    if (c.length <= 9) {
      const ix = new Map(c.map((x, k) => [x, k]));
      const adj = c.map(x => { let m = 0; for (const y of nbAll[x]) m |= 1 << ix.get(y); return m; });
      w = Math.max(w, twExact(c.length, adj));
    } else {
      const ix = new Map(c.map((x, k) => [x, k]));
      const nb = c.map(x => new Set([...nbAll[x]].map(y => ix.get(y))));
      w = Math.max(w, twMinDegree(c.length, nb)); approx = true;
    }
  }
  return { w, approx };
}

// largest set of places no two ordered: units less a largest matching over the transitive closure (Dilworth)
function laneWidth(nc, cadj) { // cadj: array of arrays, edges c -> d with d < c (successors have smaller numbers)
  if (nc === 0) return 0;
  const reach = Array.from({ length: nc }, () => new Uint8Array(nc));
  for (let c = 0; c < nc; c++) for (const d of cadj[c]) { reach[c][d] = 1; const rd = reach[d]; const rc = reach[c]; for (let k = 0; k < d; k++) if (rd[k]) rc[k] = 1; }
  const succ = reach.map(r => { const a = []; for (let k = 0; k < nc; k++) if (r[k]) a.push(k); return a; });
  const matchR = new Int32Array(nc).fill(-1); let matching = 0;
  for (let c = 0; c < nc; c++) {
    const seen = new Uint8Array(nc);
    const tryK = x => { for (const d of succ[x]) { if (seen[d]) continue; seen[d] = 1; if (matchR[d] < 0 || tryK(matchR[d])) { matchR[d] = x; return true; } } return false; };
    if (tryK(c)) matching++;
  }
  return nc - matching;
}

const ratio = (a, b) => b > 0 ? a / b : 1;

// ---------------------------------------------------------------- one view (all places, or code places only)
function computeView(record, decisions, keep, R) {
  const nodes = record.nodes.filter(keep);
  if (!nodes.length) return null;
  const inView = new Set(nodes.map(n => n.i));
  const ds = decisions.filter(d => inView.has(d.link.u) && inView.has(d.link.v));
  const entryOf = new Map(); // node -> link kinds that made it an entry
  const effTargets = new Set();
  for (const d of ds) {
    if (d.class === 'entry') entryOf.set(d.link.v, true);
    else if (d.class === 'effect-entry') effTargets.add(d.link.v);
  }
  const entriesByKind = {};
  let T = 0, Tp = 0;
  const work = new Map(); // node -> work lines
  for (const n of nodes) {
    const w = lines(n);
    if (entryOf.has(n.i)) {
      entriesByKind[n.kind] = (entriesByKind[n.kind] || 0) + 1; Tp++;
      if (n.kind === 'new') {
        const face = n.faceAdd != null ? Math.max(1, n.faceAdd) : 1;
        T += face; work.set(n.i, n.bodyAdd != null ? n.bodyAdd : Math.max(0, w - face));
      } else T += w;
      if (n.kind !== 'new') continue;
    } else work.set(n.i, w);
  }
  let effEntries = 0;
  for (const i of effTargets) if (work.has(i)) { T += 1; Tp++; effEntries++; }
  if (effEntries) entriesByKind.effect = effEntries;
  const ids = [...work.keys()], ix = new Map(ids.map((x, k) => [x, k])), n = ids.length;
  const wl = ids.map(i => work.get(i));
  const W = wl.reduce((a, b) => a + b, 0);
  // dependence edges among the work places: u after v is edge u -> v
  const adjS = ids.map(() => new Set());
  const und = new Set(), undEdges = [];
  const addDep = (a, b) => { if (a === b) return; adjS[a].add(b); const k = a < b ? a + ',' + b : b + ',' + a; if (!und.has(k)) { und.add(k); undEdges.push([Math.min(a, b), Math.max(a, b)]); } };
  for (const d of ds) {
    if (d.class !== 'dep') continue;
    const a = ix.get(d.link.u), b = ix.get(d.link.v);
    if (a === undefined || b === undefined) continue; // an end left the parallel work as an entry: written first
    addDep(a, b); if (d.tie) addDep(b, a);
  }
  const adj = adjS.map(s => [...s]);
  const { comp, nc } = scc(n, adj);
  const cw = new Array(nc).fill(0), cn = new Array(nc).fill(0), members = Array.from({ length: nc }, () => []);
  for (let k = 0; k < n; k++) { cw[comp[k]] += wl[k]; cn[comp[k]]++; members[comp[k]].push(k); }
  const cadjS = Array.from({ length: nc }, () => new Set());
  for (let a = 0; a < n; a++) for (const b of adj[a]) if (comp[a] !== comp[b]) cadjS[comp[a]].add(comp[b]);
  const cadj = cadjS.map(s => [...s]);
  const bestL = new Array(nc).fill(0), bestP = new Array(nc).fill(0);
  let D = 0, Dp = 0;
  for (let c = 0; c < nc; c++) { let ml = 0, mp = 0; for (const d of cadj[c]) { if (bestL[d] > ml) ml = bestL[d]; if (bestP[d] > mp) mp = bestP[d]; } bestL[c] = cw[c] + ml; bestP[c] = cn[c] + mp; if (bestL[c] > D) D = bestL[c]; if (bestP[c] > Dp) Dp = bestP[c]; }
  // rings
  const ringSizes = [], rings = [];
  for (let c = 0; c < nc; c++) if (cn[c] > 1) { ringSizes.push(cn[c]); rings.push(c); }
  ringSizes.sort((a, b) => b - a);
  let openSize = 0, openExact = true;
  const adjSetsById = new Map(); for (let a = 0; a < n; a++) adjSetsById.set(a, adjS[a]);
  for (const c of rings) { const o = openingSet(members[c], adjSetsById); openSize += o.size; if (!o.exact) openExact = false; }
  // pieces (first count's own measure)
  const pm = n ? (() => { const tot = wl.reduce((a, b) => a + b, 0); return tot > 0 ? metrics(n, undEdges, wl, new Array(n).fill(1)) : { pieces: components(n, undEdges).length, largestLines: 0, largestPlaces: 1, shareL: 1, shareP: 1 / n, bound: 1, boundP: n }; })() : { pieces: 0, largestLines: 0, largestPlaces: 0, shareL: 1, shareP: 1, bound: 1, boundP: 1 };
  const Lp = n ? (pm.largestLines !== undefined ? pm.largestLines : 0) : 0;
  const bounds = (t, w, d) => ({
    free: ratio(t + w, t + d),
    best4: ratio(t + w, t + Math.max(w / 4, d)), greedy4: ratio(t + w, t + w / 4 + d),
    best50: ratio(t + w, t + Math.max(w / 50, d)), greedy50: ratio(t + w, t + w / 50 + d),
  });
  // width of the decomposition: with the entries' links (dependences and outline reads) and without them (dependences only)
  const allIds = nodes.map(x => x.i), ax = new Map(allIds.map((x, k) => [x, k]));
  const withE = new Set(), withEdges = [];
  const addW = (a, b) => { if (a === b) return; const k = a < b ? a + ',' + b : b + ',' + a; if (!withE.has(k)) { withE.add(k); withEdges.push([Math.min(a, b), Math.max(a, b)]); } };
  for (const d of ds) if (d.class === 'dep' || d.class === 'entry') addW(ax.get(d.link.u), ax.get(d.link.v));
  const twWith = treewidth(allIds.length, withEdges), twWithout = treewidth(n, undEdges);
  const lanes = laneWidth(nc, cadj);
  return {
    places: nodes.length, workPlaces: n, T, W, D, TShare: ratio(T, T + W), lines: T + W,
    bound: bounds(T, W, D), boundPlaces: bounds(Tp, n, Dp), Tp, Wp: n, Dp,
    pieces: pm.pieces, largestPieceLines: Lp, largestPiecePlaces: pm.largestPlaces,
    shareL: pm.shareL, shareP: pm.shareP, boundPiecePlaces: pm.boundP, boundFirstCount: pm.bound, boundPiece: ratio(T + W, T + Lp), boundPieceFree: pm.bound,
    lanes, rings: { count: ringSizes.length, sizes: ringSizes, openSize, openExact },
    treewidth: { with: twWith, without: twWithout },
    entries: entriesByKind, effectEntries: effEntries,
    dependences: und.size, links: ds.length,
  };
}

// ---------------------------------------------------------------- measure
export function measure(record, reading) {
  const R = typeof reading === 'string' ? READINGS[reading] : reading;
  if (!R) throw new Error('unknown reading ' + reading);
  const decisions = judge(record, R);
  const all = computeView(record, decisions, () => true, R);
  const code = computeView(record, decisions, n => !n.test && !n.conf, R);
  const cls = {}; for (const d of decisions) cls[d.class] = (cls[d.class] || 0) + 1;
  return { sha: record.sha, reading: R.name, all, code, nCode: code ? code.places : 0, verdicts: cls, unknown: record.unknown || null };
}

// ---------------------------------------------------------------- tables
const q = (a, p) => { if (!a.length) return NaN; const s = a.slice().sort((x, y) => x - y); const i = (s.length - 1) * p, lo = Math.floor(i), hi = Math.ceil(i); return s[lo] + (s[hi] - s[lo]) * (i - lo); };
const f2 = x => Number.isFinite(x) ? x.toFixed(2) : 'n/a';
const pct = x => Number.isFinite(x) ? (100 * x).toFixed(0) + ' %' : 'n/a';
const share = (a, pred) => a.filter(pred).length / (a.length || 1);
const mean = a => a.reduce((x, y) => x + y, 0) / (a.length || 1);
const row = cells => '| ' + cells.join(' | ') + ' |';
const mdTable = (head, rows) => [row(head), row(head.map(() => '---')), ...rows.map(row)].join('\n');

// the first count's filter for code places: 3 or more code places
const viewsOf = res => ({ all: res.all, code: res.code && res.code.places >= 3 ? res.code : null });

export function tables(byCodebase, readingNames = ['count1', 'optimistic', 'safe', 'paranoid'], opts = {}) {
  const out = [];
  const names = Object.keys(byCodebase);
  const keys = [...names, 'ALL'];
  const get = (k) => k === 'ALL' ? names.flatMap(n => byCodebase[n]) : byCodebase[k];
  const results = {}; // reading -> codebase -> [measure]
  for (const rn of readingNames) { results[rn] = {}; for (const k of names) results[rn][k] = byCodebase[k].map(rec => measure(rec, rn)); results[rn].ALL = names.flatMap(k => results[rn][k]); }
  out.push('### M1. The first count\'s measure under each reading: the share of the work in the largest piece (h), and one over it\n');
  out.push(mdTable(['codebase', 'places', 'reading', 'changes', 'median h', '90th h', 'one piece only', 'bound 1/h: median', '90th', 'share with bound 2 or more', '4 or more', '8 or more'],
    keys.flatMap(k => ['all', 'code'].flatMap(v => readingNames.map(rn => {
      const d = results[rn][k].map(r => viewsOf(r)[v]).filter(Boolean);
      const h = d.map(x => x.shareL), b = d.map(x => x.boundFirstCount);
      return [k, v === 'all' ? 'all' : 'code only (3+)', rn, d.length, f2(q(h, .5)), f2(q(h, .9)), pct(share(d, x => x.pieces === 1)), f2(q(b, .5)), f2(q(b, .9)), pct(share(b, x => x >= 2)), pct(share(b, x => x >= 4)), pct(share(b, x => x >= 8))];
    })))));
  out.push('');
  out.push('### M2. The design\'s bound (T + W) / (T + D): the template T written first, the work W, the heaviest chain of body reads D\n');
  out.push(mdTable(['codebase', 'places', 'reading', 'changes', 'bound, no lane limit: median', '90th', 'share with 2 or more', '4 or more', '8 or more', '4 lanes best: median', '4 lanes greedy', '50 lanes best', '50 lanes greedy', 'in places: median', 'in places, 4 lanes greedy'],
    keys.flatMap(k => ['all', 'code'].flatMap(v => readingNames.map(rn => {
      const d = results[rn][k].map(r => viewsOf(r)[v]).filter(Boolean);
      const b = d.map(x => x.bound.free);
      return [k, v === 'all' ? 'all' : 'code only (3+)', rn, d.length, f2(q(b, .5)), f2(q(b, .9)), pct(share(b, x => x >= 2)), pct(share(b, x => x >= 4)), pct(share(b, x => x >= 8)), f2(q(d.map(x => x.bound.best4), .5)), f2(q(d.map(x => x.bound.greedy4), .5)), f2(q(d.map(x => x.bound.best50), .5)), f2(q(d.map(x => x.bound.greedy50), .5)), f2(q(d.map(x => x.boundPlaces.free), .5)), f2(q(d.map(x => x.boundPlaces.greedy4), .5))];
    })))));
  out.push('');
  out.push('### M3. Beside the bound: the template\'s share, the width, the rings, the width of the decomposition\n');
  out.push(mdTable(['codebase', 'places', 'reading', 'changes', 'T share of lines: median', 'mean', 'width in lanes: median', 'largest', 'changes with a ring', 'ring places: median (rings only)', 'smallest opening set: median (rings only)', 'decomposition width with entries\' links: median', 'without', 'entries a change: median', 'one-line effect entries: total'],
    keys.flatMap(k => ['all', 'code'].flatMap(v => readingNames.map(rn => {
      const d = results[rn][k].map(r => viewsOf(r)[v]).filter(Boolean);
      const rg = d.filter(x => x.rings.count > 0);
      const ne = d.map(x => Object.values(x.entries).reduce((a, b) => a + b, 0));
      return [k, v === 'all' ? 'all' : 'code only (3+)', rn, d.length, f2(q(d.map(x => x.TShare), .5)), f2(mean(d.map(x => x.TShare))), f2(q(d.map(x => x.lanes), .5)), Math.max(0, ...d.map(x => x.lanes)), pct(share(d, x => x.rings.count > 0)), f2(q(rg.map(x => x.rings.sizes.reduce((a, b) => a + b, 0)), .5)), f2(q(rg.map(x => x.rings.openSize), .5)), f2(q(d.map(x => x.treewidth.with.w), .5)), f2(q(d.map(x => x.treewidth.without.w), .5)), f2(q(ne, .5)), d.reduce((a, x) => a + x.effectEntries, 0)];
    })))));
  out.push('');
  // what could not be attributed
  out.push('### M4. What could not be attributed (summed over the changes; from the records, the same under every reading)\n');
  out.push(mdTable(['codebase', 'changes', 'mutUnknown', 'unresolvedCalls', 'unresolvedNoTarget', 'parseErrors', 'filesNoIndex', 'placesNoFacts', 'ring places approximate (opening set not exact)', 'decomposition width approximate'],
    keys.map(k => {
      const rs = get(k), u = f => rs.reduce((a, r) => a + ((r.unknown && r.unknown[f]) || 0), 0);
      const ms = results[readingNames[readingNames.length - 1]][k];
      return [k, rs.length, u('mutUnknown'), u('unresolvedCalls'), u('unresolvedNoTarget'), u('parseErrors'), u('filesNoIndex'), u('placesNoFacts'), ms.filter(m => m.all && !m.all.rings.openExact).length, ms.filter(m => m.all && (m.all.treewidth.with.approx || m.all.treewidth.without.approx)).length];
    })));
  return out.join('\n');
}

// what each switch moves: from safe, one switch alone to its optimistic value; from optimistic one switch alone to its
// safe value. Medians of the design's bound and the share of changes at 2, 4, 8 times or more; the changes it moved.
export function switchTable(byCodebase, from = ['safe', 'optimistic']) {
  const names = Object.keys(byCodebase);
  const recs = names.flatMap(k => byCodebase[k]);
  const S = READINGS.safe, O = READINGS.optimistic;
  const view = (rd, v) => recs.map(r => viewsOf(measure(r, rd))[v]);
  const rows = [];
  for (const base of from) {
    const A = base === 'safe' ? S : O, B = base === 'safe' ? O : S;
    for (const v of ['all', 'code']) {
      const baseRes = view(A, v);
      const ok = baseRes.map(x => x != null);
      const bb = baseRes.filter(Boolean).map(x => x.bound.free);
      rows.push([`${base} as it is`, '-', v === 'all' ? 'all' : 'code (3+)', bb.length, f2(q(bb, .5)), pct(share(bb, x => x >= 2)), pct(share(bb, x => x >= 4)), pct(share(bb, x => x >= 8)), '-', '-']);
      for (const sw of SWITCHES) {
        if (JSON.stringify(A[sw]) === JSON.stringify(B[sw])) continue;
        const R2 = { ...A, [sw]: B[sw], name: `${base} with ${sw}=${JSON.stringify(B[sw])}` };
        const res = view(R2, v);
        const pairs = res.map((x, i) => x && baseRes[i] ? [baseRes[i].bound.free, x.bound.free] : null).filter(Boolean);
        const bs = pairs.map(p => p[1]);
        const moved = share(pairs, p => Math.abs(p[1] - p[0]) > 1e-9);
        rows.push([`${base} as it is`, `${sw} -> ${JSON.stringify(B[sw])}`, v === 'all' ? 'all' : 'code (3+)', pairs.length, f2(q(bs, .5)), pct(share(bs, x => x >= 2)), pct(share(bs, x => x >= 4)), pct(share(bs, x => x >= 8)), pct(moved), f2(mean(pairs.map(p => p[1] - p[0])))]);
      }
    }
  }
  return '### M5. What each switch moves (one switch changed, the rest as the named reading; the design\'s bound, no lane limit)\n\n' + mdTable(['start', 'switch set', 'places', 'changes', 'median bound', '2 or more', '4 or more', '8 or more', 'changes it moved', 'mean change of bound'], rows);
}

// ---------------------------------------------------------------- explain
export function explain(record, reading) {
  const R = typeof reading === 'string' ? READINGS[reading] : reading;
  const res = measure(record, R), decs = judge(record, R);
  const nm = i => { const n = record.nodes.find(x => x.i === i); return n ? `#${n.i} ${n.kind} ${n.file}::${n.key}${n.test ? ' [test]' : ''}` : `#${i}`; };
  const o = [];
  o.push(`change ${record.sha} (${record.name || ''}) ${record.subject || ''}`);
  o.push(`reading ${R.name}: ${JSON.stringify(R)}`);
  o.push(`\nplaces (${record.nodes.length}):`);
  for (const n of record.nodes) o.push(`  ${nm(n.i)}  +${n.add}/-${n.rem}${n.outline ? '  outline ' + JSON.stringify(n.outline) : ''}${n.effChanged ? '  effChanged ' + JSON.stringify(n.effChanged) : ''}`);
  o.push(`\nlinks (${decs.length}); the verdict of the policy and its clause:`);
  for (const d of decs) {
    const l = d.link, at = l.at ? ` at ${l.at[0]}:${l.at[1]}${l.at[2] != null ? ":" + l.at[2] : ""}` : '';
    o.push(`  ${nm(l.u)} -> ${nm(l.v)}  [${l.kind}/${l.part} how ${l.how} floor ${l.floor || '-'} eff ${l.eff ?? '-'}${at}]\n      => ${d.class.toUpperCase()}${d.tie ? ' (tie)' : ''}: ${d.clause}`);
  }
  for (const v of ['all', 'code']) {
    const m = res[v];
    o.push(`\nview ${v}: ${m ? '' : 'no places'}`);
    if (!m) continue;
    o.push(`  T ${m.T} lines in the template (entries ${JSON.stringify(m.entries)}), W ${m.W} lines of work in ${m.workPlaces} places, D ${m.D} lines the heaviest chain (${m.Dp} places); T share ${f2(m.TShare)}`);
    o.push(`  bound no lane limit ${f2(m.bound.free)}; 4 lanes best ${f2(m.bound.best4)} greedy ${f2(m.bound.greedy4)}; 50 lanes best ${f2(m.bound.best50)} greedy ${f2(m.bound.greedy50)}; in places ${f2(m.boundPlaces.free)}`);
    o.push(`  pieces ${m.pieces}, largest ${m.largestPieceLines} lines (${m.largestPiecePlaces} places); one over (T + largest piece) share ${f2(m.boundPiece)}; width in lanes ${m.lanes}`);
    o.push(`  rings ${m.rings.count} sizes [${m.rings.sizes.join(', ')}], smallest opening set ${m.rings.openSize}${m.rings.openExact ? '' : ' (approximate)'}; decomposition width with entries' links ${m.treewidth.with.w}${m.treewidth.with.approx ? ' (approx)' : ''}, without ${m.treewidth.without.w}${m.treewidth.without.approx ? ' (approx)' : ''}`);
  }
  o.push(`\nunattributed: ${JSON.stringify(record.unknown || null)}`);
  return o.join('\n');
}

// ---------------------------------------------------------------- cli
export function loadRecords(file) { return fs.readFileSync(file, 'utf8').split('\n').filter(l => l.trim()).map(l => JSON.parse(l)); }
var DONE
DONE
