// Count 1 (RULES-2026-12-01.md): do clean anchors pick out right files? Tuning split only; processor only.
// Reading of data copied from ../../hybrid-counts/counts.mjs. usage: node count1.mjs [CR]
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
const CR = process.argv[2] || 'C:/Users/User/Documents/projects/card-run-2026-11/improve';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPOS = ['fixflow', 'clinic', 'zulip'];

function readNpyF8(p) {
  const b = fs.readFileSync(p);
  if (b.readUInt8(0) !== 0x93 || b.toString('latin1', 1, 6) !== 'NUMPY') throw new Error('not npy ' + p);
  const major = b.readUInt8(6);
  const hlen = major === 1 ? b.readUInt16LE(8) : b.readUInt32LE(8);
  const off = (major === 1 ? 10 : 12) + hlen;
  const header = b.toString('latin1', major === 1 ? 10 : 12, off);
  if (!header.includes("'<f8'") || header.includes("'fortran_order': True")) throw new Error('unexpected npy ' + header);
  return new Float64Array(b.buffer.slice(b.byteOffset + off, b.byteOffset + b.length));
}
const BK = ['0', '1', '2-4', '5+'];
const bkOf = (n) => (n === 0 ? 0 : n === 1 ? 1 : n <= 4 ? 2 : 3);
const AK = ['1', '2', '3+'];
const mk = () => ({ n: 0, right: 0 });

