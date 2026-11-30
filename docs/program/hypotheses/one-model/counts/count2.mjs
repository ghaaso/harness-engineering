// Count 2 (RULES-2026-12-01.md): does "similar past changes" (channel P) add right files to the fusion of count 4?
// P = BM25 between the query text and the messages of earlier commits (ct strictly before the query's, the query's own
// commit excluded); the 20 best commits vote for the files they changed, vote = match score / number of files in the commit.
// Messages: U1's history.jsonl.gz (hash, ct, message cut at 1500 characters, files with status) - the full message up
// to that cut, not the first line only. Tuning queries only. Processor only, no model.
// usage: node count2.mjs    writes count2.json beside this file.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { CR, HERE, REPOS, channelRanks, rrf, creditAt, issueData, channelE, namesRight, rdj } from './count4.mjs';

const K1 = 1.2, B = 0.75, TOPC = 20, K = 64;
const tok = (s) => (s.toLowerCase().match(/[a-z0-9]+/g) || []).filter((t) => t.length >= 2);
const pct = (x, n) => +(100 * x / n).toFixed(1);

function loadHistory(repo) {
  const lines = zlib.gunzipSync(fs.readFileSync(`${CR}/U1/${repo}/history.jsonl.gz`)).toString('utf8').split(String.fromCharCode(10));
  const h = lines.filter((l) => l).map((l) => JSON.parse(l)).sort((a, b) => a.ct - b.ct);
  const post = new Map(); // term -> [doc index, tf] ascending by doc index
  const len = new Array(h.length);
  const cum = new Float64Array(h.length + 1);
  h.forEach((c, i) => {
    const tf = new Map();
    for (const t of tok(c.msg)) tf.set(t, (tf.get(t) || 0) + 1);
    let l = 0; for (const [t, n] of tf) { l += n; if (!post.has(t)) post.set(t, []); post.get(t).push([i, n]); }
    len[i] = l; cum[i + 1] = cum[i] + l;
  });
  return { h, post, len, cum };
}

// P channel for one query: Map path -> vote
function pVotes(H, q, listed) {
  const { h, post, len, cum } = H;
  // eligible = commits with ct < query ct (a prefix, history sorted by ct), minus the query's own commit
  let lo = 0, hi = h.length; while (lo < hi) { const m = (lo + hi) >> 1; if (h[m].ct < q.ct) lo = m + 1; else hi = m; }
  const n = lo;
  const own = h.findIndex((c, i) => i < n && c.h === q.commit);
  const N = n - (own >= 0 ? 1 : 0);
  const avg = (cum[n] - (own >= 0 ? len[own] : 0)) / Math.max(N, 1);
  const terms = [...new Set(tok(q.query))];
  const score = new Map();
  for (const t of terms) {
    const pl = post.get(t); if (!pl) continue;
    let df = 0; const hit = [];
    for (const [i, tf] of pl) { if (i >= n) break; if (i === own) continue; df++; hit.push([i, tf]); }
    if (!df) continue;
    const idf = Math.log(1 + (N - df + 0.5) / (df + 0.5));
    for (const [i, tf] of hit) score.set(i, (score.get(i) || 0) + idf * tf * (K1 + 1) / (tf + K1 * (1 - B + B * len[i] / avg)));
  }
  const best = [...score].sort((a, b) => b[1] - a[1] || b[0] - a[0]).slice(0, TOPC);
  const votes = new Map();
  for (const [i, s] of best) {
    const fl = [...new Set(h[i].files.filter((f) => f[0] !== 'D').map((f) => f[1]))];
    if (!fl.length) continue;
    for (const p of fl) if (listed.has(p)) votes.set(p, (votes.get(p) || 0) + s / fl.length);
  }
  return { votes, eligible: N };
}

function run(repo) {
  const H = loadHistory(repo);
  const { qs, files, bm, co } = issueData(repo);
  const listed = new Set(files);
  const G = { all: { q: 0, truth: 0, without: 0, withP: 0, pAlone: 0, pExtra: 0 }, nonames: { q: 0, truth: 0, without: 0, withP: 0, pAlone: 0, pExtra: 0 } };
  let elig = 0;
  for (const q of qs) {
    const cE = channelE(q, files), cL = channelRanks(bm.get(q.qid)), cH = channelRanks(co.get(q.qid) || []);
    const { votes, eligible } = pVotes(H, q, listed); elig += eligible;
    const cP = channelRanks([...votes]);
    const fo = rrf([cE, cL, cH]), fw = rrf([cE, cL, cH, cP]), po = rrf([cP]);
    let a = 0, b = 0, c = 0, ex = 0;
    for (const f of q.truth) {
      a += creditAt(fo, [f], [K])[K]; b += creditAt(fw, [f], [K])[K];
      const inP = creditAt(po, [f], [K])[K]; c += inP;
      ex += inP * (1 - creditAt(fo, [f], [K])[K]);
    }
    const gs = ['all']; if (!namesRight(q)) gs.push('nonames');
    for (const g of gs) { const o = G[g]; o.q++; o.truth += q.truth.length; o.without += a; o.withP += b; o.pAlone += c; o.pExtra += ex; }
  }
  const fmt = (o) => ({ queries: o.q, right_files: o.truth, top64_without_P: pct(o.without, o.truth), top64_with_P: pct(o.withP, o.truth),
    gain_points: +(pct(o.withP, o.truth) - pct(o.without, o.truth)).toFixed(1), P_alone_top64: pct(o.pAlone, o.truth),
    right_files_only_P_holds_in_top64: +o.pExtra.toFixed(1), share_of_right_files: pct(o.pExtra, o.truth) });
  return { eligible_commits_per_query_mean: Math.round(elig / qs.length), all_queries: fmt(G.all), queries_naming_no_right_file: fmt(G.nonames) };
}

const out = { made: new Date().toISOString(), data: 'tuning split only', k: K, bm25: { k1: K1, b: B }, top_commits: TOPC, repos: {} };
for (const r of REPOS) { const t = Date.now(); out.repos[r] = run(r); console.error(r, Date.now() - t, 'ms'); }
fs.writeFileSync(path.join(HERE, 'count2.json'), JSON.stringify(out, null, 1));
console.log(JSON.stringify(out, null, 1));
