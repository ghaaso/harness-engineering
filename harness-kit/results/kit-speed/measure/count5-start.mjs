// Count 5 (D61 baseline, the fresh start): per helper that wrote a file, the time from its first event to its first
// write, the tokens before it (input + cache creation + cache read + output, once per message id, messages up to the one
// that wrote) and the calls before it; by model, by brief length, by kind (the description's "kind:" or the agent type).
import { loadThreads, buildJobs, span, firstWriteT, tok, ctxOf, stats, out } from './lib.mjs';
const T = loadThreads(); buildJobs(T); const rows = [];
for (const h of T) {
  if (!h.agent) continue; const s = span(h); if (!s) continue; const fw = firstWriteT(h);
  const model = (h.meta?.model || h.msgs[0]?.[2] || '').toLowerCase(); const fam = /haiku/.test(model) ? 'haiku' : /sonnet/.test(model) ? 'sonnet' : /opus/.test(model) ? 'opus' : /fable/.test(model) ? 'fable' : 'other';
  const kind = (/^(\w+)\s*:/.exec(h.meta?.description || '') || [])[1]?.toLowerCase() || ('type ' + (h.meta?.agentType || '?'));
  const plen = h.spawn?.[5]?.plen ?? null; const pb = plen === null ? 'unknown' : plen < 1000 ? '<1K chars' : plen < 3000 ? '1-3K' : plen < 6000 ? '3-6K' : '6K+';
  const base = h.msgs[0] ? ctxOf(h.msgs[0]) : null;
  if (fw === null) { rows.push({ fam, kind, pb, wrote: false, base }); continue; }
  const ms = h.msgs.filter(m => m[0] <= fw);
  rows.push({ fam, kind, pb, wrote: true, base, t: Math.round((fw - s[0]) / 1e3), tok: ms.reduce((a, m) => a + tok(m), 0), calls: h.uses.filter(u => u[0] < fw).length });
}
const W = rows.filter(r => r.wrote);
const by = (rs) => ({ n: rs.length, seconds: stats(rs.map(r => r.t)).med, p90s: stats(rs.map(r => r.t)).p90, tokensM: +((stats(rs.map(r => r.tok)).med || 0) / 1e6).toFixed(2), p90M: +((stats(rs.map(r => r.tok)).p90 || 0) / 1e6).toFixed(2), calls: stats(rs.map(r => r.calls)).med });
const group = (k) => Object.fromEntries([...new Set(W.map(r => r[k]))].map(v => [v, W.filter(r => r[k] === v)]).filter(([, rs]) => rs.length >= 10).sort((a, b) => b[1].length - a[1].length).map(([v, rs]) => [v, by(rs)]));
out('count5-start', { summary: { helpers: rows.length, writing: W.length, all: by(W), baseWindowK: stats(rows.filter(r => r.base).map(r => r.base / 1e3)), byModel: group('fam'), byBriefLength: group('pb'), byKind: group('kind') }, rows });
