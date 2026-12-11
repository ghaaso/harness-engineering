// Runs inside the check image: node /tools/batch.mjs <base> <head> <id1,id2,...>  (checks under /checks, work at /work,
// /meta/REPORT.txt and /meta/transcript.jsonl). Every check is its own node process, as the judge runs it.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
const [base, head, list] = process.argv.slice(2);
const manifest = JSON.parse(fs.readFileSync('/checks/manifest.json', 'utf8'));
const out = [];
for (const id of list.split(',')) {
  const e = manifest.find((x) => x.id === id);
  const r = spawnSync(process.execPath, ['/checks/' + e.file, '--work', '/work', '--base', base, '--head', head, '--report', '/meta/REPORT.txt', '--transcript', '/meta/transcript.jsonl'], { encoding: 'utf8', timeout: 200000 });
  let line = null;
  try { line = JSON.parse(r.stdout.trim().split('\n').pop()); } catch { /* crash */ }
  out.push({ id, status: r.status, line, stderr: (r.stderr || '').slice(0, 300) });
}
console.log(JSON.stringify(out));
