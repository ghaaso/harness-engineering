// Finer check of step 1 (read-only): for every file deleted in step 1, is there program code in the same area of the
// tag's tree that names the file's own name or its folder's name? count-pointers.mjs only saw paths of two or more
// segments, so a file read as path.join(here, 'out', name) or by listing a folder was not seen.
// node recheck-step1.mjs
import { execFileSync, spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
const TAG = 'archive/before-tidy-2026-12-17';
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', ...a], { encoding: 'utf8', maxBuffer: 1 << 30 });
const tree = new Map(git('ls-tree', '-r', TAG).split('\n').filter(Boolean).map((l) => { const m = /^\d+ blob ([0-9a-f]+)\t(.*)$/.exec(l); return m ? [m[2].replace(/^"|"$/g, ''), m[1]] : null; }).filter(Boolean));
const deleted = readFileSync('docs/MOVED.tsv', 'utf8').split('\n').filter((l) => l.includes('clean-up step 1')).map((l) => l.split('\t')[0]);
const CODE = /\.(mjs|cjs|js|ts|py|sh|ps1|rs|cmd|bat|toml|yml|yaml)$/;
const areaOf = (p) => { const s = p.split('/'); const n = (p.startsWith('research-tree/build/') || p.startsWith('docs/program/')) ? 4 : 3; return s.slice(0, Math.min(n, s.length - 1)).join('/'); };
const codeBy = {};
for (const p of tree.keys()) if (CODE.test(p) && !p.startsWith('recovered/') && !p.startsWith('docs/program/evidence/')) (codeBy[areaOf(p)] = codeBy[areaOf(p)] || []).push(p);
const areas = {}; for (const f of deleted) { if (!f.includes('/')) continue; (areas[areaOf(f)] = areas[areaOf(f)] || []).push(f); }
const text = (paths) => { const r = spawnSync('git', ['cat-file', '--batch'], { input: paths.map((p) => tree.get(p)).join('\n') + '\n', maxBuffer: 1 << 30 }); return r.stdout.toString('latin1'); };
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
let total = 0, noCode = 0; const out = [];
for (const [a, files] of Object.entries(areas).sort((x, y) => y[1].length - x[1].length)) {
  total += files.length;
  const code = (codeBy[a] || []);
  if (!code.length) { noCode += files.length; continue; }
  const t = text(code);
  let byName = 0, byFolder = 0; const sample = new Set(); const folders = new Set();
  for (const f of files) {
    const s = f.split('/'); const base = s[s.length - 1]; const par = s[s.length - 2];
    if (t.includes(base)) { byName++; sample.add(base); }
    else if (par && s.length - 1 > a.split('/').length && new RegExp(`['"\`/\\\\]${esc(par)}['"\`/\\\\]`).test(t)) { byFolder++; folders.add(par); }
  }
  out.push({ a, n: files.length, code: code.length, byName, byFolder, sample: [...sample].slice(0, 4), folders: [...folders].slice(0, 6) });
}
console.log(`deleted in step 1: ${deleted.length}; inside folders: ${total}; in areas with no program code at all: ${noCode}`);
console.log('areas with code:  deleted  code-files  named-by-file  named-by-folder  area');
for (const o of out) console.log(String(o.n).padStart(8), String(o.code).padStart(10), String(o.byName).padStart(13), String(o.byFolder).padStart(15), ' ', o.a, o.sample.length ? ' files: ' + o.sample.join(', ') : '', o.folders.length ? ' folders: ' + o.folders.join(', ') : '');
