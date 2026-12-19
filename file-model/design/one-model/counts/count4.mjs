// Count 4 (RULES-2026-12-01.md): what share of the right files does an untrained shortlist hold?
// Channels (untrained), merged by reciprocal rank fusion, score = sum over channels of 1/(60+rank).
// Tuning split only; no held-out block, table or truth is opened. Processor only, no model.
// usage: node count4.mjs [CR]    writes count4.json beside this file. count2.mjs imports the helpers below.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

export const CR = process.argv[2] && !process.argv[2].endsWith('.mjs') ? process.argv[2] : 'C:/Users/User/Documents/projects/card-run-2026-11/improve';
export const HERE = path.dirname(fileURLToPath(import.meta.url));
export const REPOS = ['fixflow', 'clinic', 'zulip'];
export const KS = [50, 64, 100, 200];
const RRFK = 60;

export function readNpy(p) {
  const b = fs.readFileSync(p);
  if (b.readUInt8(0) !== 0x93 || b.toString('latin1', 1, 6) !== 'NUMPY') throw new Error('not npy ' + p);
  const major = b.readUInt8(6);
  const hlen = major === 1 ? b.readUInt16LE(8) : b.readUInt32LE(8);
  const off = (major === 1 ? 10 : 12) + hlen;
  const header = b.toString('latin1', major === 1 ? 10 : 12, off);
  if (header.includes("'fortran_order': True")) throw new Error('fortran npy ' + p);
  const ab = b.buffer.slice(b.byteOffset + off, b.byteOffset + b.length);
  if (header.includes("'<f8'")) return new Float64Array(ab);
  if (header.includes("'<f4'")) return new Float32Array(ab);
  throw new Error('dtype ' + header);
}

// ranks with ties given the average rank of their group; items with score <= 0 are not in the channel
export function channelRanks(items /* [[id, score]] */) {
  const pos = items.filter((x) => x[1] > 0).sort((a, b) => b[1] - a[1]);
  const m = new Map();
  for (let i = 0; i < pos.length;) {
    let j = i; while (j < pos.length && pos[j][1] === pos[i][1]) j++;
    const avg = (i + 1 + j) / 2; // mean of ranks i+1..j
    for (let t = i; t < j; t++) m.set(pos[t][0], avg);
    i = j;
  }
  return m;
}
export function rrf(rankMaps) {
  const s = new Map();
  for (const rm of rankMaps) for (const [id, r] of rm) s.set(id, (s.get(id) || 0) + 1 / (RRFK + r));
  return s;
}
// share of `truth` ids inside the top k of score map; a tie group straddling k counts the fraction that fits;
// ids with no score count 0 (not in any channel)
export function creditAt(scoreMap, truth, ks) {
  const vals = [...scoreMap.values()].sort((a, b) => b - a);
  const out = Object.fromEntries(ks.map((k) => [k, 0]));
  for (const f of truth) {
    const s = scoreMap.get(f);
    if (s === undefined) continue;
    // first index with value <= s, and first index with value < s
    let lo = 0, hi = vals.length; while (lo < hi) { const m = (lo + hi) >> 1; if (vals[m] > s) lo = m + 1; else hi = m; }
    const above = lo; let lo2 = lo, hi2 = vals.length; while (lo2 < hi2) { const m = (lo2 + hi2) >> 1; if (vals[m] >= s) lo2 = m + 1; else hi2 = m; }
    const g = lo2 - above;
    for (const k of ks) out[k] += Math.max(0, Math.min(1, (k - above) / g));
  }
  return out;
}
const add = (a, b) => { for (const k of Object.keys(b)) a[k] = (a[k] || 0) + b[k]; return a; };
const zero = () => Object.fromEntries(KS.map((k) => [k, 0]));
const pct = (x, n) => +(100 * x / n).toFixed(1);

