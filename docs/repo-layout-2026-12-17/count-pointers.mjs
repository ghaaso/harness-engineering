// Which tracked files does anything point at? Read-only. Run from the repository root.
// A file counts as "pointed at" when its path, or a tail of it of two or more segments, or its parent folder,
// appears in: the journal, the hand-over index and script, a hook, a tool, a script or a workflow.
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const out = process.argv[2];
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', ...a], { encoding: 'utf8', maxBuffer: 1 << 30 });
const rows = git('ls-tree', '-r', '-l', 'HEAD').split('\n').filter(Boolean).map((l) => {
  const m = /^\d+ blob ([0-9a-f]+)\s+(\d+)\t(.*)$/.exec(l);
  return m ? { h: m[1], s: +m[2], p: m[3].replace(/^"|"$/g, '') } : null;
}).filter(Boolean);

const man = new Set();
for (const x of JSON.parse(readFileSync('migration/source-manifest.json', 'utf8'))) man.add(x.path.toLowerCase());
for (const x of JSON.parse(readFileSync('migration/clinic-manifest.json', 'utf8')).files) man.add(x.path.toLowerCase());
const prot = (p) => { const l = p.toLowerCase(); return l.startsWith('recovered/') || l.startsWith('docs/program/evidence/') || man.has(l); };

// the corpus of things that point
const isCode = (p) => /\.(mjs|cjs|js|sh|ps1|py|yml|yaml|toml|cmd)$/.test(p) && !prot(p) && !/\/(fixtures|jobs|results[^/]*|node_modules)\//.test(p);
const corpusFiles = rows.filter((r) => r.p.startsWith('library/journal/') || r.p.startsWith('.claude/hooks/') || r.p.startsWith('tools/') || r.p.startsWith('.github/')
  || r.p === 'handover/research-handover-2026-12-13/make-records.mjs' || r.p === 'handover/research-handover-2026-12-13/records/INDEX.md'
  || r.p === 'CLAUDE.md' || r.p === 'library/INDEX.md' || r.p === 'OWNERS.json' || r.p === '.claude/settings.json'
  || (isCode(r.p) && r.s < 400000));
const tokens = new Set();
const TOK = /[A-Za-z0-9_.\-]+(?:[\\/][A-Za-z0-9_.\-]+)+/g;
let bytes = 0;
for (const f of corpusFiles) {
  let t; try { t = readFileSync(f.p, 'utf8'); } catch { continue; }
  bytes += t.length;
  for (const m of t.matchAll(TOK)) {
    const k = m[0].replace(/\\\\?/g, '/').replace(/^\.\//, '').replace(/[.]+$/, '').toLowerCase();
    tokens.add(k);
  }
  // path.resolve(repo, 'a', 'b', 'c') forms in hooks: join quoted segments
  for (const m of t.matchAll(/(?:'[A-Za-z0-9_.\-]+'\s*,\s*){1,6}'[A-Za-z0-9_.\-]+'/g)) {
    tokens.add(m[0].split(',').map((s) => s.trim().replace(/'/g, '')).join('/').toLowerCase());
  }
}
const corpusSet = new Set(corpusFiles.map((f) => f.p));
function pointed(p) {
  const l = p.toLowerCase(); const seg = l.split('/');
  for (let i = 0; i < seg.length - 1; i++) if (tokens.has(seg.slice(i).join('/'))) return 'file';
  const par = seg.slice(0, -1);
  for (let i = 0; i < par.length - 1; i++) if (tokens.has(par.slice(i).join('/'))) return 'folder';
  if (par.length >= 2 && tokens.has(par.join('/'))) return 'folder';
  return null;
}
const key = (p) => { const s = p.split('/'); const d = (p.startsWith('docs/program/') || p.startsWith('research-tree/build/')) ? 3 : (s.length > 2 ? 2 : 1); return s.slice(0, Math.min(d, s.length - 1) || 1).join('/'); };
const agg = {}; const list = [];
for (const r of rows) {
  if (prot(r.p)) continue;
  const w = corpusSet.has(r.p) ? 'file' : pointed(r.p);
  const k = key(r.p); const a = (agg[k] = agg[k] || { n: 0, s: 0, file: 0, folder: 0, none: 0, noneS: 0 });
  a.n++; a.s += r.s; if (w) a[w]++; else { a.none++; a.noneS += r.s; }
  list.push(`${w || 'none'}\t${r.s}\t${r.p}`);
}
writeFileSync(out + '/cited.tsv', list.join('\n'));
const mb = (x) => (x / 1048576).toFixed(1);
console.log(`corpus: ${corpusFiles.length} files, ${mb(bytes)} MB of text; ${tokens.size} path tokens`);
let T = { n: 0, none: 0, noneS: 0, s: 0 };
console.log('files   MB   | by-name by-folder | NOTHING points  MB | where');
for (const [k, a] of Object.entries(agg).sort((x, y) => y[1].none - x[1].none)) {
  T.n += a.n; T.none += a.none; T.noneS += a.noneS; T.s += a.s;
  if (a.n >= 20 || a.none >= 10) console.log(String(a.n).padStart(5), mb(a.s).padStart(6), '|', String(a.file).padStart(5), String(a.folder).padStart(6), '|', String(a.none).padStart(6), mb(a.noneS).padStart(6), '|', k);
}
console.log('TOTAL unprotected', T.n, mb(T.s), 'MB; nothing points at', T.none, mb(T.noneS), 'MB');
