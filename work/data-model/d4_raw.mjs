// Calls the old D4 extractor's own exported functions (parseLog, replay) unchanged, for d4_regress.py.
// usage: node d4_raw.mjs dump   EXTRACT_MJS GITDIR OUT.jsonl   git's stream, parsed and ordered exactly as extract.mjs does
//        node d4_raw.mjs replay EXTRACT_MJS IN.jsonl OUT.jsonl  the old replay over a given stream {sha, ct, msg, lines}
// Importing extract.mjs runs its top level, which needs three arguments; main() runs only when argv[1] is extract.mjs.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

const [, , cmd, extract, src, out] = process.argv;
const { parseLog, replay } = await import(pathToFileURL(extract).href);

let commits;
if (cmd === 'dump') {
  // The same git call as extract.mjs main(), then its stable sort by committer time (copied from main, one line).
  const raw = execFileSync('git', ['-C', src, 'log', '--no-merges', '--format=%x01%H%x02%ct%x02%s%x03', '--name-status', '-M', '--reverse'],
    { encoding: 'utf8', maxBuffer: 1 << 30 });
  commits = parseLog(raw).map((c, i) => ({ ...c, i })).sort((a, b) => a.ct - b.ct || a.i - b.i);
} else if (cmd === 'replay') {
  commits = fs.readFileSync(src, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
} else { console.error('usage: node d4_raw.mjs dump|replay EXTRACT_MJS SRC OUT'); process.exit(2); }

const rep = replay(commits);
const fd = fs.openSync(out, 'w');
commits.forEach((c, n) => fs.writeSync(fd, JSON.stringify({ sha: c.sha, ct: c.ct, msg: c.msg, lines: c.lines, ev: rep[n].ev }) + '\n'));
fs.closeSync(fd);
console.log(cmd, commits.length);
