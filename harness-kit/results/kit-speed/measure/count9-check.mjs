// Count 9 (the check, c): test commands per project folder, a single test (names a test file or a filter) against a full
// run, and their times (result or completion notice minus start). The split is by the command text only (said so).
import { loadThreads, stats, out, notifMap, resMap } from './lib.mjs';
const T = loadThreads(); const NM = notifMap(T); const rows = [];
const SINGLE = /(\.test\.(m?js|ts|tsx|jsx)|_test\.(py|go|rs)|\btest_\w+\.py|\.spec\.\w+|--test-name-pattern|--grep\b|\s-t\s|\s-k\s|::\w|--filter\b|--testNamePattern|--only\b|\bselftest\.mjs)/;
for (const th of T) { const rm = resMap(th); for (const u of th.uses) { if (u[3] !== 'test') continue; const r = rm.get(u[1]); if (!r) continue; const n = NM.get(u[1]); const end = n ? n[0] : (u[5]?.bg ? null : r[0]); if (!end) continue;
  rows.push({ proj: th.proj.replace(/^C--(Users-User-)?/, '').slice(0, 60), kind: SINGLE.test(u[5]?.cmd || '') ? 'single' : 'full', s: (end - u[0]) / 1e3 }); } }
const projs = [...new Set(rows.map(r => r.proj))].map(p => [p, rows.filter(r => r.proj === p)]).filter(([, rs]) => rs.length >= 5).sort((a, b) => b[1].length - a[1].length);
const by = (rs) => ({ single: stats(rs.filter(r => r.kind === 'single').map(r => r.s)), full: stats(rs.filter(r => r.kind === 'full').map(r => r.s)) });
out('count9-check', { summary: { all: by(rows), byProject: Object.fromEntries(projs.map(([p, rs]) => [p, by(rs)])) } });
