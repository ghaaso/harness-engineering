// Small graph helpers for the count: components, the kind of link that holds a piece, the longest chain.
export function components(n, edges) { // nodes 0..n-1; edges [u, v, ...]; returns array of arrays
  const p = Array.from({ length: n }, (_, i) => i);
  const f = x => { while (p[x] !== x) { p[x] = p[p[x]]; x = p[x]; } return x; };
  for (const e of edges) { const a = f(e[0]), b = f(e[1]); if (a !== b) p[a] = b; }
  const m = new Map();
  for (let i = 0; i < n; i++) { const r = f(i); let a = m.get(r); if (!a) { a = []; m.set(r, a); } a.push(i); }
  return [...m.values()];
}

// Largest piece by weight w[]; ties by size.
export function largest(comps, w) {
  let best = null, bw = -1, bs = -1;
  for (const c of comps) { let s = 0; for (const i of c) s += w[i]; if (s > bw || (s === bw && c.length > bs)) { best = c; bw = s; bs = c.length; } }
  return { comp: best, weight: bw };
}

export function metrics(n, edges, w, cnt) { // cnt[i]: how many places node i stands for (1, or a file's places)
  const comps = components(n, edges);
  const totalW = w.reduce((a, b) => a + b, 0), totalC = cnt.reduce((a, b) => a + b, 0);
  const byLines = largest(comps, w);
  let bestC = null, bc = -1;
  for (const c of comps) { let s = 0; for (const i of c) s += cnt[i]; if (s > bc) { bc = s; bestC = c; } }
  const cLinesShare = byLines.weight / totalW;
  let cLines = 0; for (const i of byLines.comp) cLines += cnt[i];
  return {
    nodes: n, places: totalC, pieces: comps.length,
    largestPlaces: bc, shareP: bc / totalC, // largest piece by number of places
    largestLines: byLines.weight, shareL: cLinesShare, // largest piece by writing
    placesInHeaviest: cLines,
    bound: 1 / cLinesShare, boundP: totalC / bc,
    sizes: comps.map(c => c.reduce((a, i) => a + cnt[i], 0)).sort((a, b) => b - a).slice(0, 12),
    heaviest: byLines.comp,
  };
}

const PRIORITY = ['type', 'call', 'data', 'list-read', 'list', 'new-name', 'face', 'rename', 'conf', 'lex', 'lex-new', 'joint'];
function maxComp(nodes, edges) { // nodes: array of ids; edges among them; returns size of largest component
  const idx = new Map(nodes.map((x, i) => [x, i]));
  const es = [];
  for (const e of edges) { const a = idx.get(e[0]), b = idx.get(e[1]); if (a !== undefined && b !== undefined) es.push([a, b]); }
  return components(nodes.length, es).reduce((m, c) => Math.max(m, c.length), 0);
}
// Which kind of link holds the piece together: the kind whose removal leaves the smallest largest piece (half the piece or less);
// otherwise a single place whose removal does; otherwise "mixed".
export function holdKind(compNodes, edges, nodeInfo) {
  const n = compNodes.length;
  if (n <= 1) return { kind: 'none', hub: null };
  const set = new Set(compNodes);
  const ce = edges.filter(e => set.has(e[0]) && set.has(e[1]));
  const kinds = [...new Set(ce.map(e => e[2]))];
  let bestK = null, bestR = Infinity;
  for (const k of kinds) {
    const r = maxComp(compNodes, ce.filter(e => e[2] !== k));
    if (r < bestR || (r === bestR && PRIORITY.indexOf(k) < PRIORITY.indexOf(bestK))) { bestR = r; bestK = k; }
  }
  const half = Math.max(1, Math.floor(n / 2));
  let kind = bestR <= half ? bestK : 'mixed';
  // a single place whose removal splits the piece
  let hub = null, hubR = Infinity;
  if (n >= 3) {
    for (const v of compNodes) {
      const rest = compNodes.filter(x => x !== v);
      const r = maxComp(rest, ce.filter(e => e[0] !== v && e[1] !== v));
      if (r < hubR) { hubR = r; hub = v; }
    }
    if (!(hubR <= Math.max(1, Math.floor((n - 1) / 2)))) hub = null;
  }
  return { kind, hub, kindRemaining: bestR, kindsPresent: kinds, edgeCounts: ce.reduce((a, e) => { a[e[2]] = (a[e[2]] || 0) + 1; return a; }, {}) };
}

// Longest chain of true dependence: directed edges u -> v mean u needs what v writes. Cycles count as one step.
export function longestChain(n, dedges) {
  const adj = Array.from({ length: n }, () => []);
  for (const [u, v] of dedges) adj[u].push(v);
  // Tarjan SCC (iterative)
  const idx = new Array(n).fill(-1), low = new Array(n).fill(0), on = new Array(n).fill(false), comp = new Array(n).fill(-1);
  let counter = 0, nc = 0; const stack = [];
  for (let s = 0; s < n; s++) {
    if (idx[s] !== -1) continue;
    const work = [[s, 0]];
    idx[s] = low[s] = counter++; stack.push(s); on[s] = true;
    while (work.length) {
      const top = work[work.length - 1]; const v = top[0];
      if (top[1] < adj[v].length) {
        const w = adj[v][top[1]++];
        if (idx[w] === -1) { idx[w] = low[w] = counter++; stack.push(w); on[w] = true; work.push([w, 0]); }
        else if (on[w]) low[v] = Math.min(low[v], idx[w]);
      } else {
        if (low[v] === idx[v]) { let w; do { w = stack.pop(); on[w] = false; comp[w] = nc; } while (w !== v); nc++; }
        work.pop();
        if (work.length) { const u = work[work.length - 1][0]; low[u] = Math.min(low[u], low[v]); }
      }
    }
  }
  const size = new Array(nc).fill(0); for (let i = 0; i < n; i++) size[comp[i]]++;
  const cadj = Array.from({ length: nc }, () => new Set());
  for (const [u, v] of dedges) if (comp[u] !== comp[v]) cadj[comp[u]].add(comp[v]);
  const memo = new Array(nc).fill(0);
  const order = []; const seen = new Array(nc).fill(0);
  // Tarjan numbers components in reverse topological order, so a component's successors have smaller numbers
  let best = 0;
  for (let c = 0; c < nc; c++) { let m = 0; for (const d of cadj[c]) m = Math.max(m, memo[d]); memo[c] = m + 1; best = Math.max(best, memo[c]); }
  return { chain: best, ring: size.some(s => s > 1), ringPlaces: size.filter(s => s > 1).reduce((a, b) => a + b, 0) };
}
var DONE
DONE
