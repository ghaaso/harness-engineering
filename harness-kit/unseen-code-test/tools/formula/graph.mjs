// graph.mjs: the figures of a cut, by the functions of ../carried/chains.mjs (its view(): union-find for connected
// pieces, Tarjan for rings, the heaviest chain over the graph of rings with a ring counted whole), copied and changed
// only to take a node count, an arc list and a weight per node. Added for the cut measurement (METHOD.md section 2):
// the width (largest set none of which waits for another; Dilworth on the graph of rings) and the groups (D262, D274).
// A program that counts; no model, no run.

export function figures(N, arcs, w) {
  const L = w.reduce((a, b) => a + b, 0);
  const out = Array.from({ length: N }, () => new Set());
  const p = Array.from({ length: N }, (_, k) => k); const find = (x) => { while (p[x] !== x) { p[x] = p[p[x]]; x = p[x]; } return x; };
  let ties = 0;
  for (const [a, b] of arcs) { if (a === b || a === undefined || b === undefined) continue; if (!out[a].has(b)) { out[a].add(b); ties++; } p[find(a)] = find(b); }
  const comp = new Map(); for (let k = 0; k < N; k++) { const r = find(k); const e = comp.get(r) || { places: 0, lines: 0 }; e.places++; e.lines += w[k]; comp.set(r, e); }
  let big = null, bigRoot = -1; for (const [r, e] of comp) if (!big || e.lines > big.lines) { big = e; bigRoot = r; }
  // rings: strongly connected components (iterative Tarjan), as chains.mjs
  const idx = new Int32Array(N).fill(-1), low = new Int32Array(N), on = new Uint8Array(N), scc = new Int32Array(N).fill(-1); const st = []; let t = 0, ns = 0;
  for (let s = 0; s < N; s++) { if (idx[s] !== -1) continue; const work = [[s, [...out[s]], 0]]; idx[s] = low[s] = t++; st.push(s); on[s] = 1;
    while (work.length) { const fr = work[work.length - 1]; const [v, nb] = fr;
      if (fr[2] < nb.length) { const u = nb[fr[2]++]; if (idx[u] === -1) { idx[u] = low[u] = t++; st.push(u); on[u] = 1; work.push([u, [...out[u]], 0]); } else if (on[u]) low[v] = Math.min(low[v], idx[u]); }
      else { work.pop(); if (work.length) { const par = work[work.length - 1][0]; low[par] = Math.min(low[par], low[v]); }
        if (low[v] === idx[v]) { for (;;) { const x = st.pop(); on[x] = 0; scc[x] = ns; if (x === v) break; } ns++; } } } }
  const sL = new Float64Array(ns), sP = new Int32Array(ns); for (let k = 0; k < N; k++) { sL[scc[k]] += w[k]; sP[scc[k]]++; }
  let ringL = 0, ringP = 0, rings = 0, placeL = 0; for (let c = 0; c < ns; c++) { if (sP[c] >= 2) { rings++; if (sL[c] > ringL) { ringL = sL[c]; ringP = sP[c]; } } }
  for (let k = 0; k < N; k++) placeL = Math.max(placeL, w[k]);
  const dagOut = Array.from({ length: ns }, () => new Set()); for (let a = 0; a < N; a++) for (const b of out[a]) if (scc[a] !== scc[b]) dagOut[scc[a]].add(scc[b]);
  const dL = new Float64Array(ns), dS = new Int32Array(ns), dP = new Int32Array(ns); let D = 0, steps = 0, chainPlaces = 0;
  for (let c = 0; c < ns; c++) { let bl = 0, bs = 0, bp = 0; for (const u of dagOut[c]) if (dL[u] > bl) { bl = dL[u]; bs = dS[u]; bp = dP[u]; }
    dL[c] = sL[c] + bl; dS[c] = 1 + bs; dP[c] = sP[c] + bp; if (dL[c] > D) { D = dL[c]; chainPlaces = dP[c]; } if (dS[c] > steps) steps = dS[c]; }
  let bigD = 0, bigRing = 0; for (let k = 0; k < N; k++) if (find(k) === bigRoot) { bigD = Math.max(bigD, dL[scc[k]]); if (sP[scc[k]] >= 2) bigRing = Math.max(bigRing, sL[scc[k]]); }
  // width: the largest antichain of the graph of rings = ns - maximum matching on reachability (Dilworth)
  const words = (ns + 31) >>> 5; const reach = Array.from({ length: ns }, () => new Uint32Array(words));
  for (let c = 0; c < ns; c++) for (const u of dagOut[c]) { reach[c][u >>> 5] |= 1 << (u & 31); const r = reach[u], m = reach[c]; for (let i = 0; i < words; i++) m[i] |= r[i]; }
  const adj = reach.map((m) => { const a = []; for (let i = 0; i < words; i++) { let x = m[i]; while (x) { const b = x & -x; a.push(i * 32 + 31 - Math.clz32(b)); x ^= b; } } return a; });
  const matchR = new Int32Array(ns).fill(-1); let matched = 0;
  for (let c = 0; c < ns; c++) { if (!adj[c].length) continue; const seen = new Uint8Array(ns);
    const tryK = (x) => { for (const u of adj[x]) { if (seen[u]) continue; seen[u] = 1; if (matchR[u] === -1 || tryK(matchR[u])) { matchR[u] = x; return true; } } return false; };
    if (tryK(c)) matched++; }
  const width = ns - matched;
  const pieces = comp.size;
  return { N, L, ties, pieces, pieceShare: big.lines / L, piecePlaces: big.places, rings, ringShare: ringL / L, ringPlaces: ringP, placeShare: placeL / L,
    chainShare: D / L, chainPlaces, steps, WoverD: L / D, pieceChainShare: bigD / big.lines, pieceRingShare: bigRing / big.lines, width, widthShare: width / N,
    _scc: scc, _ns: ns, _dag: dagOut, _sP: sP, _find: find };
}

