// Two processor-only counts that decide whether the hybrid (GRAPH-TRANSFORMER-HYBRID-2026-11-30.md) earns card time.
// (a) right files tied to another right file other than the starting file (change question), and what that could add
//     to P@10 at most; (b) right files inside the first stage's top 200 (change and issue questions).
// Opens tuning data only (the round's tuning tables, blocks and queries); held-out blocks, tables and truth are never read.
// usage: node counts.mjs [CR]   CR = the card run's improve folder (default below). Writes counts.json beside this file.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const CR = process.argv[2] || 'C:/Users/User/Documents/projects/card-run-2026-11/improve';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPOS = ['fixflow', 'clinic', 'zulip'];
const KS = [10, 50, 200];

function readNpyF8(p) {
  const b = fs.readFileSync(p);
  if (b.readUInt8(0) !== 0x93 || b.toString('latin1', 1, 6) !== 'NUMPY') throw new Error('not npy ' + p);
  const major = b.readUInt8(6);
  const hlen = major === 1 ? b.readUInt16LE(8) : b.readUInt32LE(8);
  const off = (major === 1 ? 10 : 12) + hlen;
  const header = b.toString('latin1', major === 1 ? 10 : 12, off);
  if (!header.includes("'<f8'") || header.includes("'fortran_order': True")) throw new Error('unexpected npy ' + header);
  const ab = b.buffer.slice(b.byteOffset + off, b.byteOffset + b.length);
  return new Float64Array(ab);
}

const dirOf = (p) => { const i = p.lastIndexOf('/'); return i < 0 ? '' : p.slice(0, i); };
const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : NaN);

