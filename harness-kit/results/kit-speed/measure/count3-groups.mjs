// Count 3 (D62, a hard task's groups): jobs that wrote 5 or more files (all threads); the written files grouped by their
// static imports read from the files on disk now (JS/TS relative imports, Python, Rust mod/use, Java/Kotlin imports),
// edges only between written files; groups = connected components. Width P from the job's own W, F, p, c (check-speed).
// Limits: a file changed or gone since the job is read as it is now or counted unreadable; Rust/Python/Java names are
// matched by path suffix (can over-join); same-package references with no import (Java/Kotlin/Go) are not seen.
import fs from 'node:fs'; import path from 'node:path';
import { loadThreads, buildJobs, writes, SIZE, CLASSES, jobActive, frontOf, firstWriteT, resMap, lineOf, stats, out } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T);
const CODE = /\.(m?js|cjs|tsx?|jsx|py|rs|java|kt)$/;
const JS_RE = /(?:import|export)\s[^'"`;]*?from\s*['"]([^'"]+)['"]|import\s*\(\s*['"]([^'"]+)['"]\s*\)|require\(\s*['"]([^'"]+)['"]\s*\)|^\s*import\s+['"]([^'"]+)['"]/gm;
function deps(f, src, set) {
  const o = new Set(); const dir = path.posix.dirname(f); const ext = path.posix.extname(f);
  const suf = (s) => { for (const g of set) if (g !== f && g.endsWith('/' + s)) o.add(g); };
  if (/\.(m?js|cjs|tsx?|jsx)$/.test(ext)) { for (const m of src.matchAll(JS_RE)) { const s = (m[1] || m[2] || m[3] || m[4] || '').toLowerCase(); if (!s.startsWith('.')) continue; const b = path.posix.normalize(dir + '/' + s); for (const e of ['', '.js', '.mjs', '.cjs', '.ts', '.tsx', '.jsx', '/index.js', '/index.ts', '/index.tsx', '/index.mjs']) if (set.has(b + e) && b + e !== f) o.add(b + e); } }
  else if (ext === '.py') { for (const m of src.matchAll(/^\s*(?:from\s+(\.*[\w.]*)\s+import\s+\(?([\w*, ]+)|import\s+([\w.]+))/gm)) { const mod = (m[1] ?? m[3] ?? '').toLowerCase(); const names = (m[2] || '').split(',').map(x => x.trim().toLowerCase()).filter(x => x && x !== '*');
    if (mod.startsWith('.')) { const dots = mod.match(/^\.+/)[0].length; let b = dir; for (let k = 1; k < dots; k++) b = path.posix.dirname(b); const rest = mod.slice(dots).replace(/\./g, '/'); const base = rest ? b + '/' + rest : b; for (const c of [base + '.py', base + '/__init__.py', ...names.map(n => base + '/' + n + '.py')]) if (set.has(c) && c !== f) o.add(c); }
    else if (mod) { const p = mod.replace(/\./g, '/'); suf(p + '.py'); suf(p + '/__init__.py'); for (const n of names) suf(p + '/' + n + '.py'); } } }
  else if (ext === '.rs') { for (const m of src.matchAll(/^\s*(?:pub(?:\([\w]+\))?\s+)?mod\s+(\w+)\s*;/gm)) { const n = m[1].toLowerCase(); for (const c of [dir + '/' + n + '.rs', dir + '/' + n + '/mod.rs', dir + '/' + path.posix.basename(f, '.rs') + '/' + n + '.rs']) if (set.has(c)) o.add(c); }
    for (const m of src.matchAll(/\buse\s+(?:crate|super|self)::([\w:]+)/g)) { const ps = m[1].toLowerCase().split('::').filter(Boolean); for (let k = ps.length; k >= 1; k--) { const p = ps.slice(0, k).join('/'); suf(p + '.rs'); suf(p + '/mod.rs'); } } }
  else if (ext === '.java' || ext === '.kt') { for (const m of src.matchAll(/^\s*import\s+([\w.]+)/gm)) { const p = m[1].toLowerCase().replace(/\./g, '/'); suf(p + '.java'); suf(p + '.kt'); } }
  return o;
}
function groups(files) { const par = new Map(files.map(f => [f, f])); const find = (x) => { while (par.get(x) !== x) { par.set(x, par.get(par.get(x))); x = par.get(x); } return x; }; let unread = 0; const set = new Set(files);
  for (const f of files) { if (!CODE.test(f)) continue; let src; try { src = fs.readFileSync(f, 'utf8'); } catch { unread++; continue; } for (const g of deps(f, src, set)) par.set(find(f), find(g)); }
  return { n: new Set(files.map(find)).size, unread };
}
const rows = [];
for (const j of J) {
  const threads = [j.main, ...j.helpers]; const files = [...new Set(threads.flatMap(th => writes(th, j.t0, j.t1)))]; if (files.length < 5) continue;
  const W = jobActive(j); const fw = firstWriteT(j.main, j.t0, j.t1); const F = frontOf(j, fw);
  let c = 0; const rm = resMap(j.main); for (const u of j.main.uses) if (u[3] === 'test' && u[0] >= j.t0 && u[0] < j.t1) { const r = rm.get(u[1]); if (r) c += Math.min(1800, (r[0] - u[0]) / 1e3); }
  const L = lineOf(W, F, files.length, c); const code = files.filter(f => CODE.test(f)); const ga = groups(files); const gc = code.length ? groups(code) : { n: 0, unread: 0 };
  rows.push({ proj: j.proj, sess: j.sess.slice(0, 8), cls: SIZE(W), files: files.length, codeFiles: code.length, groupsAll: ga.n, groupsCode: gc.n, unread: gc.unread, P: L.P });
}
const by = (rs) => { const cj = rs.filter(r => r.codeFiles >= 5); return { jobs: rs.length, groupsAll: stats(rs.map(r => r.groupsAll)), P: stats(rs.map(r => r.P)), shareJobsGroupsAtLeastP: +(rs.filter(r => r.groupsAll >= r.P).length / Math.max(1, rs.length)).toFixed(3),
  codeJobs: cj.length, codeFiles: stats(cj.map(r => r.codeFiles)), groupsCode: stats(cj.map(r => r.groupsCode)), groupsPerCodeFile: stats(cj.map(r => r.groupsCode / r.codeFiles)), shareCodeJobsGroupsAtLeastP: +(cj.filter(r => r.groupsCode >= r.P).length / Math.max(1, cj.length)).toFixed(3), unreadCodeFiles: cj.reduce((a, r) => a + r.unread, 0) + ' of ' + cj.reduce((a, r) => a + r.codeFiles, 0),
  allReadable: (() => { const rd = cj.filter(r => r.unread === 0); return { codeJobs: rd.length, codeFiles: stats(rd.map(r => r.codeFiles)), groupsCode: stats(rd.map(r => r.groupsCode)), P: stats(rd.map(r => r.P)), shareGroupsAtLeastP: +(rd.filter(r => r.groupsCode >= r.P).length / Math.max(1, rd.length)).toFixed(3), shareOneGroup: +(rd.filter(r => r.groupsCode === 1).length / Math.max(1, rd.length)).toFixed(3) }; })() }; };
out('count3-groups', { summary: { all: by(rows), ...Object.fromEntries(CLASSES.map(c => [c, by(rows.filter(r => r.cls === c))])) }, rows });