// groups by matching rounds (added after the seal, written beside the method in CUT.md): the sealed rule below merges
// the heaviest pair first and so lets one group swallow the rest (one group on the first two plans). Here, as in
// multilevel coarsening's heavy-edge matching, each round matches every group under the floor at most once, with its
// heaviest neighbour not yet matched in the round whose merge keeps the order (a neighbour of weight 0 if none);
// rounds repeat until no group is under the floor or nothing merges.
export function groupsMatching(f, entrySets, floor) {
  const { _scc: scc, _ns: ns, _dag: dag, _sP: sP } = f;
  const gOf = Array.from({ length: ns }, (_, c) => c); const size = Array.from(sP); const alive = new Set(Array.from({ length: ns }, (_, c) => c));
  const G = (c) => { while (gOf[c] !== c) { gOf[c] = gOf[gOf[c]]; c = gOf[c]; } return c; };
  const eUnits = entrySets.map((s) => [...new Set(s.map((k) => scc[k]))]);
  const succ = () => { const m = new Map(); for (const g of alive) m.set(g, new Set()); for (let c = 0; c < ns; c++) for (const u of dag[c]) { const a = G(c), b = G(u); if (a !== b) m.get(a).add(b); } return m; };
  const reaches = (m, from, to) => { const seen = new Set([from]); const q = []; for (const x of m.get(from)) if (x !== to) q.push(x);
    while (q.length) { const x = q.pop(); if (x === to) return true; if (seen.has(x)) continue; seen.add(x); for (const y of m.get(x)) q.push(y); } return false; };
  for (let round = 0; round < ns; round++) {
    if (![...alive].some((g) => size[g] < floor) || alive.size < 2) break;
    const wt = new Map(); const add = (a, b, x) => { if (a === b) return; for (const [p, q] of [[a, b], [b, a]]) { const m = wt.get(p) || new Map(); m.set(q, (m.get(q) || 0) + x); wt.set(p, m); } };
    for (let c = 0; c < ns; c++) for (const u of dag[c]) add(G(c), G(u), 1);
    for (const us of eUnits) { const gs = [...new Set(us.map(G))]; if (gs.length > 1 && gs.length <= 60) for (let i = 0; i < gs.length; i++) for (let j = i + 1; j < gs.length; j++) add(gs[i], gs[j], 1); }
    let m = succ(); const taken = new Set(); let merged = 0;
    for (const g of [...alive].filter((x) => size[x] < floor).sort((p, q) => size[p] - size[q])) {
      if (taken.has(g) || !alive.has(g)) continue;
      const nb = [...(wt.get(g) || new Map())].filter(([h]) => alive.has(h) && !taken.has(h)).sort((p, q) => q[1] - p[1] || size[p[0]] - size[q[0]]).map(([h]) => h);
      const rest = [...alive].filter((h) => h !== g && !taken.has(h) && !nb.includes(h)).sort((p, q) => size[p] - size[q]);
      const to = [...nb, ...rest].find((h) => !reaches(m, g, h) && !reaches(m, h, g)); if (to === undefined) continue;
      gOf[g] = to; size[to] += size[g]; alive.delete(g); taken.add(to); taken.add(g); merged++; m = succ();
    }
    if (!merged) break;
  }
  const sizes = [...alive].map((g) => size[g]).sort((a, b) => b - a);
  let crossTies = 0; for (let c = 0; c < ns; c++) for (const u of dag[c]) if (G(c) !== G(u)) crossTies++;
  let crossEntries = 0; for (const us of eUnits) crossEntries += Math.max(0, new Set(us.map(G)).size - 1);
  return { floor, groups: alive.size, sizes, underFloor: sizes.filter((x) => x < floor).length, crossTies, crossEntries };
}

