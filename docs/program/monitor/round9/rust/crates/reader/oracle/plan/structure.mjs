// Plan view, second drawing: measure the real structure at each level before anything is drawn.
// Used by extract2.mjs (the first drawing's extractor with a few more fields kept). Reads nothing itself.
// A "part" of a plan = one rewrite of the task list that added steps; a rewrite that only reworded belongs to the part before.
const overlapMs = (a, b) => Math.min(a[1], b[1]) - Math.max(a[0], b[0]);

export function measureSession(s) {
  const steps = s.plan.steps, vers = s.plan.versions;
  // ---- parts: the rewrites that added steps
  const partVers = [...new Set(steps.map(p => p.ver))].sort((a, b) => a - b);
  const partOfVer = v => { let k = 0; partVers.forEach((pv, i) => { if (pv <= v) k = i }); return k + 1 };
  const parts = partVers.map((v, i) => ({ n: i + 1, ver: v, t: vers[v].t, said: vers[v].said, steps: steps.filter(p => p.ver === v).map(p => p.n), rewordedAt: [] }));
  vers.forEach((v, k) => { if (!partVers.includes(k)) parts[partOfVer(k) - 1].rewordedAt.push(v.t) });
  const stepPart = {}; for (const P of parts) for (const n of P.steps) stepPart[n] = P.n;
  // ---- a step held by more than one list: "contains" is then not a tree
  const carried = [];
  for (const p of steps) {
    const held = vers.map((v, k) => (v.items || []).includes(p.n) ? k : -1).filter(k => k >= 0);
    const into = [...new Set(held.map(partOfVer))].filter(n => n !== stepPart[p.n]);
    if (!into.length) continue;
    const unfinished = into.filter(n => { const t = parts[n - 1].t; return !(p.doneAt && p.doneAt <= t) });
    carried.push({ step: p.n, from: stepPart[p.n], into, intoUnfinished: unfinished, lists: held.length });
  }
  // ---- order in time: every time a step went in progress (or was ticked without a start), in clock order
  const ev = [];
  for (const p of steps) { p.spans.forEach(sp => ev.push({ t: sp[0], n: p.n })); if (!p.spans.length && p.doneAt) ev.push({ t: p.doneAt, n: p.n, tick: true }) }
  ev.sort((a, b) => a.t - b.t || a.n - b.n);
  const seq = []; for (const e of ev) if (!seq.length || seq.at(-1).n !== e.n) seq.push(e);
  const seen = new Set(), edges = []; let returns = 0;
  seq.forEach((e, i) => { const back = seen.has(e.n); if (back) returns++; if (i) edges.push({ a: seq[i - 1].n, b: e.n, t: e.t, back, plan: e.n === seq[i - 1].n + 1 }); seen.add(e.n) });
  const preds = {}; for (const e of edges) (preds[e.b] ||= new Set()).add(e.a);
  const twoPreds = Object.keys(preds).filter(k => preds[k].size > 1).map(Number);
  const neverTouched = steps.filter(p => !seen.has(p.n)).map(p => p.n);
  // ---- two steps in progress at once
  const parallel = [];
  for (let i = 0; i < steps.length; i++) for (let j = i + 1; j < steps.length; j++)
    if (steps[i].spans.some(a => steps[j].spans.some(b => overlapMs(a, b) > 1000))) parallel.push([steps[i].n, steps[j].n]);
  // ---- a file changed under two steps; a helper still working when a later step was in progress, or written to from another step
  const fileSteps = new Map();
  for (const p of steps) { const fs = [...p.files, ...p.helpers.flatMap(h => h.files)]; for (const f of fs) { const k = f.path.toLowerCase(); if (!fileSteps.has(k)) fileSteps.set(k, { file: f.short, steps: new Set() }); fileSteps.get(k).steps.add(p.n) } }
  const sharedFiles = [...fileSteps.values()].filter(x => x.steps.size > 1).map(x => ({ file: x.file, steps: [...x.steps] }));
  const lateHelpers = [];
  for (const p of steps) for (const h of p.helpers) { if (h.refused || !h.t1) continue; const into = [...new Set(seq.filter(e => e.n !== p.n && e.t > h.t && e.t < h.t1 - 60000).map(e => e.n))]; if (into.length) lateHelpers.push({ step: p.n, desc: h.desc, into }) }
  const agentStep = {}; for (const p of steps) for (const h of p.helpers) if (h.agentId) agentStep[h.agentId] = p.n;
  const resumed = [];
  for (const p of steps) for (const m of p.sentTo || []) if (agentStep[m] !== undefined && agentStep[m] !== p.n) resumed.push({ helperOf: agentStep[m], from: p.n });
  // ---- the same order, between parts
  const pseq = []; for (const e of seq) { const k = stepPart[e.n]; if (!pseq.length || pseq.at(-1) !== k) pseq.push(k) }
  const pseen = new Set(); let partReturns = 0; const partEdges = [];
  pseq.forEach((k, i) => { const back = pseen.has(k); if (back) partReturns++; if (i) partEdges.push({ a: pseq[i - 1], b: k, back }); pseen.add(k) });
  // ---- one step: who changed its files
  const twoAuthors = steps.map(p => { const m = new Map(); const add = (f, who) => { const k = f.path.toLowerCase(); (m.get(k) || m.set(k, new Set()).get(k)).add(who) }; p.files.forEach(f => add(f, 'session')); p.helpers.forEach((h, i) => h.files.forEach(f => add(f, 'h' + i))); return [...m.values()].filter(x => x.size > 1).length });
  return { lists: vers.length, parts, stepPart, carried, seq, edges, returns, twoPreds, neverTouched, parallel, sharedFiles, lateHelpers, resumed, partSeq: pseq, partEdges, partReturns, twoAuthors,
    helpersOfHelpers: s.orphanHelpers || 0 };
}

export function measureGroup(sessions) {
  const near = (a, b) => Math.abs(a - b) < 10 * 60 * 1000, links = [], leaving = [], messages = [];
  for (const s of sessions) for (const p of sessions) {
    if (p === s) continue;
    if (p.startedAll.some(x => !x.refused && x.title === s.title && near(x.t, s.start))) links.push({ from: p.short, to: s.short, kind: 'started' });
    if (s.firstSaidFull.includes(p.short) && p.start < s.start) links.push({ from: p.short, to: s.short, kind: 'named as the one before' });
    const b = p.start < s.start ? [...new Set(p.written.filter(w => w.endsWith('.md') && s.firstSaidFull.includes(w)))] : []; if (b.length) links.push({ from: p.short, to: s.short, kind: 'names a file it wrote', files: b });
  }
  for (const p of sessions) {
    for (const x of p.startedAll) if (!x.refused && !sessions.some(s => s !== p && s.title === x.title && near(x.t, s.start))) leaving.push({ from: p.short, title: x.title, t: x.t });
    for (const m of p.sent) { const to = sessions.find(s => m.to && (s.id === m.to || m.to.includes(s.short) || m.to.includes(s.id))); messages.push({ from: p.short, to: to ? to.short : '', raw: to ? '' : m.to.slice(0, 40), name: m.name, t: m.t }) }
  }
  const parents = {}; for (const l of links) (parents[l.to] ||= new Set()).add(l.from);
  return { nodes: sessions.length, links, twoParents: Object.keys(parents).filter(k => parents[k].size > 1), roots: sessions.filter(s => !parents[s.short]).map(s => s.short), leaving, messages,
    refusedStarts: sessions.reduce((a, p) => a + p.startedAll.filter(x => x.refused).length, 0) };
}
