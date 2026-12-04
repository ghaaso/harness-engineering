// tools/doc-catalogue.mjs: the catalogue of work documents that `bash library/lookup.sh` searches after the records
// (audit L06, 2026-12-04). Generated, read-only on the repository, never committed: it is a cache.
//
//   node tools/doc-catalogue.mjs [--out <file>] [--quiet]
//
// Writes one tab-separated line per markdown document, to `.harness/library-catalogue.tsv` unless --out says otherwise:
//   path <TAB> date <TAB> role <TAB> heading <TAB> words
//   path     repository-relative, forward slashes
//   date     the day of the last git commit that changed the file; the file's modified day when it is changed
//            in the working tree, untracked, or has no commit
//   role     "state" for a stream's state file (NAME-STATE.md, STATE.md), "entry" for START-HERE, *-CURRENT, README, "" else
//   heading  the first "# " heading of the file (a title), else its first line
//   words    the path with its separators turned to spaces (so "context tree" finds CONTEXT-TREE-STATE.md), then the
//            first lines of the body, cut at 240 characters: the stream's own words
// A line starting with "#" is a comment (the first line says when and how many).
//
// Included: every markdown file git knows (tracked, or untracked and not ignored). Left out: `recovered/` (the archived
// source snapshot), `.claude/skills/` and `.claude/agents/` (the archived FixFlow material, r57-0036), `case-studies/`
// (code and notes of other projects), `.harness/` (local run state), `node_modules/`.
// What it cannot see: a document that is not markdown; the meaning of a document (a heading and a few opening lines
// stand for it); a file that git ignores.
import { readFileSync, openSync, readSync, closeSync, statSync, writeFileSync, renameSync, unlinkSync, mkdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const quiet = argv.includes('--quiet');
const top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8', cwd: dirname(fileURLToPath(import.meta.url)) }).trim();
const out = opt('--out', join(top, '.harness', 'library-catalogue.tsv'));
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-c', 'core.quotepath=false', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });

const SKIP = [/^recovered\//, /^\.claude\/skills\//, /^\.claude\/agents\//, /^case-studies\//, /^\.harness\//, /(^|\/)node_modules\//];
const listZ = (s) => s.split('\0').filter(Boolean);

// The files, and the ones whose date must come from the working tree.
const tracked = listZ(git('ls-files', '-z', '--', '*.md'));
const untracked = new Set(listZ(git('ls-files', '-z', '--others', '--exclude-standard', '--', '*.md')));
const modified = new Set(listZ(git('ls-files', '-z', '-m', '--', '*.md')));
const files = [...new Set([...tracked, ...untracked])].filter((p) => !SKIP.some((r) => r.test(p))).sort();

// The last commit date per path: one pass over the history, newest commit first.
const last = new Map();
let cur = '';
for (const l of git('log', '--no-renames', '--name-only', '--format=@%ad', '--date=short', '--', '*.md').split('\n')) {
  if (!l) continue;
  if (l[0] === '@') { cur = l.slice(1); continue; }
  if (!last.has(l)) last.set(l, cur);
}
const day = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

const clean = (s) => s.replace(/[\t\r\n]+/g, ' ').replace(/\s+/g, ' ').trim();
const plain = (s) => clean(s.replace(/^#+\s*/, '').replace(/[`*_>|]/g, ' ').replace(/\[([^\]]*)\]\([^)]*\)/g, '$1'));

function head(path) {
  const fd = openSync(path, 'r');
  try {
    const buf = Buffer.alloc(6144);
    const n = readSync(fd, buf, 0, buf.length, 0);
    return buf.toString('utf8', 0, n).replace(/^﻿/, '');
  } finally { closeSync(fd); }
}

function describe(text) {
  const lines = text.split('\n').slice(0, 80);
  let fence = false, heading = '', first = '';
  const body = [];
  for (const raw of lines) {
    const l = raw.trim();
    if (/^(```|~~~)/.test(l)) { fence = !fence; continue; }
    if (fence || !l) continue;
    if (/^---+$/.test(l) || /^\|?[\s:|-]+\|?$/.test(l)) continue;       // front-matter fences, table rules
    if (!first) first = l;
    if (!heading && /^#\s/.test(l)) { heading = plain(l); continue; }
    if (/^#{1,6}\s/.test(l)) continue;                                      // later headings carry little
    body.push(plain(l));
  }
  if (!heading) heading = plain(first).slice(0, 140);
  return { heading: heading.slice(0, 140), summary: body.join(' ').slice(0, 240) };
}

const rows = [];
for (const p of files) {
  let st;
  try { st = statSync(join(top, p)); } catch { continue; }                  // tracked, deleted in the working tree
  if (!st.isFile()) continue;
  let date = last.get(p);
  if (!date || modified.has(p) || untracked.has(p)) date = day(st.mtime);
  let h = { heading: '', summary: '' };
  try { h = describe(head(join(top, p))); } catch { /* unreadable: path words only */ }
  const base = p.slice(p.lastIndexOf('/') + 1);
  const role = /(^|-)STATE\.md$/i.test(base) ? 'state' : /^(START-HERE|README)\.md$|-CURRENT\.md$/i.test(base) ? 'entry' : '';
  const pathWords = p.replace(/\.md$/i, '').replace(/[-_./]+/g, ' ');
  rows.push([p, date, role, h.heading, clean(`${pathWords} ${h.summary}`)].map(clean).join('\t'));
}

mkdirSync(dirname(out), { recursive: true });
const tmp = `${out}.${process.pid}.tmp`;
writeFileSync(tmp, `# document catalogue: ${rows.length} markdown documents, built ${new Date().toISOString()} by tools/doc-catalogue.mjs; path, date, role, heading, words\n${rows.join('\n')}\n`);
try { renameSync(tmp, out); } catch (e) {
  try { unlinkSync(tmp); } catch { /* gone already */ }
  if (!existsSync(out)) throw e;                                            // else another build holds it: its copy is as good
}
if (!quiet) console.log(`${rows.length} documents -> ${out}`);
