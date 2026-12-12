// Copies the records of the week (6 to 13 December 2026) into records/ beside this file, by line of work, and writes
// records/INDEX.md (each copy, the path it was copied from in the repository, and its first heading).
// Run from the repository's root: node handover/research-handover-2026-12-13/make-records.mjs
// The copies are plain copies; the originals stay where they are. Files that carry private paths or data taken from
// the owner's own session logs are left out by name (PRIVATE below) and stay on his machine only.
import { readdirSync, statSync, mkdirSync, copyFileSync, readFileSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { join, dirname, relative } from 'node:path';

const root = process.cwd();
const here = 'handover/research-handover-2026-12-13';
const out = join(root, here, 'records');

const PRIVATE = new Set([
  'research-tree/build/KIT-PLAIN-UNSEEN-STATE.md',
  'research-tree/build/KIT-PLAIN-UNSEEN-B-W2-STATE.md',
  'research-tree/build/units/kit-plain/tools/unseen-test.sh',
  'research-tree/build/units/kit-speed/MEASUREMENTS.md',
  'research-tree/build/units/kit-algorithm/constants.json',
  'research-tree/build/units/kit-algorithm/jobs.jsonl',
  'research-tree/build/units/kit-algorithm/jobs-classified.jsonl',
  'docs/program/monitor/round9/first-page-poc/measured.json',
  'docs/program/monitor/round9/first-page-poc/data.json',
]);

// [track folder, base folder, test on the path relative to the base]
const RULES = [
  ['kit/1-current-facts-and-plan', 'research-tree/build', p => ['KIT-CURRENT-FACTS.md', 'KIT-PLAN-TO-THE-END-2026-12-11.md'].includes(p)],
  ['kit/2-state-files', 'research-tree/build', p => /^(KIT|FORMULA)-.*\.md$/.test(p) && !/^KIT-CURRENT-FACTS|^KIT-PLAN-TO-THE-END/.test(p)],
  ['kit/3-designs', 'docs/program/hypotheses', p => /^KIT-.*\.md$/.test(p)],
  ['kit/3-designs', 'docs/program', p => /^KIT-[^/]*\.md$/.test(p)],
  ['kit/4-results-and-tools', 'research-tree/build/units', p => /^(kit-[^/]+|formula-paper)\//.test(p) && /\.(md|mjs|sh|svg|html)$/.test(p)],
  ['kit/5-briefs', 'research-tree/build/briefs', p => /^(KIT|FORMULA)-.*\.md$/.test(p)],
  ['kit/6-unseen-code-test-packet', 'harness-kit/unseen-code-test', p => true],
  ['kit/7-kit-v3-build-plan', 'handover/kit-v3-build-2026-12-10', p => true],
  // The formula programs and their tables live outside the repository, in the sandbox folder beside it (copies of
  // public code and the programs that count and compute on it); only the programs and the written tables are copied.
  ['kit/8-formula-programs/scripts', '../kit-sandbox/scripts/v2/formula', p => /\.(mjs|sh|html)$/.test(p)],
  ['kit/8-formula-programs/tables', '../kit-sandbox/runs2/formula', p => /\.md$/.test(p)],
  ['kit/8-formula-programs/tables', '../kit-sandbox/runs2', p => ['CEILING.md', 'ceiling-tables.md'].includes(p)],
  ['kit/8-formula-programs/emulator', '../kit-sandbox/scripts/v2/emulator', p => /\.(mjs|md)$/.test(p)],
  ['kit/8-formula-programs/emulator-results', '../kit-sandbox/runs2/emulator', p => /\.md$/.test(p)],
  ['session-tree/1-state-files', 'research-tree/build', p => /^(CTREE|CONTEXT-TREE)-.*\.md$/.test(p)],
  ['session-tree/2-designs', 'docs/program/hypotheses', p => /^CONTEXT-TREE-.*\.md$/.test(p)],
  ['session-tree/3-audit', 'research-tree/build/units/ctree-audit', p => true],
  ['session-tree/4-tester', 'research-tree/build/ctree-tester',
    p => /\.md$/.test(p) && p.split('/').length <= 3 && !/(^|\/)(prompts|reference|mutants|checks|fixtures)\//.test(p)],
  ['session-tree/5-briefs', 'research-tree/build/briefs', p => /^(CTREE|CONTEXT-TREE)-.*\.md$/.test(p)],
  ['session-tool/1-state-files', 'research-tree/build', p => /^(TOOL|SESSION-TOOL)-.*\.md$/.test(p)],
  ['session-tool/2-review-and-briefs', 'research-tree/build/briefs', p => /^TOOL-.*\.md$/.test(p)],
  ['session-tool/3-screens-and-repair', 'research-tree/build', p => /^(tool-screens|tool-repair)\/[^/]+\.md$/.test(p)],
  ['session-tool/4-first-page-pictures', 'docs/program/monitor/round9/first-page-poc', p => /\.(md|png)$/.test(p)],
  ['method', '.', p => ['CLAUDE.md', 'docs/program/RESEARCH-METHOD-RULES-2026-11-25.md', 'harness-kit/ORCHESTRATION.md',
    'harness-kit/RESULTS.md', 'research-tree/build/ENFORCEMENT-TABLE.md'].includes(p)],
  ['method/learning-notes', 'docs/program/learning', p => /\.md$/.test(p)],
];

function walk(dir, base, acc) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, e.name);
    const rel = relative(base, full).replace(/\\/g, '/');
    if (e.isDirectory()) { if (!/^(\.git|node_modules|target)$/.test(e.name)) walk(full, base, acc); }
    else acc.push(rel);
  }
  return acc;
}

