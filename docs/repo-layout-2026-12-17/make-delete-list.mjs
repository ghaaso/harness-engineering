// Step 1 of the clean-up: the final list of files to delete, checked. Read-only on the repository.
// node make-delete-list.mjs <this folder> <output folder>   writes delete-step1.txt (NUL-separated) and prints the checks
import { readFileSync, writeFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const [dir, out] = process.argv.slice(2);
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', ...a], { encoding: 'utf8', maxBuffer: 1 << 30 });
const tracked = new Set(git('ls-files', '-z').split('\0').filter(Boolean));
const listed = readFileSync(dir + '/stale-output.tsv', 'utf8').split('\n').slice(1).filter(Boolean).map((l) => l.split('\t')[1]);
// held back: the model build's folders have their own gate; they go with the file model's step
const held = listed.filter((p) => /^research-tree\/build\/(model2|model-build)\//.test(p));
const strays = ['BUILD-LOG.txt', 'wasm-build.log', 'L1-GATE-RESULT.md', 'L2-GATE-RESULT.md', 'L3-GATE-RESULT.md', ...[...tracked].filter((p) => p.startsWith('shots/') || p.startsWith('_cut/'))];
const list = [...new Set([...listed.filter((p) => !held.includes(p)), ...strays])].sort();
// checks
const man = new Set();
for (const x of JSON.parse(readFileSync('migration/source-manifest.json', 'utf8'))) man.add(x.path.toLowerCase());
for (const x of JSON.parse(readFileSync('migration/clinic-manifest.json', 'utf8')).files) man.add(x.path.toLowerCase());
const prot = list.filter((p) => { const l = p.toLowerCase(); return l.startsWith('recovered/') || l.startsWith('docs/program/evidence/') || man.has(l); });
const notTracked = list.filter((p) => !tracked.has(p));
const hers = list.filter((p) => p.startsWith('work/') || p === 'tools/run_checks.sh' || p.startsWith('.github/'));
const gated = list.filter((p) => /^docs\/program\/monitor\/round9\/(rust|migration)\//.test(p) || p.startsWith('library/') || p.startsWith('.claude/'));
const dirty = new Set(git('status', '--porcelain', '-z', '-uall').split('\0').filter(Boolean).map((l) => l.slice(3)));
const changed = list.filter((p) => dirty.has(p));
// every other list of the archive under migration/: is any path named there?
const other = new Set(); let scanned = 0;
const walk = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { const p = d + '/' + e.name; if (e.isDirectory()) walk(p); else if (/\.(json|jsonl|tsv|txt|md)$/.test(e.name) && !/(source|clinic)-manifest\.json$/.test(e.name)) { scanned++; for (const m of readFileSync(p, 'utf8').matchAll(/[A-Za-z0-9_.\-]+(?:\/[A-Za-z0-9_.\- ]+)+/g)) other.add(m[0].toLowerCase()); } } };
walk('migration');
const inOther = list.filter((p) => { const s = p.toLowerCase().split('/'); for (let i = 0; i < s.length - 1; i++) if (other.has(s.slice(i).join('/'))) return true; return false; });
console.log(`listed ${listed.length}; held back ${held.length}; root strays ${strays.length}; to delete ${list.length}`);
console.log(`checks: protected ${prot.length}; not tracked ${notTracked.length}; teammate's ${hers.length}; gated folders ${gated.length}; changed in the working folder ${changed.length}; named in ${scanned} other archive lists ${inOther.length}`);
for (const p of [...prot, ...notTracked, ...hers, ...gated, ...changed, ...inOther].slice(0, 12)) console.log('   !', p);
// folders that vanish entirely, and unit, brief or replay names among them (one hook reads those names)
const dirsOf = (set) => { const d = new Set(); for (const p of set) { const s = p.split('/'); for (let i = 1; i < s.length; i++) d.add(s.slice(0, i).join('/')); } return d; };
const gone = new Set(list); const after = dirsOf([...tracked].filter((p) => !gone.has(p))); const before = dirsOf(tracked);
const vanished = [...before].filter((d) => !after.has(d));
const top = vanished.filter((d) => !vanished.includes(d.split('/').slice(0, -1).join('/')));
console.log(`folders that go entirely: ${top.length}`); for (const d of top.slice(0, 40)) console.log('   ', d);
const names = top.filter((d) => /^research-tree\/build\/(units|replays)\/[^/]+$/.test(d));
console.log('unit or replay folders among them:', names.length, names.join(' '));
const bytes = Object.fromEntries(readFileSync(dir + '/cited.tsv', 'utf8').split('\n').filter(Boolean).map((l) => { const [, s, p] = l.split('\t'); return [p, +s]; }));
console.log('size', (list.reduce((a, p) => a + (bytes[p] || 0), 0) / 1048576).toFixed(1), 'MB');
writeFileSync(out + '/delete-step1.txt', list.join('\0') + '\0');
writeFileSync(out + '/held-step1.txt', held.join('\n') + '\n');