// ---------------------------------------------------------------- change question
function changeRepo(repo) {
  const D = `${CR}/U4/data/${repo}`;
  const plan = JSON.parse(fs.readFileSync(`${D}/plan.json`, 'utf8'));
  const tune = plan.blocks.filter((b) => b.split === 'tune').sort((x, y) => x.k - y.k);
  const trees = readNpy(`${CR}/T2/rank/B2/${repo}.npy`);
  let row = 0, nTasks = 0, truthN = 0;
  const A = { trees: zero(), fused: zero(), L: zero(), H: zero(), G: zero(), LH: zero(), LHG: zero() };
  for (const bm of tune) {
    const blk = JSON.parse(fs.readFileSync(`${D}/blocks/${bm.k}.json`, 'utf8'));
    const N = Object.keys(blk.alive).length;
    const S = readNpy(`${CR}/T2/diff/${repo}/${bm.k}.npy`);
    const lines = zlib.gunzipSync(fs.readFileSync(`${CR}/U4/tables/${repo}/tune/${bm.k}.csv.gz`)).toString('utf8').split('\n');
    const H = lines[0].split(',');
    const ci = Object.fromEntries(['task', 'cand', 'tie', 'label', 'PC', 'IMP_SC', 'IMP_CS'].map((c) => [c, H.indexOf(c)]));
    const tasks = new Map();
    for (let li = 1; li < lines.length; li++) {
      if (!lines[li]) continue;
      const v = lines[li].split(',');
      const t = +v[ci.task];
      if (!tasks.has(t)) tasks.set(t, []);
      tasks.get(t).push({ cand: +v[ci.cand], tie: +v[ci.tie], label: +v[ci.label], pc: +v[ci.PC], g: +v[ci.IMP_SC] + +v[ci.IMP_CS], s: trees[row++] });
    }
    if (S.length !== tasks.size * N) throw new Error(`${repo} block ${bm.k}: diff matrix ${S.length} vs ${tasks.size}x${N}`);
    for (const [t, rows] of tasks) {
      const truth = rows.filter((r) => r.label === 1).map((r) => r.cand);
      if (!truth.length) continue;
      nTasks++; truthN += truth.length;
      // trees (as counts.mjs): ties by the table's tie column
      const rk = [...rows].sort((a, b) => b.s - a.s || a.tie - b.tie);
      const rank = new Map(rk.map((r, n) => [r.cand, n + 1]));
      for (const f of truth) for (const k of KS) if (rank.get(f) <= k) A.trees[k]++;
      const cL = channelRanks(rows.map((r) => [r.cand, S[t * N + r.cand]]));
      const cH = channelRanks(rows.map((r) => [r.cand, r.pc]));
      const cG = channelRanks(rows.map((r) => [r.cand, r.g]));
      add(A.L, creditAt(rrf([cL]), truth, KS)); add(A.H, creditAt(rrf([cH]), truth, KS)); add(A.G, creditAt(rrf([cG]), truth, KS));
      add(A.LH, creditAt(rrf([cL, cH]), truth, KS));
      add(A.fused, creditAt(rrf([cL, cH, cG]), truth, KS));
    }
  }
  if (row !== trees.length) throw new Error('row count');
  const sh = (o) => Object.fromEntries(KS.map((k) => [k, pct(o[k], truthN)]));
  return { tasks: nTasks, truth_files: truthN, trees: sh(A.trees), fused_L_H_G: sh(A.fused), fused_L_H: sh(A.LH), L_alone: sh(A.L), H_alone: sh(A.H), G_alone: sh(A.G) };
}