if (existsSync(out)) rmSync(out, { recursive: true });
const rows = [];
let bytes = 0;
for (const [track, baseRel, test] of RULES) {
  const base = join(root, baseRel);
  const top = baseRel === '.' ? ['CLAUDE.md', 'docs/program/RESEARCH-METHOD-RULES-2026-11-25.md', 'harness-kit/ORCHESTRATION.md',
    'harness-kit/RESULTS.md', 'research-tree/build/ENFORCEMENT-TABLE.md'] : walk(base, base, []);
  // research-tree/build at depth 1 only for the state-file rules, and the two named sub-folders for the screens rule
  for (const rel of top.sort()) {
    const deep = rel.split('/').length;
    if (baseRel === 'research-tree/build' && !track.startsWith('session-tool/3') && deep > 1) continue;
    if (!test(rel)) continue;
    const from = (baseRel === '.' ? rel : `${baseRel}/${rel}`);
    if (PRIVATE.has(from)) continue;
    const to = join(out, track, baseRel === '.' ? rel.split('/').pop() : rel);
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(join(root, from), to);
    const size = statSync(to).size;
    bytes += size;
    let head = '';
    if (/\.md$/.test(from)) {
      const m = readFileSync(to, 'utf8').match(/^#\s+(.+)$/m);
      head = m ? m[1].trim().replace(/\|/g, '/') : '';
    }
    rows.push([track, relative(out, to).replace(/\\/g, '/'), from, size, head]);
  }
}

const lines = ['# Index of the records', '',
  `Copied ${new Date().toISOString().slice(0, 10)} by \`make-records.mjs\` from the repository (branch \`bilal/build\`). ` +
  `${rows.length} files, ${(bytes / 1048576).toFixed(1)} MB. Each row: the copy, the path it was copied from, its first heading. ` +
  'The copies are unchanged; a record that says "read X" means X at the path in the second column, and most of those are ' +
  'copied here too. Records are kept as they were written: where one says something a later record overturned, ' +
  '`kit/1-current-facts-and-plan/KIT-CURRENT-FACTS.md` is the later word for the kit.', ''];
let last = '';
for (const [track, copy, from, size, head] of rows) {
  if (track !== last) { lines.push('', `## ${track}`, '', '| copy | copied from | first heading |', '|---|---|---|'); last = track; }
  lines.push(`| \`${copy}\` | \`${from}\` | ${head} |`);
}
lines.push('', 'DONE', '');
writeFileSync(join(out, 'INDEX.md'), lines.join('\n'));
const byTrack = {};
for (const [track, , , size] of rows) { const t = track.split('/')[0]; byTrack[t] = byTrack[t] || [0, 0]; byTrack[t][0]++; byTrack[t][1] += size; }
for (const [t, [n, b]] of Object.entries(byTrack)) console.log(`${t}: ${n} files, ${(b / 1048576).toFixed(2)} MB`);
console.log(`total ${rows.length} files, ${(bytes / 1048576).toFixed(2)} MB`);