// groups (METHOD.md section 2): units are the rings and single places; merge heaviest crossing first while the graph of
// groups keeps an order; stop when every group holds at least the floor. entrySets: for each entry, the places it
// fixes or that read it. Greedy: its number of groups is a lower bound on an exact partition's.
export function groups(f, entrySets, floor) {
  const { _scc: scc, _ns: ns, _dag: dag, _sP: sP } = f;
  const gOf = Array.from({ length: ns }, (_, c) => c); const size = Array.from(sP); const alive = new Set(Array.from({ length: ns }, (_, c) => c));
  const G = (c) => { while (gOf[c] !== c) { gOf[c] = gOf[gOf[c]]; c = gOf[c]; } return c; };
  const eUnits = entrySets.map((s) => [...new Set(s.map((k) => scc[k]))]);
  const succ = () => { const m = new Map(); for (const g of alive) m.set(g, new Set()); for (let c = 0; c < ns; c++) for (const u of dag[c]) { const a = G(c), b = G(u); if (a !== b) m.get(a).add(b); } return m; };
  const reaches = (m, from, to, skipDirect) => { const seen = new Set([from]); const q = []; for (const x of m.get(from)) if (!(skipDirect && x === to)) q.push(x);
    while (q.length) { const x = q.pop(); if (x === to) return true; if (seen.has(x)) continue; seen.add(x); for (const y of m.get(x)) q.push(y); } return false; };
  const keepsOrder = (m, a, b) => !reaches(m, a, b, true) && !reaches(m, b, a, true);
  for (let guard = 0; guard < ns; guard++) {
    const small = [...alive].filter((g) => size[g] < floor); if (!small.length || alive.size < 2) break;
    const wt = new Map(); const add = (a, b, x) => { if (a === b) return; const k = a < b ? a + ',' + b : b + ',' + a; wt.set(k, (wt.get(k) || 0) + x); };
    for (let c = 0; c < ns; c++) for (const u of dag[c]) add(G(c), G(u), 1);
    for (const us of eUnits) { const gs = [...new Set(us.map(G))]; if (gs.length > 1 && gs.length <= 60) for (let i = 0; i < gs.length; i++) for (let j = i + 1; j < gs.length; j++) add(gs[i], gs[j], 1); }
    const m = succ();
    const cand = [...wt].map(([k, x]) => { const [a, b] = k.split(',').map(Number); return { a, b, x }; }).filter((e) => size[e.a] < floor || size[e.b] < floor)
      .sort((p, q) => q.x - p.x || (size[p.a] + size[p.b]) - (size[q.a] + size[q.b]));
    let done = false;
    for (const e of cand) if (keepsOrder(m, e.a, e.b)) { gOf[e.b] = e.a; size[e.a] += size[e.b]; alive.delete(e.b); done = true; break; }
    if (done) continue;
    // no weighted merge keeps the order: put the smallest group under the floor into the smallest group that keeps it
    const s = small.sort((p, q) => size[p] - size[q])[0];
    const others = [...alive].filter((g) => g !== s).sort((p, q) => size[p] - size[q]);
    const to = others.find((g) => keepsOrder(m, s, g)); if (to === undefined) break;
    gOf[s] = to; size[to] += size[s]; alive.delete(s);
  }
  const m = succ(); const sizes = [...alive].map((g) => size[g]).sort((a, b) => b - a);
  // crossing: ties between groups plus, for each entry, one for each further group it touches
  let crossTies = 0; for (let c = 0; c < ns; c++) for (const u of dag[c]) if (G(c) !== G(u)) crossTies++;
  let crossEntries = 0; for (const us of eUnits) crossEntries += Math.max(0, new Set(us.map(G)).size - 1);
  // order: the graph of groups has no circle
  const indeg = new Map([...alive].map((g) => [g, 0])); for (const [, s] of m) for (const y of s) indeg.set(y, indeg.get(y) + 1);
  const q = [...alive].filter((g) => indeg.get(g) === 0); let seen = 0; while (q.length) { const x = q.pop(); seen++; for (const y of m.get(x)) { indeg.set(y, indeg.get(y) - 1); if (indeg.get(y) === 0) q.push(y); } }
  return { floor, groups: alive.size, sizes, underFloor: sizes.filter((x) => x < floor).length, crossTies, crossEntries, ordered: seen === alive.size };
}
var DONE
DONE
