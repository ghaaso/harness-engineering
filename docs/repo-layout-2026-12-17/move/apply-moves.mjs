// Carries out PLAN.tsv (written by make-move-map.mjs), one operation after another, from the repository root:
//   node docs/repo-layout-2026-12-17/move/apply-moves.mjs [--dry] [--only <old path>]
// A whole folder or a file git tracks is moved with `git mv` (the index follows; a file's uncommitted changes stay
// uncommitted at the new path; files git does not track inside a moved folder go with it). A file or folder git does
// not track is renamed on disk. Before each operation: the old path exists, the new one does not. Every operation done
// is appended to APPLIED.tsv, so a second run goes on where the first stopped, and the list read backwards undoes it.
// At the end the folders left empty under the old places are removed. Stops at the first failure.
import { execFileSync } from 'node:child_process';
import { readFileSync, appendFileSync, existsSync, mkdirSync, renameSync, readdirSync, rmdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const APPLIED = join(HERE, 'APPLIED.tsv');
const dry = process.argv.includes('--dry');
const oi = process.argv.indexOf('--only'), only = oi > 0 ? process.argv[oi + 1] : null;
const ops = readFileSync(join(HERE, 'PLAN.tsv'), 'utf8').split('\n').slice(1).filter(Boolean).map((l) => l.split('\t'));
const done = new Set(existsSync(APPLIED) ? readFileSync(APPLIED, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t')[2]) : []);

let n = 0, skipped = 0;
for (const [what, how, src, dst] of ops) {
  if (only && src !== only) continue;
  if (done.has(src)) { skipped++; continue; }
  if (!existsSync(src)) throw new Error(`gone before its move: ${src}`);
  if (existsSync(dst)) throw new Error(`the new path exists already: ${dst} (from ${src})`);
  if (what === 'dir' && !statSync(src).isDirectory()) throw new Error(`not a folder: ${src}`);
  if (dry) { n++; continue; }
  mkdirSync(dirname(dst), { recursive: true });
  if (how === 'git') execFileSync('git', ['-c', 'core.longpaths=true', 'mv', '--', src, dst], { stdio: ['ignore', 'pipe', 'pipe'] });
  else renameSync(src, dst);
  if (existsSync(src) || !existsSync(dst)) throw new Error(`the move did not take: ${src} -> ${dst}`);
  appendFileSync(APPLIED, [what, how, src, dst].join('\t') + '\n');
  n++;
}

// folders left empty under the old places
const pruned = [];
function prune(dir) {
  if (!existsSync(dir)) return;
  for (const e of readdirSync(dir, { withFileTypes: true })) if (e.isDirectory()) prune(join(dir, e.name));
  if (readdirSync(dir).length === 0) { if (!dry) rmdirSync(dir); pruned.push(dir); }
}
if (!only) {
  const olds = new Set(ops.map((o) => o[2]).map((p) => (p.startsWith('research-tree/build') ? 'research-tree/build' : p.split('/').slice(0, 3).join('/'))).filter((p) => p.includes('/')));
  for (const d of olds) { try { if (statSync(d).isDirectory()) prune(d); } catch {} }
}
console.log(`${dry ? 'would do' : 'done'}: ${n} operations (${skipped} done before), ${pruned.length} empty folders ${dry ? 'would go' : 'removed'}`);