// ---------------------------------------------------------------- issue question
export const rdj = (p) => fs.readFileSync(p, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
// does the (lower-cased) text contain s as a whole token (letters, digits, underscore do not touch it)?
function mentions(text, s) {
  let i = text.indexOf(s);
  while (i >= 0) {
    const before = text[i - 1], after = text[i + s.length];
    if (!(before && /[a-z0-9_]/.test(before)) && !(after && /[a-z0-9_]/.test(after))) return true;
    i = text.indexOf(s, i + 1);
  }
  return false;
}
// strongest name match of file p in lower-cased text: 3 full path, 2 base name, 1 stem (base name without extension, 4+ chars)
export function nameScore(low, p) {
  const pl = p.toLowerCase(), bn = pl.slice(pl.lastIndexOf('/') + 1);
  if (mentions(low, pl)) return 3;
  if (mentions(low, bn)) return 2;
  const st = bn.replace(/[.][^.]+$/, '');
  if (st.length >= 4 && mentions(low, st)) return 1;
  return 0;
}
export function issueData(repo) {
  const D = `${CR}/U1/cardfmt/${repo}`;
  const qs = rdj(`${D}/queries.jsonl`);
  const files = rdj(`${D}/files.jsonl`).map((f) => f.path);
  const bm = new Map(rdj(`${D}/rank_bm25.jsonl`).map((r) => [r.qid, r.scores]));
  const a2 = new Map(rdj(`${D}/rank_a2.jsonl`).map((r) => [r.qid, r.scores]));
  // H from the tuning table: co_inv = co-change from the top-3 files of the text arm, 1/|e| (U1 signals.py)
  const co = new Map();
  const lines = zlib.gunzipSync(fs.readFileSync(`${CR}/U1/table/tune.csv.gz`)).toString('utf8').split('\n');
  const Hd = lines[0].split(',');
  const iR = Hd.indexOf('repo'), iQ = Hd.indexOf('qid'), iP = Hd.indexOf('path'), iC = Hd.indexOf('co_inv');
  for (let li = 1; li < lines.length; li++) {
    if (!lines[li]) continue;
    const v = lines[li].split(',');
    if (v[iR] !== repo) continue;
    // paths with commas would break the split; check the column count
    if (v.length !== Hd.length) throw new Error('table row with extra commas: ' + lines[li].slice(0, 80));
    const c = +v[iC];
    if (c > 0) { if (!co.has(v[iQ])) co.set(v[iQ], []); co.get(v[iQ]).push([v[iP], c]); }
  }
  // base names that occur once in the repository are unambiguous; E scores a full path 2, a base name 1
  const base = (p) => p.slice(p.lastIndexOf('/') + 1);
  return { qs, files, bm, a2, co, base };
}
export function channelE(q, files) {
  const low = q.query.toLowerCase();
  return channelRanks(files.map((p) => [p, nameScore(low, p) >= 2 ? nameScore(low, p) : 0]));
}
export function namesRight(q) {
  const low = q.query.toLowerCase();
  return q.truth.some((p) => nameScore(low, p) > 0);
}

function issueRepo(repo) {
  const { qs, files, bm, a2, co, base } = issueData(repo);
  const groups = { all: { n: 0, truth: 0 }, names: { n: 0, truth: 0 }, nonames: { n: 0, truth: 0 } };
  const acc = {};
  for (const g of Object.keys(groups)) acc[g] = { trees: zero(), fused: zero(), fusedNoE: zero(), L: zero(), H: zero(), E: zero() };
  for (const q of qs) {
    const cE = channelE(q, files);
    const cL = channelRanks(bm.get(q.qid));
    const cH = channelRanks(co.get(q.qid) || []);
    const truth = q.truth;
    const order = [...a2.get(q.qid)].sort((a, b) => b[1] - a[1]);
    const pos = new Map(order.map((x, n) => [x[0], n + 1]));
    const tr = zero();
    for (const p of truth) for (const k of KS) if (pos.get(p) <= k) tr[k]++;
    const parts = {
      fused: creditAt(rrf([cE, cL, cH]), truth, KS), fusedNoE: creditAt(rrf([cL, cH]), truth, KS),
      L: creditAt(rrf([cL]), truth, KS), H: creditAt(rrf([cH]), truth, KS), E: creditAt(rrf([cE]), truth, KS),
    };
    const gs = ['all', namesRight(q) ? 'names' : 'nonames'];
    for (const g of gs) {
      groups[g].n++; groups[g].truth += truth.length;
      add(acc[g].trees, tr);
      for (const [name, v] of Object.entries(parts)) add(acc[g][name], v);
    }
  }
  const res = {};
  for (const g of Object.keys(groups)) {
    const T = groups[g].truth;
    res[g] = { queries: groups[g].n, truth_files: T };
    for (const [name, v] of Object.entries(acc[g])) res[g][name] = T ? Object.fromEntries(KS.map((k) => [k, pct(v[k], T)])) : null;
  }
  return res;
}

// information only: how many of the stored raw commit messages (history, first 1500 characters) name a right file
function rawNames(repo) {
  const { qs } = issueData(repo);
  const lines = zlib.gunzipSync(fs.readFileSync(`${CR}/U1/${repo}/history.jsonl.gz`)).toString('utf8').split(String.fromCharCode(10));
  const hist = new Map(lines.filter((l) => l).map((l) => JSON.parse(l)).map((h) => [h.h, h.msg]));
  let have = 0, names = 0;
  for (const q of qs) {
    const m = hist.get(q.commit); if (m === undefined) continue; have++;
    if (q.truth.some((p) => nameScore(m.toLowerCase(), p) > 0)) names++;
  }
  return { queries: qs.length, raw_message_in_history: have, raw_names_a_right_file: names };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const out = { made: new Date().toISOString(), data: 'tuning split only', ks: KS, change: {}, issue: {} };
  for (const r of REPOS) { const t = Date.now(); out.change[r] = changeRepo(r); console.error(r, 'change', Date.now() - t, 'ms'); }
  for (const r of REPOS) { const t = Date.now(); out.issue[r] = issueRepo(r); console.error(r, 'issue', Date.now() - t, 'ms'); }
  for (const r of REPOS) out.issue[r].raw_message_check = rawNames(r);
  fs.writeFileSync(path.join(HERE, 'count4.json'), JSON.stringify(out, null, 1));
  console.log(JSON.stringify(out, null, 1));
}
