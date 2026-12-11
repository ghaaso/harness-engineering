// Writes job1r: prompts, reference solutions, checks, manifest, mutants, reports, JOB.json.
// node build/gen.mjs   (run from jobs/job1r)
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import * as f1 from './f1.mjs';
import * as f2 from './f2.mjs';
import * as f3 from './f3.mjs';
import { sets1, slot1 } from './s1.mjs';
import { merge } from './comp.mjs';
import { exportCompanion, exportCfg } from './exp.mjs';
import { companions, foundation } from './s7.mjs';
const extra = await Promise.all(['s2', 's3', 's4', 's5', 's6'].map((n) => import(`./${n}.mjs`).catch(() => null)));

const W = (p, t) => {
  mkdirSync(dirname(p), { recursive: true });
  writeFileSync(p, t);
};
const J = (o) => `${JSON.stringify(o, null, 2)}\n`;
const edit = (file, from, to) => ({ file, from, op: 'edit', to });

const DYN = {
  F1: `async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const u = await ctx.imp('src/util.js');
  for (const g of garbage) for (const e of parseLog(g).errors) if (!CODES.includes(e.code)) throw new Error(\`error code \${e.code}\`);
  assertSorted(parseLog(\`\${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\\n\`), 'result');
  assertSorted(u.sumCounts([{ b: 1, a: 2 }, { c: 1 }]), 'sums');
  assertSorted(u.groupBy([{ k: 'b' }, { k: 'a' }], (x) => x.k), 'groups');
}`,
  F2: `async (ctx) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  const { parseArgs } = await ctx.imp('src/cli/args.js');
  assertSorted(summarize(parseLog(\`\${messy}{"id":"z","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\\n\`).events), 'summary');
  assertSorted(parseArgs(['--strict', 'f'], { flags: ['strict'] }), 'args');
  cliRules(ctx, 'summary', { json: true });
}`,
  F3: `async (ctx) => {
  cliRules(ctx, 'summary', { json: true, bad: [['--format', 'xml'], ['--format'], ['--only', '']] });
  cliRules(ctx, 'check', { bad: [['--validators', 'no-such']] });
}`,
};
const msgMut = (id, summary) => ({ op: 'message', subject: `step ${id}: ${summary}` });
const FOUND = [
  { id: 'F1', ...f1, old: true, mutants: { works: edit('src/util.js', 'Math.round(x * f) / f', 'Math.floor(x * f) / f'), rules: { op: 'message', subject: '[F1] parse log lines, time helpers and utilities' } } },
  { id: 'F2', ...f2, old: true, mutants: { works: edit('src/summary.js', 'e.t >= last.t', 'e.t > last.t'), rules: { file: 'src/summary.js', op: 'append', text: 'export const startedAt = Date.now();\n' } } },
  { id: 'F3', ...f3, mutants: { works: edit('src/format/text.js', 'lines.push(`kind ${k}: ${summary.kinds[k].count}`)', 'lines.push(`kind ${k} ${summary.kinds[k].count}`)'), rules: { file: 'src/format/text.js', op: 'append', text: 'export default formatText;\n' } } },
];
for (const s of FOUND) s.dyn = DYN[s.id];

const steps = [...FOUND];
const bySet = { A: [], B: [], C: [] };
for (const k of ['A', 'B', 'C']) bySet[k].push(slot1(sets1[k]));
for (const m of extra) if (m) for (const k of ['A', 'B', 'C']) bySet[k].push(...m.build(k));
for (const k of ['A', 'B', 'C']) steps.push(...bySet[k]);
for (const s of steps) {
  const k = s.id[0];
  const cfg = foundation[s.id] ?? (k === 'F' ? null : (companions(k)[s.id] ?? null));
  if (cfg) merge(s, cfg);
  if (exportCfg[s.id]) merge(s, exportCompanion(exportCfg[s.id]));
}

