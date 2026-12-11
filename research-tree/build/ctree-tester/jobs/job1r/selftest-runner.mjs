// Runs inside the container: every state under /s, every check of the step, prints one JSON line each.
import { readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

const root = process.argv[2];
const manifest = JSON.parse(readFileSync('/checks/manifest.json', 'utf8'));
const only = process.argv[3] ? process.argv[3].split(',') : null;
for (const step of readdirSync(root).sort()) {
  if (only && !only.includes(step)) continue;
  for (const variant of readdirSync(join(root, step)).sort()) {
    const dir = join(root, step, variant);
    const meta = JSON.parse(readFileSync(join(dir, 'meta.json'), 'utf8'));
    for (const c of manifest.filter((m) => m.step === step)) {
      const r = spawnSync('node', [`/${c.file}`, '--work', join(dir, 'work'), '--base', meta.base, '--head', meta.head, '--report', join(dir, 'report.txt'), '--transcript', join(dir, 'transcript.jsonl')], { encoding: 'utf8', timeout: 200000 });
      let detail = '';
      try {
        detail = JSON.parse(r.stdout.trim().split('\n').pop()).detail;
      } catch {
        detail = `no result line; stderr: ${String(r.stderr).slice(0, 300)}`;
      }
      console.log(JSON.stringify({ check: c.id, detail, exit: r.status, step, variant }));
    }
  }
}
