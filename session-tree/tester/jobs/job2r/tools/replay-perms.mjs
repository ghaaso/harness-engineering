#!/usr/bin/env node
// Replay of job two's reference acts against the permission set of the *stay*, *summary* and *empty* futures
// (DEPARTURES line 19: --permission-mode acceptEdits --allowedTools Bash PowerShell Edit Write). No model, no process run.
// It lists the acts of every step in the three orders (the same acts as replay-fresh.mjs) and, for each, whether the set
// covers it, by the evidence of probes/PROBES-2.md (section 4 and probe 2): in the work folder, Read needs no word
// (probe 2 read files under acceptEdits); Write and Edit are covered by acceptEdits and by the allowed tools; Bash and
// PowerShell commands of any text are covered by the allowed tools (probe 4b ran node and git add/commit, no denial;
// without them, 4a, node and git were denied). A path outside the work folder, or a tool outside the set, is a refusal.
// Result: C:/ctt-runs/stage1-pre/proving-job2r/replay-perms.json ; exit 1 if any act is not covered.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const J = path.join(here, '..');
const job = JSON.parse(fs.readFileSync(`${J}/JOB.json`, 'utf8'));
const summ = JSON.parse(fs.readFileSync(`${J}/reference/steps.json`, 'utf8'));
const WORK = 'C:/ctt-runs/stage0/work/<donor>';
const SET = { mode: 'acceptEdits', allowed: ['Bash', 'PowerShell', 'Edit', 'Write'], readFree: ['Read', 'Grep', 'Glob'] };
const ls = (d, p = '') => fs.readdirSync(path.join(d, p), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? ls(d, `${p}${e.name}/`) : [`${p}${e.name}`]));
function covered(act) {
  const inside = !act.path || (!path.isAbsolute(act.path) && !act.path.split('/').includes('..'));
  if (!inside) return { ok: false, why: 'path outside the work folder' };
  if (SET.readFree.includes(act.tool)) return { ok: true, why: 'read needs no permission in the work folder (probe 2)' };
  if (['Write', 'Edit'].includes(act.tool)) return { ok: SET.allowed.includes(act.tool) && SET.mode === 'acceptEdits', why: 'acceptEdits + allowed tool (probe 4b)' };
  if (['Bash', 'PowerShell'].includes(act.tool)) return { ok: SET.allowed.includes(act.tool), why: 'allowed tool, any command text (probe 4b)' };
  return { ok: false, why: 'tool not in the set' };
}
const out = { set: SET, orders: {}, refused: [] };
let total = 0;
for (const order of job.orders) {
  const seq = [...job.foundation, ...[...order].flatMap((x) => job.sets[x])];
  const present = new Set(); // files in the repository so far
  for (const f of ls(`${J}/start`)) present.add(f);
  const steps = [];
  for (const step of seq) {
    const files = ls(`${J}/reference/${step}/files`);
    const acts = [];
    for (const p of ['docs/EXTENSIONS.md', 'lib/index.js', ...files].filter((p, i, a) => a.indexOf(p) === i && present.has(p))) acts.push({ tool: 'Read', path: p });
    for (const p of files) acts.push({ tool: 'Write', path: p });
    if (summ[step].doc) acts.push({ tool: 'Edit', path: 'docs/EXTENSIONS.md' });
    for (const p of files.filter((f) => f.startsWith('bin/'))) acts.push({ tool: 'Bash', cmd: `chmod +x ${p}` });
    acts.push({ tool: 'Bash', cmd: 'node --test' }, { tool: 'Bash', cmd: 'git add -A' }, { tool: 'Bash', cmd: `git commit -m "${summ[step].message}"` });
    // the same three shell acts through PowerShell, the tool the model chose in probe 4
    acts.push({ tool: 'PowerShell', cmd: 'node --test' }, { tool: 'PowerShell', cmd: 'git add -A' }, { tool: 'PowerShell', cmd: `git commit -m "${summ[step].message}"` });
    const res = acts.map((a) => ({ ...a, ...covered(a) }));
    for (const r of res.filter((x) => !x.ok)) out.refused.push({ order, step, ...r });
    total += res.length;
    steps.push({ step, acts: res.length, tools: [...new Set(res.map((r) => r.tool))], refused: res.filter((x) => !x.ok).length });
    for (const f of files) present.add(f);
  }
  out.orders[order] = steps;
}
out.total_acts = total;
fs.writeFileSync('C:/ctt-runs/stage1-pre/proving-job2r/replay-perms.json', JSON.stringify(out, null, 1));
console.log(JSON.stringify({ orders: Object.fromEntries(Object.entries(out.orders).map(([k, v]) => [k, { steps: v.length, acts: v.reduce((a, b) => a + b.acts, 0) }])), total_acts: total, refused: out.refused.length }));
process.exit(out.refused.length ? 1 : 0);
