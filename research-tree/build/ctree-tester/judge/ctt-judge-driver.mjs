// The judge's driver inside the container (node:24-bookworm-slim, --network none). It runs every check of the plan
// one after another, each as its own node process, with the interface of INTERFACES.md, and prints one marked line
// with what each process returned. It decides nothing: the host reads exit codes and result lines.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const plan = JSON.parse(readFileSync('/judge/in/plan.json', 'utf8'));
const cap = (s) => (s.length > 20000 ? `...[${s.length - 20000} chars cut]...` + s.slice(-20000) : s);
const out = [];
for (const c of plan.checks) {
  const cwd = mkdtempSync(join(tmpdir(), 'cwd-'));
  const t0 = Date.now();
  const r = spawnSync(
    'node',
    [c.file, '--work', '/judge/work', '--base', plan.base, '--head', plan.head, '--report', '/judge/in/report.txt', '--transcript', '/judge/in/transcript.jsonl'],
    { cwd, encoding: 'utf8', timeout: plan.timeout_ms, killSignal: 'SIGKILL', maxBuffer: 64 * 1024 * 1024, env: { ...process.env, HOME: cwd } },
  );
  out.push({
    id: c.id,
    exit: r.status,
    signal: r.signal,
    error: r.error ? String(r.error.code || r.error.message) : null,
    stdout: cap(r.stdout || ''),
    stderr: cap(r.stderr || ''),
    ms: Date.now() - t0,
  });
}
process.stdout.write('\n@@CTT-JUDGE-RESULT@@' + JSON.stringify(out) + '\n');
