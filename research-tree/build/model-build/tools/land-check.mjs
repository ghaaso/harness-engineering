// land-check.mjs <unit>: wait for the lander (<=150 s), then the landing read, the outside-row check, the notes copy.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
const unit = process.argv[2], U = 'C:/model-build/units', REPO = 'C:/model-build/repo';
const git = (...a) => execFileSync('git', ['-C', REPO, ...a], { encoding: 'utf8', maxBuffer: 64 << 20 });
const t0 = Date.now(), nap = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
while (existsSync(`${U}/_ready/${unit}`) && Date.now() - t0 < 150000) nap(3000);
console.log('waited', Math.round((Date.now() - t0) / 1000), 's; ready marker', existsSync(`${U}/_ready/${unit}`) ? 'STILL THERE' : 'gone', new Date().toISOString().slice(11, 19));
const L = `${REPO}/.harness/landings`, last = readdirSync(L).filter((d) => d.includes(`-${unit}-`)).sort().at(-1);
if (last) for (const n of readdirSync(`${L}/${last}`)) { const t = readFileSync(`${L}/${last}/${n}`, 'utf8').trim().split('\n');
  console.log(`${last}/${n}:`, t.filter((s) => /passed|failed|error|exit|landed/i.test(s)).slice(-6).map((s) => s.slice(0, 160)).join(' | ')); }
for (const d of ['_landed', '_ready', '_failed']) console.log(d + ':', readdirSync(`${U}/${d}`).join(' '));
console.log(git('log', '--oneline', '-3', 'mb/land').trim());
const h = git('log', '--format=%H %s', 'mb/land').split('\n').find((l) => l.endsWith(`land: merge mb/u/${unit} into mb/land`)).split(' ')[0];
const changed = git('diff', '--name-only', `${h}^1`, h).trim().split('\n').filter(Boolean);
const files = JSON.parse(readFileSync(`research-tree/build/model-plan/${unit}.json`, 'utf8')).files;
const inRow = (p) => files.some((f) => (f.endsWith('/') ? p.startsWith(f) : p === f));
const outside = changed.filter((p) => !inRow(p));
console.log('merge', h.slice(0, 8), 'changed', changed.length, '; outside the row:', outside.length ? outside.join(', ') : 'none');
const notes = changed.filter((p) => p.endsWith('/NOTES.md') && inRow(p));
if (notes.length) { const txt = git('show', `${h}:${notes[0]}`), dst = `research-tree/build/model-handback/${unit}-NOTES.md`;
  writeFileSync(dst, txt); const ls = txt.trim().split('\n');
  console.log('notes', notes.join(', '), '->', dst, txt.length, 'bytes; last line:', ls.at(-1), '; sections:', ls.filter((s) => /^#+ /.test(s)).map((s) => s.slice(0, 50)).slice(-4).join(' / ')); }
else console.log('notes: none changed in the row by this landing');
