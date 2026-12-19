// Prints, for a folder, how many tracked files below each child rule 1 protects (recovered/, docs/program/evidence/,
// the two manifests in migration/), and how many it does not. Usage: node protected.mjs <folder> [depth]
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
const git = (...a) => execFileSync('git', a, { encoding: 'utf8', maxBuffer: 1 << 28 });
export const archived = new Set();
for (const [f, pick] of [['source-manifest.json', (m) => m], ['clinic-manifest.json', (m) => m.files || []]])
  for (const x of pick(JSON.parse(readFileSync('migration/' + f, 'utf8')))) archived.add(String(x.path).toLowerCase());
export const isArchived = (p) => { const l = p.toLowerCase(); return l.startsWith('recovered/') || l.startsWith('docs/program/evidence/') || archived.has(l); };
if (process.argv[1].endsWith('protected.mjs')) {
  const dir = (process.argv[2] || '').replace(/\/+$/, ''), depth = dir ? dir.split('/').length : 0;
  const c = new Map();
  for (const p of git('ls-files', '-z', '--', dir || '.').split('\0').filter(Boolean)) {
    const seg = p.split('/'); const k = seg.length === depth + 1 ? '(loose) ' + seg[depth] : seg[depth] + '/';
    const e = c.get(k) || [0, 0]; e[isArchived(p) ? 0 : 1]++; c.set(k, e);
  }
  for (const [k, [a, b]] of [...c].sort()) console.log(`${String(a).padStart(5)} protected ${String(b).padStart(5)} free  ${k}`);
}