// ------------------------------------------------------------------ change question (U4 data, T2's B2 tuning scores)
function changeRepo(repo) {
  const D = `${CR}/U4/data/${repo}`;
  const plan = JSON.parse(fs.readFileSync(`${D}/plan.json`, 'utf8'));
  const commits = fs.readFileSync(`${D}/commits.jsonl`, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
  // the card's transactions: commits of 2..50 distinct A/M files; posting list per global file id (ascending commit index)
  const files = commits.map((c) => [...new Set(c.ev.filter((e) => e[1] === 'A' || e[1] === 'M').map((e) => e[0]))]);
  const post = new Map();
  files.forEach((F, n) => {
    if (F.length < 2 || F.length > 50) return;
    for (const i of F) { if (!post.has(i)) post.set(i, []); post.get(i).push(n); }
  });
  const coChanged = (a, b, hend) => {
    const A = post.get(a), B = post.get(b);
    if (!A || !B) return false;
    let i = 0, j = 0;
    while (i < A.length && j < B.length && A[i] < hend && B[j] < hend) {
      if (A[i] === B[j]) return true;
      if (A[i] < B[j]) i++; else j++;
    }
    return false;
  };

  const tune = plan.blocks.filter((b) => b.split === 'tune').sort((x, y) => x.k - y.k);
  const scores = readNpyF8(`${CR}/T2/rank/B2/${repo}.npy`);
  let row = 0;
  const perCommit = new Map(); // commit -> {p10:[], ub:[], ubLinkOnly:[]}
  const tally = { tasks: 0, tasksMulti: 0, truth: 0, truthMulti: 0, tiedSeed: 0, tiedOther: 0, tiedOtherNotSeed: 0,
    folderSeed: 0, folderOther: 0, folderOtherNotSeed: 0, anyOtherNotSeed: 0, liftable: 0, outsideTop10Truth: 0,
    inTop: Object.fromEntries(KS.map((k) => [k, 0])), inTopPC: Object.fromEntries(KS.map((k) => [k, 0])), files: [],
    nbOutside: 0, nbOutsideTruth: 0, outside: 0, outsideTruth: 0 };

  for (const bm of tune) {
    const blk = JSON.parse(fs.readFileSync(`${D}/blocks/${bm.k}.json`, 'utf8'));
    const ids = Object.keys(blk.alive).map(Number).sort((x, y) => x - y);
    const N = ids.length;
    const gid = (n) => ids[n];
    const idx = new Map(ids.map((i, n) => [i, n]));
    const paths = ids.map((i) => blk.alive[String(i)]);
    const imp = new Set();
    const impNb = Array.from({ length: N }, () => []);
    for (const e of blk.imports) {
      const [a, c] = e.split(',').map(Number);
      if (!idx.has(a) || !idx.has(c)) continue;
      const x = idx.get(a), y = idx.get(c);
      imp.add(x * N + y); imp.add(y * N + x); impNb[x].push(y); impNb[y].push(x);
    }
    const linked = (x, y, hend) => imp.has(x * N + y) || coChanged(gid(x), gid(y), hend);
    const hend = bm.hend;
    const nbCache = new Map(); // block idx -> Set of block idx tied by co-change (< hend) or import
    const nbOf = (x) => {
      if (nbCache.has(x)) return nbCache.get(x);
      const s = new Set(impNb[x]);
      for (const c of post.get(gid(x)) || []) {
        if (c >= hend) break;
        for (const g of files[c]) { const y = idx.get(g); if (y !== undefined && y !== x) s.add(y); }
      }
      nbCache.set(x, s); return s;
    };
    tally.files.push(N);

    // read the block's tuning table (every candidate; seed excluded), rows aligned with the B2 score array
    const txt = zlib.gunzipSync(fs.readFileSync(`${CR}/U4/tables/${repo}/tune/${bm.k}.csv.gz`)).toString('utf8');
    const lines = txt.split('\n');
    const H = lines[0].split(',');
    const ci = Object.fromEntries(['k', 'commit', 'task', 'seed', 'cand', 'tie', 'label', 'PC'].map((c) => [c, H.indexOf(c)]));
    const tasks = new Map();
    for (let li = 1; li < lines.length; li++) {
      if (!lines[li]) continue;
      const v = lines[li].split(',');
      const t = +v[ci.task];
      if (!tasks.has(t)) tasks.set(t, { commit: +v[ci.commit], seed: +v[ci.seed], rows: [] });
      tasks.get(t).rows.push({ cand: +v[ci.cand], tie: +v[ci.tie], label: +v[ci.label], pc: +v[ci.PC], s: scores[row++] });
    }

    for (const [, T] of tasks) {
      const rk = [...T.rows].sort((a, b) => b.s - a.s || a.tie - b.tie);
      const rkPC = [...T.rows].sort((a, b) => b.pc - a.pc || a.tie - b.tie);
      const rank = new Map(rk.map((r, n) => [r.cand, n + 1]));
      const rankPC = new Map(rkPC.map((r, n) => [r.cand, n + 1]));
      const truth = T.rows.filter((r) => r.label === 1).map((r) => r.cand);
      if (!truth.length) continue;
      const s = T.seed;
      tally.tasks++; tally.truth += truth.length;
      const multi = truth.length >= 2;
      if (multi) { tally.tasksMulti++; tally.truthMulti += truth.length; }
      const top10 = rk.slice(0, 10).map((r) => r.cand);
      const truthSet = new Set(truth);
      const hits = top10.filter((c) => truthSet.has(c)).length;
      let liftable = 0;
      for (const f of truth) {
        for (const k of KS) { if (rank.get(f) <= k) tally.inTop[k]++; if (rankPC.get(f) <= k) tally.inTopPC[k]++; }
        const tS = linked(s, f, hend), fS = dirOf(paths[s]) === dirOf(paths[f]);
        let tO = false, fO = false;
        for (const g of truth) {
          if (g === f) continue;
          if (!tO && linked(f, g, hend)) tO = true;
          if (!fO && dirOf(paths[g]) === dirOf(paths[f])) fO = true;
        }
        tally.tiedSeed += tS; tally.tiedOther += tO; tally.tiedOtherNotSeed += tO && !tS;
        tally.folderSeed += fS; tally.folderOther += fO; tally.folderOtherNotSeed += fO && !fS;
        tally.anyOtherNotSeed += (tO || fO) && !(tS || fS);
        if (rank.get(f) > 10) {
          tally.outsideTop10Truth++;
          // oracle lift: a right file outside the top 10 tied to a right file inside it
          if (top10.some((g) => truthSet.has(g) && linked(f, g, hend))) { liftable++; tally.liftable++; }
        }
      }
      // what an honest set mechanism sees: files outside the top 10 tied to any top-10 file; share of them that are right
      const nb = new Set();
      for (const g of top10) for (const y of nbOf(g)) nb.add(y);
      for (const r of rk.slice(10)) {
        tally.outside++; if (r.label === 1) tally.outsideTruth++;
        if (nb.has(r.cand)) { tally.nbOutside++; if (r.label === 1) tally.nbOutsideTruth++; }
      }
      const pc = perCommit.get(T.commit) || { p10: [], ub: [] };
      pc.p10.push(hits / 10);
      pc.ub.push(Math.min(liftable, 10 - hits) / 10);
      perCommit.set(T.commit, pc);
    }
  }
  if (row !== scores.length) throw new Error(`${repo}: ${row} table rows, ${scores.length} scores`);
  const commitsP10 = [...perCommit.values()].map((c) => mean(c.p10));
  const commitsUB = [...perCommit.values()].map((c) => mean(c.ub));
  const sh = (x, n) => +(x / n).toFixed(4);
  return {
    commits: perCommit.size, tasks: tally.tasks, truth_files: tally.truth,
    files_per_block_mean: Math.round(mean(tally.files)),
    share_tasks_with_2plus_other_right_files: sh(tally.tasksMulti, tally.tasks),
    a: {
      tied_to_seed: sh(tally.tiedSeed, tally.truth),
      tied_to_other_right_file: sh(tally.tiedOther, tally.truth),
      tied_to_other_right_file_not_seed: sh(tally.tiedOtherNotSeed, tally.truth),
      same_folder_as_seed: sh(tally.folderSeed, tally.truth),
      same_folder_as_other_right_file: sh(tally.folderOther, tally.truth),
      same_folder_as_other_not_seed: sh(tally.folderOtherNotSeed, tally.truth),
      any_tie_to_other_none_to_seed: sh(tally.anyOtherNotSeed, tally.truth),
      right_files_outside_top10: sh(tally.outsideTop10Truth, tally.truth),
      liftable_oracle: sh(tally.liftable, tally.truth),
      b2_p10_reproduced: +mean(commitsP10).toFixed(4),
      p10_gain_upper_bound_oracle: +mean(commitsUB).toFixed(4),
      right_share_outside_top10_all: +(tally.outsideTruth / tally.outside).toFixed(5),
      right_share_outside_top10_tied_to_top10: +(tally.nbOutsideTruth / tally.nbOutside).toFixed(5),
      tied_to_top10_files_per_task: Math.round(tally.nbOutside / tally.tasks),
    },
    b: Object.fromEntries(KS.flatMap((k) => [[`trees_top${k}`, sh(tally.inTop[k], tally.truth)], [`counting_top${k}`, sh(tally.inTopPC[k], tally.truth)]])),
  };
}

// ------------------------------------------------------------------ issue question (U1 tuning queries, A2 rankings)
function issueRepo(repo) {
  const D = `${CR}/U1/cardfmt/${repo}`;
  const rd = (f) => fs.readFileSync(`${D}/${f}`, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
  const qs = rd('queries.jsonl');
  const rank = new Map(rd('rank_a2.jsonl').map((r) => [r.qid, r.scores]));
  const nFiles = rd('files.jsonl').length;
  let truth = 0, listed = 0; const inTop = Object.fromEntries(KS.map((k) => [k, 0])); const lens = [];
  const allIn200 = [];
  for (const q of qs) {
    const sc = rank.get(q.qid); if (!sc) throw new Error('no ranking for ' + q.qid);
    lens.push(sc.length);
    const order = [...sc].sort((a, b) => b[1] - a[1]);
    const pos = new Map(order.map((x, n) => [x[0], n + 1]));
    let all = true;
    for (const p of q.truth) {
      truth++;
      const r = pos.get(p);
      if (r !== undefined) listed++;
      for (const k of KS) if (r !== undefined && r <= k) inTop[k]++;
      if (!(r <= 200)) all = false;
    }
    allIn200.push(all ? 1 : 0);
  }
  const sh = (x, n) => +(x / n).toFixed(4);
  return { queries: qs.length, files: nFiles, truth_files: truth, truth_per_query: +(truth / qs.length).toFixed(1),
    shortlist_mean: Math.round(mean(lens)), in_shortlist: sh(listed, truth),
    ...Object.fromEntries(KS.map((k) => [`trees_top${k}`, sh(inTop[k], truth)])),
    queries_all_right_files_in_top200: +mean(allIn200).toFixed(4) };
}

const out = { made: new Date().toISOString(), data: 'tuning split only', change: {}, issue: {} };
for (const r of REPOS) { const t = Date.now(); out.change[r] = changeRepo(r); console.error(r, 'change', Date.now() - t, 'ms'); }
for (const r of REPOS) out.issue[r] = issueRepo(r);
fs.writeFileSync(path.join(HERE, 'counts.json'), JSON.stringify(out, null, 1));
console.log(JSON.stringify(out, null, 1));