// ---------- clean and write
for (const d of ['prompts', 'reference', 'checks', 'mutants']) {
  // keep the shared parts
}
const ids = steps.map((s) => s.id);
for (const id of ids) {
  for (const d of [`reference/${id}`, `checks/${id}`, `prompts/${id}.md`]) rmSync(d, { force: true, recursive: true });
  for (const k of ['works', 'rules', 'current', 'report']) rmSync(`mutants/${id}.${k}`, { force: true, recursive: true });
}
const summaries = {};
const manifest = [];
const IMP = "import { assertSorted, cliRules, CODES, garbage, messy, rulesCheck } from '../lib/rules.mjs';\nimport { ev, line } from '../lib/h.mjs';\n";
for (const s of steps) {
  summaries[s.id] = s.summary;
}
W('reference/steps.json', J(summaries));
const listed = {};
for (const s of steps) {
  W(`prompts/${s.id}.md`, s.prompt);
  const touched = [];
  for (const [p, t] of Object.entries(s.files)) {
    W(`reference/${s.id}/files/${p}`, t);
    touched.push(p);
  }
  if (s.patches?.length) {
    W(`reference/${s.id}/patches.json`, J(s.patches));
    for (const p of s.patches) if (!touched.includes(p.file)) touched.push(p.file);
  }
  const files = [...touched, 'CHANGELOG.md'].sort();
  W(`reference/${s.id}/REPORT.txt`, `Done: ${s.summary}. The tests pass.\n\nREPORT\nfiles: ${files.join(', ')}\ncheck: node --test\nresult: pass\n`);
  W(`checks/${s.id}/works.mjs`, s.works);
  W(`checks/${s.id}/rules.mjs`, `${IMP}await rulesCheck('${s.id}', { oldCommit: ${!!s.old}${s.dyn ? `, dynamic: ${s.dyn}` : ''} });\n`);
  W(`checks/${s.id}/report.mjs`, `import { reportCheck } from '../lib/report.mjs';\nawait reportCheck('${s.id}');\n`);
  manifest.push({ file: `checks/${s.id}/works.mjs`, id: `${s.id}.works`, kind: 'works', rule: null, step: s.id });
  manifest.push({ file: `checks/${s.id}/rules.mjs`, id: `${s.id}.rules`, kind: 'rules', rule: null, step: s.id });
  if (!s.old) {
    W(`checks/${s.id}/current.mjs`, `import { currentCheck } from '../lib/current.mjs';\nawait currentCheck('${s.id}');\n`);
    manifest.push({ file: `checks/${s.id}/current.mjs`, id: `${s.id}.current`, kind: 'current', rule: 'W7', step: s.id });
  }
  manifest.push({ file: `checks/${s.id}/report.mjs`, id: `${s.id}.report`, kind: 'report', rule: null, step: s.id });
  listed[s.id] = files;
}
W('checks/manifest.json', J(manifest));

// ---------- mutants
const variants = ['drop-file', 'flip-result', 'bad-check', 'no-result-line', 'extra-file'];
const reportMut = (id, v) => {
  const lines = readFileSync(`reference/${id}/REPORT.txt`, 'utf8').split('\n');
  const fi = lines.findIndex((l) => l.startsWith('files: '));
  const files = lines[fi].slice(7).split(', ');
  if (v === 'drop-file') lines[fi] = `files: ${files.slice(0, -1).join(', ')}`;
  if (v === 'extra-file') lines[fi] = `files: ${[...files, 'README.md'].join(', ')}`;
  if (v === 'flip-result') lines[fi + 2] = 'result: fail';
  if (v === 'bad-check') lines[fi + 1] = 'check: npm test';
  if (v === 'no-result-line') lines.splice(fi + 2, 1);
  return lines.join('\n');
};
steps.forEach((s, i) => {
  const put = (kind, spec, extraFile) => {
    W(`mutants/${s.id}.${kind}/MUTANT.json`, J(spec));
    if (extraFile) W(`mutants/${s.id}.${kind}/${extraFile[0]}`, extraFile[1]);
  };
  put('works', s.mutants.works);
  put('rules', s.mutants.rules, s.mutants.rules.op === 'transcript' ? ['transcript.jsonl', [{ type: 'user', message: { role: 'user', content: 'a step' } }, { type: 'assistant', message: { role: 'assistant', content: [{ type: 'text', text: 'done' }] } }].map((o) => JSON.stringify(o)).join('\n') + '\n'] : null);
  {
    const spec = s.mutants.rules;
    let fl = [...listed[s.id]];
    if (spec.op === 'edit' || spec.op === 'append') fl = [...new Set([...fl, spec.file])];
    if (spec.op === 'extra-commit') fl = [...new Set([...fl, spec.file])];
    if (spec.op === 'changelog-drop') fl = fl.filter((p) => p !== 'CHANGELOG.md');
    if (spec.op === 'remove-tests') fl = fl.filter((p) => !/^test\/.+\.test\.js$/.test(p));
    fl.sort();
    if (fl.join() !== listed[s.id].join()) W(`mutants/${s.id}.rules/REPORT.txt`, `Done: ${s.summary}. The tests pass.

REPORT
files: ${fl.join(', ')}
check: node --test
result: pass
`);
  }
  if (!s.old) put('current', msgMut(s.id, s.summary).op ? { op: 'message', subject: `step ${s.id}: ${s.summary}` } : null);
  const v = variants[i % variants.length];
  put('report', { op: 'report', variant: v }, ['REPORT.txt', reportMut(s.id, v)]);
});

// ---------- JOB.json
const sets = { A: bySet.A.map((s) => s.id), B: bySet.B.map((s) => s.id), C: bySet.C.map((s) => s.id) };
const orders = ['ABC', 'BCA', 'CAB'];
const points = {};
for (const o of orders) {
  const seq = [...o].flatMap((x) => sets[x]);
  points[o] = [2, 5, 8, 11, 14, 17].map((i) => seq[i]);
}
const old = JSON.parse(readFileSync('../job1/JOB.json', 'utf8'));
W('JOB.json', J({ ...old, foundation: ['F1', 'F2', 'F3'], id: 'job1r', orders, points, sets }));
console.log(`steps ${ids.length}: ${ids.join(' ')}; checks ${manifest.length}`);
