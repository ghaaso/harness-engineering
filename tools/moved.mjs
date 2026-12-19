// tools/moved.mjs: where a path that a record cites is today (2026-12-19, the folder layout).
//   node tools/moved.mjs <old path> [<old path> ...]
// Reads docs/MOVED.tsv (old path, now, how to read it). A row's old path is a file or a folder; a folder's row answers
// for every path below it; the longest matching row wins. Prints one line a path:
//   <new path>                       the file or folder was moved (same bytes)
//   deleted ...: <command>           it was deleted; the command reads it from the tag
//   <the path as given> (not in the list)     it never moved, or the list does not know it: exit 1
// Journal lines are never edited (library/README.md rule 1), so a record keeps the path of its day and this answers it.
import { readFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const norm = (p) => String(p).replace(/\\/g, '/').replace(/^(\.\/)+/, '').replace(/\/+$/, '');

export function readMoved(root = ROOT) {
  let text = ''; try { text = readFileSync(join(root, 'docs', 'MOVED.tsv'), 'utf8'); } catch {}
  const rows = [];
  for (const l of text.split(/\r?\n/).slice(1)) { const [old, now, how] = l.split('\t'); if (old && now) rows.push({ old: norm(old), now, how: how || '' }); }
  return rows.sort((a, b) => b.old.length - a.old.length);
}
// { path, moved, deleted, how } for one path; path is the place today, or the path as given when no row matches.
export function whereIs(p, rows = readMoved()) {
  let q = norm(p);
  const at = q.toLowerCase().indexOf('/harness-engineering/'); if (at >= 0) q = q.slice(at + '/harness-engineering/'.length); // an absolute path of this repository
  for (const r of rows) {
    if (q !== r.old && !q.startsWith(r.old + '/')) continue;
    if (/^deleted\b/.test(r.now)) return { path: q, moved: false, deleted: r.now, how: r.how };
    return { path: r.now + q.slice(r.old.length), moved: true };
  }
  return { path: q, moved: false };
}

if (process.argv[1] && norm(process.argv[1]).endsWith('tools/moved.mjs')) {
  const rows = readMoved(); let miss = 0;
  if (process.argv.length < 3) { console.error('usage: node tools/moved.mjs <old path> [...]'); process.exit(2); }
  for (const a of process.argv.slice(2)) {
    const w = whereIs(a, rows);
    if (w.deleted) console.log(`${w.deleted}: ${w.how}`);
    else if (w.moved) console.log(w.path + (existsSync(join(ROOT, w.path)) ? '' : '   (the list gives this place; nothing is there now)'));
    else { console.log(`${w.path} (not in the list)`); if (!existsSync(join(ROOT, w.path))) miss++; }
  }
  process.exit(miss ? 1 : 0);
}