function repoCount(repo) {
  const D = `${CR}/U4/data/${repo}`;
  const plan = JSON.parse(fs.readFileSync(`${D}/plan.json`, 'utf8'));
  const commits = fs.readFileSync(`${D}/commits.jsonl`, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
  const files = commits.map((c) => [...new Set(c.ev.filter((e) => e[1] === 'A' || e[1] === 'M').map((e) => e[0]))]);
  const post = new Map();
  files.forEach((F, n) => {
    if (F.length < 2 || F.length > 50) return;
    for (const i of F) { if (!post.has(i)) post.set(i, []); post.get(i).push(n); }
  });
  const tune = plan.blocks.filter((b) => b.split === 'tune').sort((x, y) => x.k - y.k);
  const scores = readNpyF8(`${CR}/T2/rank/B2/${repo}.npy`);
  let row = 0;
  const A = { tasks: 0, noAnchor: 0, anySum: 0, anyRight: 0, outside: 0, outsideRight: 0,
    cleanSum: 0, cleanRight: 0, cleanTasks: 0,
    tie: BK.map(mk), anch: AK.map(mk),
    top: [1, 2, 3].map(() => ({ anchors: 0, anchorsRight: 0, tied: 0, tiedRight: 0, tasks: 0 })) };
  for (const bm of tune) {
    const blk = JSON.parse(fs.readFileSync(`${D}/blocks/${bm.k}.json`, 'utf8'));
    const ids = Object.keys(blk.alive).map(Number).sort((x, y) => x - y);
    const N = ids.length; const idx = new Map(ids.map((i, n) => [i, n]));
    const impNb = Array.from({ length: N }, () => []);
    for (const e of blk.imports) {
      const [a, c] = e.split(',').map(Number);
      if (!idx.has(a) || !idx.has(c)) continue;
      const x = idx.get(a), y = idx.get(c); impNb[x].push(y); impNb[y].push(x);
    }
    const hend = bm.hend;
    const cache = new Map();
    const tieOf = (x) => {
      if (cache.has(x)) return cache.get(x);
      const imp = new Set(impNb[x]); const jc = new Map();
      for (const c of post.get(ids[x]) || []) {
        if (c >= hend) break;
        for (const g of files[c]) { const y = idx.get(g); if (y === undefined || y === x) continue; if (!jc.has(y)) jc.set(y, new Set()); jc.get(y).add(c); }
      }
      const r = { imp, jc, all: new Set([...imp, ...jc.keys()]) }; cache.set(x, r); return r;
    };
    const txt = zlib.gunzipSync(fs.readFileSync(`${CR}/U4/tables/${repo}/tune/${bm.k}.csv.gz`)).toString('utf8');
    const lines = txt.split('\n'); const H = lines[0].split(',');
    const ci = Object.fromEntries(['commit', 'task', 'seed', 'cand', 'tie', 'label'].map((c) => [c, H.indexOf(c)]));
    const tasks = new Map();
    for (let li = 1; li < lines.length; li++) {
      if (!lines[li]) continue;
      const v = lines[li].split(','); const t = +v[ci.task];
      if (!tasks.has(t)) tasks.set(t, { rows: [] });
      tasks.get(t).rows.push({ cand: +v[ci.cand], tie: +v[ci.tie], label: +v[ci.label], s: scores[row++] });
    }
    for (const [, T] of tasks) {
      const rk = [...T.rows].sort((a, b) => b.s - a.s || a.tie - b.tie);
      if (!rk.some((r) => r.label === 1)) continue;
      A.tasks++;
      const top10 = rk.slice(0, 10); const out = rk.slice(10);
      const clean = top10.filter((r) => r.label === 1).map((r) => r.cand);
      A.outside += out.length; A.outsideRight += out.filter((r) => r.label === 1).length;
      const nb = new Set(); for (const g of top10) for (const y of tieOf(g.cand).all) nb.add(y);
      for (const r of out) if (nb.has(r.cand)) { A.anySum++; if (r.label === 1) A.anyRight++; }
      if (!clean.length) A.noAnchor++;
      else {
        A.cleanTasks++;
        for (const r of out) {
          const tied = clean.filter((a) => tieOf(a).all.has(r.cand));
          if (!tied.length) continue;
          const right = r.label === 1 ? 1 : 0;
          A.cleanSum++; A.cleanRight += right;
          const cj = new Set(); for (const a of tied) for (const c of tieOf(a).jc.get(r.cand) || []) cj.add(c);
          const b = bkOf(cj.size); A.tie[b].n++; A.tie[b].right += right;
          const k = Math.min(tied.length, 3) - 1; A.anch[k].n++; A.anch[k].right += right;
        }
      }
      [1, 2, 3].forEach((m, j) => {
        const anc = top10.slice(0, m); const T3 = A.top[j];
        T3.tasks++; T3.anchors += m; T3.anchorsRight += anc.filter((r) => r.label === 1).length;
        for (const r of out) if (anc.some((a) => tieOf(a.cand).all.has(r.cand))) { T3.tied++; if (r.label === 1) T3.tiedRight++; }
      });
    }
  }
  if (row !== scores.length) throw new Error(`${repo}: row mismatch`);
  const rightTied = A.tie.reduce((s, b) => s + b.right, 0);
  const f = (x, n) => (n ? +(x / n).toFixed(5) : null);
  return {
    tasks: A.tasks,
    reproduce: { tied_to_any_top10_per_task: +(A.anySum / A.tasks).toFixed(1), share_right: f(A.anyRight, A.anySum) },
    base_rate_outside_top10: f(A.outsideRight, A.outside), outside_files_total: A.outside, outside_right_total: A.outsideRight, outside_per_task: +(A.outside / A.tasks).toFixed(1),
    part1_share_tasks_no_clean_anchor: f(A.noAnchor, A.tasks), tasks_no_anchor: A.noAnchor,
    part2: { tied_to_clean_per_task_all_tasks: +(A.cleanSum / A.tasks).toFixed(1),
      tied_to_clean_per_task_tasks_with_anchor: +(A.cleanSum / A.cleanTasks).toFixed(1),
      share_right: f(A.cleanRight, A.cleanSum), right_files_tied_total: A.cleanRight,
      ratio_to_any_top10_share: +((A.cleanRight / A.cleanSum) / (A.anyRight / A.anySum)).toFixed(3) },
    part3_by_joint_changes: Object.fromEntries(BK.map((k, i) => [k, { files_per_task: +(A.tie[i].n / A.tasks).toFixed(2), share_right: f(A.tie[i].right, A.tie[i].n),
      right_files: A.tie[i].right, share_of_tied_right_files: f(A.tie[i].right, rightTied) }])),
    part3_by_distinct_anchors: Object.fromEntries(AK.map((k, i) => [k, { files_per_task: +(A.anch[i].n / A.tasks).toFixed(2), share_right: f(A.anch[i].right, A.anch[i].n),
      right_files: A.anch[i].right, share_of_tied_right_files: f(A.anch[i].right, rightTied) }])),
    part4_top_m_anchors: Object.fromEntries([1, 2, 3].map((m, j) => [`top${m}`, { anchor_precision: f(A.top[j].anchorsRight, A.top[j].anchors),
      tied_outside_top10_per_task: +(A.top[j].tied / A.top[j].tasks).toFixed(1), share_right: f(A.top[j].tiedRight, A.top[j].tied) }])),
  };
}
const out = { made: new Date().toISOString(), data: 'tuning split only', repos: {} };
for (const r of REPOS) { const t = Date.now(); out.repos[r] = repoCount(r); console.error(r, Date.now() - t, 'ms'); }
fs.writeFileSync(path.join(HERE, 'count1.json'), JSON.stringify(out, null, 1));
console.log(JSON.stringify(out, null, 1));
