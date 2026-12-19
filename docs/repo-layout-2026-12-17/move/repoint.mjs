// Rewrites, in the files named, every mention of a path the folder layout moved to its new path (docs/MOVED.tsv, read
// through tools/moved.mjs). For documents that are read as the current word (entry documents, the board, the kit's
// guides); records of a finished round keep the paths of their day and are answered by tools/moved.mjs.
//   node docs/repo-layout-2026-12-17/move/repoint.mjs [--write] <file> [...]
// A mention that names an old folder in general, with no row of its own, follows these: research-tree/build/units ->
// rounds/units, research-tree/build/briefs -> rounds/briefs, research-tree/build -> rounds (the round in flight);
// docs/program/hypotheses -> "<part>/design" is not guessed: it is listed as unresolved for a hand's edit.
// Prints, for each file, how many mentions were rewritten and every one left unresolved.
import { readFileSync, writeFileSync } from 'node:fs';
import { readMoved, whereIs } from '../../../tools/moved.mjs';

const write = process.argv.includes('--write');
const files = process.argv.slice(2).filter((a) => a !== '--write');
const rows = readMoved();
const OLD = /(?<![A-Za-z0-9_.\\/-])(?:research-tree[\\/]build|docs[\\/]program[\\/](?:monitor|hypotheses|learning|session-tool-[a-z0-9-]+|agent-session-map|harness-kit-2026-11-25|library-coverage-2026-12-04|repo-organisation-2026-11-25|pipeline-diagram|work-split|issues|review-comparison-2026-12-08|[A-Za-z0-9._-]+\.(?:md|html|pdf))|harness-kit-final)(?:[\\/][A-Za-z0-9._\\/*-]*)?/g;
const GENERAL = [['research-tree/build/units', 'rounds/units'], ['research-tree/build/briefs', 'rounds/briefs'], ['research-tree/build', 'rounds']];

for (const f of files) {
  const text = readFileSync(f, 'utf8'); let n = 0; const left = [];
  const out = text.replace(OLD, (m) => {
    const tail = /[.\\/]+$/.exec(m), core = tail ? m.slice(0, -tail[0].length) : m, back = /\\/.test(core) && !/\//.test(core);
    const w = whereIs(core, rows);
    let to = w.moved ? w.path : null;
    if (!to && !w.deleted) { const q = core.replace(/\\/g, '/'); for (const [a, b] of GENERAL) if (q === a || q.startsWith(a + '/')) { to = b + q.slice(a.length); break; } }
    if (!to) { if (!w.deleted && !/^docs[\\/]program[\\/][A-Za-z0-9._-]+\.(md|html|pdf)$/.test(core)) left.push(m); return m; }
    n++; return (back ? to.replace(/\//g, '\\') : to) + (tail ? tail[0] : '');
  });
  console.log(`${f}: ${n} rewritten${left.length ? `, ${left.length} left: ${[...new Set(left)].join('  ')}` : ''}`);
  if (write && out !== text) writeFileSync(f, out);
}
