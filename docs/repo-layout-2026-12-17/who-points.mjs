// For the files that something points at: is it a check or script, the 13 December hand-over, or only a journal record?
// node who-points.mjs <folder with cited.tsv>   (read-only on the repository; writes cited-by-records-only.tsv)
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const dir = process.argv[2];
const files = execFileSync('git', ['-c', 'core.longpaths=true', 'ls-files'], { encoding: 'utf8', maxBuffer: 1 << 30 }).split('\n').filter(Boolean);
const TOK = /[A-Za-z0-9_.\-]+(?:[\\/][A-Za-z0-9_.\-]+)+/g;
const toks = (list) => { const t = new Set(); for (const f of list) { let s; try { s = readFileSync(f, 'utf8'); } catch { continue; }
  for (const m of s.matchAll(TOK)) t.add(m[0].replace(/\\\\?/g, '/').replace(/^\.\//, '').replace(/[.]+$/, '').toLowerCase());
  for (const m of s.matchAll(/(?:'[A-Za-z0-9_.\-]+'\s*,\s*){1,6}'[A-Za-z0-9_.\-]+'/g)) t.add(m[0].split(',').map((x) => x.trim().replace(/'/g, '')).join('/').toLowerCase()); } return t; };
const arch = (p) => p.startsWith('recovered/') || p.startsWith('docs/program/evidence/');
const code = toks(files.filter((p) => !arch(p) && (p.startsWith('.claude/hooks/') || p.startsWith('tools/') || p.startsWith('.github/') || p === '.claude/settings.json' || p === 'CLAUDE.md' || p === 'OWNERS.json'
  || (/\.(mjs|cjs|js|sh|ps1|py|yml|yaml|toml|cmd)$/.test(p) && !/\/(fixtures|jobs|results[^/]*)\//.test(p) && !p.startsWith('docs/program/monitor/round9/tool/')))));
const hand = toks(['handover/research-handover-2026-12-13/make-records.mjs', 'handover/research-handover-2026-12-13/records/INDEX.md']);
const hit = (set, p) => { const seg = p.toLowerCase().split('/'); for (let i = 0; i < seg.length - 1; i++) if (set.has(seg.slice(i).join('/'))) return true; const par = seg.slice(0, -1); for (let i = 0; i < par.length - 1; i++) if (set.has(par.slice(i).join('/'))) return true; return false; };
const LIVE = [/^docs\/program\/monitor\/round9\/(rust|tool|migration|src)\//, /^research-tree\/(tcb|tools|e2e|spec)\//, /^research-tree\/model\//, /^research-tree\/lane\/[^/]+\.mjs$/, /^research-tree\/build\/ctree-tester\//, /^docs\/program\/(hypotheses|learning)\//, /^harness-kit\//, /^tools\//, /^\.claude\//, /^library\//, /^\.github\//, /^migration\//, /^case-studies\//, /^handover\//, /^work\//, /^[^/]+$/];
const agg = {}; const where = {}; const out = [];
for (const l of readFileSync(dir + '/cited.tsv', 'utf8').split('\n').filter(Boolean)) {
  const [w, s, p] = l.split('\t'); if (w === 'none' || LIVE.some((x) => x.test(p))) continue;
  const by = hit(code, p) ? 'a check or script' : hit(hand, p) ? 'the 13 December hand-over' : 'journal records only';
  const a = (agg[by] = agg[by] || { n: 0, s: 0 }); a.n++; a.s += +s;
  if (by === 'journal records only') { out.push(`${s}\t${p}`); const k = p.split('/').slice(0, p.startsWith('docs/program/') || p.startsWith('research-tree/build/') ? 3 : 2).join('/'); const b = (where[k] = where[k] || { n: 0, s: 0 }); b.n++; b.s += +s; }
}
const mb = (x) => (x / 1048576).toFixed(1);
for (const [k, v] of Object.entries(agg)) console.log(String(v.n).padStart(6), mb(v.s).padStart(7) + ' MB  pointed at by', k);
console.log('-- cited by journal records only, by place');
for (const [k, v] of Object.entries(where).sort((a, b) => b[1].n - a[1].n).slice(0, 30)) console.log(String(v.n).padStart(6), mb(v.s).padStart(6), k);
writeFileSync(dir + '/cited-by-records-only.tsv', 'bytes\tpath\n' + out.join('\n') + '\n');
