// The folder layout of PROPOSAL.md section 4, as rules (2026-12-19; the owner's word of that day, quoted in
// REPO-CLEANUP-STATE.md). Reads what is on disk under the folders that move (tracked files, and files git does not
// track, ignored ones included), gives every file its new path, checks the result and writes two lists beside itself:
//   MOVE-MAP.tsv   old path, new path, "tracked" or "local"      (one row a file)
//   PLAN.tsv       dir|file, git|fs, old, new, files            (one row an operation; whole folders where every file
//                                                                 on disk below goes to the same place)
// Changes nothing else. `node apply-moves.mjs` carries PLAN.tsv out.
// Checks (any failure stops with exit 1): no file rule 1 protects moves (recovered/, docs/program/evidence/, the two
// manifests in migration/); no journal file; none of the teammate's; every unprotected file under docs/program and
// every file under research-tree/build has a rule; no two files land on one path (case ignored, as Windows does); no
// file lands on a path that exists.
import { execFileSync } from 'node:child_process';
import { writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { isArchived } from './protected.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const git = (...a) => execFileSync('git', a, { encoding: 'utf8', maxBuffer: 1 << 29 });
const B = 'research-tree/build/', DP = 'docs/program/', H = DP + 'hypotheses/', MON = DP + 'monitor/';

// ---- the rules -----------------------------------------------------------------------------------------------------
const KIT = 'harness-kit', TREE = 'session-tree', TOOL = 'session-tool', MODEL = 'file-model', RT = 'research-tree', LIB = 'library';
// a folder directly in research-tree/build -> where it goes
const FOLDERS = {
  'ctree-tester': TREE + '/tester',
  'model2': MODEL + '/model2', 'model-build': MODEL + '/results/model-build', 'model-handback': MODEL + '/results/model-handback',
  'model-plan': MODEL + '/rounds/model-plan', 'worker-skills': MODEL + '/rounds/worker-skills',
  'rust-plan': TOOL + '/rounds/rust-plan', 'rust-handback': TOOL + '/results/rust-handback',
  'tool-screens': TOOL + '/results/tool-screens', 'tool-repair': TOOL + '/results/tool-repair',
  'library-fix': LIB + '/results/library-fix',
  'speedups': KIT + '/results/speedups',
  'teaching': 'docs/learning/teaching',
};
for (const d of ['improve', 'replays', 'facts', 'landings', 'top9', 'refute', 'check', 'departures', 'locks', 'reports', 'runbig',
  'suites', 'apply', 'tree', 'page', 'pages', 'tools', 'research-run']) FOLDERS[d] = RT + '/results/' + d;
// a unit folder -> its part
const unitPart = (u) => /^kit-/.test(u) || u === 'formula-paper' ? KIT
  : ['context-tree-2', 'context-tree-pipeline', 'ctree-audit'].includes(u) ? TREE
  : u === 'first-page' ? TOOL : u === 'one-model' ? MODEL : RT;
// a brief -> its part
const briefPart = (n) => /^KIT-/.test(n) || n === 'SPEEDUPS.md' ? KIT
  : /^(CONTEXT-TREE|CTREE)-/.test(n) ? TREE
  : /^(FIRST-PAGE|RUST|TOOL-REVIEW|PLANVIEW-POC)/.test(n) ? TOOL
  : /^(MODEL-BUILD|GPU-TRAINING|GRAPH-TRANSFORMER|COMPARISON-PLAN|LEARNING-COMPILE|RENT-MOVE|APPROACHES-REVIEW|EXPAND-REVIEW|QUICK-TESTS)/.test(n) ? MODEL
  : /^LIBRARY-/.test(n) ? LIB : RT;
// a file directly in research-tree/build
const MODEL_LOOSE = new Set(['ONE-MODEL-STATE.md', 'GPU-TRAINING-STATE.md', 'COMPARISON-PLAN-STATE.md', 'DATA-CONTRACT-STATE.md',
  'PRIOR-WORK-STATE.md', 'PIPELINE-DETAIL-STATE.md', 'SKILLS-FOR-WORKERS.md']);
const TOOL_LOOSE = new Set(['SESSION-TOOL-NEXT-2026-12-03.md', 'rust-owner-page.html', 'rust-review-page.html']);
const ONE = {
  'KIT-CURRENT-FACTS.md': KIT + '/CURRENT-FACTS.md', 'KIT-ARCH-CURRENT.md': KIT + '/ARCH-CURRENT.md',
  'ENFORCEMENT-TABLE.md': 'docs/ENFORCEMENT-TABLE.md', 'RETRACTED-2026-12-02.md': 'docs/RETRACTED-2026-12-02.md',
  'REPO-CLEANUP-STATE.md': 'docs/repo-layout-2026-12-17/REPO-CLEANUP-STATE.md',
  'REPO-ORG-STATE.md': 'docs/repo-organisation-2026-11-25/REPO-ORG-STATE.md',
  'WIDTHS.md': 'rounds/WIDTHS.md', // read by the count gate at every helper start: the one live file
};
const looseBuild = (n) => ONE[n]
  || (/^(KIT|FORMULA)-/.test(n) ? KIT + '/rounds/' + n
    : /^(CONTEXT-TREE|CTREE)-/.test(n) || n === 'TREE-DESIGN-STATE.md' ? TREE + '/rounds/' + n
    : /^(FIRST-PAGE|RUST|TOOL)-/.test(n) || TOOL_LOOSE.has(n) ? TOOL + '/rounds/' + n
    : /^MODEL-BUILD-/.test(n) || MODEL_LOOSE.has(n) ? MODEL + '/rounds/' + n
    : /^LIBRARY-/.test(n) ? LIB + '/rounds/' + n
    : RT + '/rounds/' + n);
// a file or folder directly in docs/program/hypotheses -> its part
const hypPart = (n) => /^kit-/i.test(n) ? KIT : /^(context-tree|tree-in-harness)/i.test(n) ? TREE
  : /^(data-|model-|graph-transformer|prior-work|search-model|search-data|hybrid-counts|one-model|pages$)/i.test(n) ? MODEL : null;
// a file directly in docs/program (the unprotected ones)
const DP_LOOSE = {
  'KIT-V2-DIAGNOSIS-2026-12-07.md': KIT + '/results/KIT-V2-DIAGNOSIS-2026-12-07.md',
  'RESEARCH-DIRECTION-2026-11-16.md': 'docs/RESEARCH-DIRECTION-2026-11-16.md',
  'RESEARCH-METHOD-RULES-2026-11-25.md': 'docs/RESEARCH-METHOD-RULES-2026-11-25.md',
  'WHAT-IS-LEFT-2026-12-01.md': 'docs/WHAT-IS-LEFT-2026-12-01.md', 'what-is-left-2026-12-01.html': 'docs/what-is-left-2026-12-01.html',
  'RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md': RT + '/PROTOCOL.md', 'RESEARCH-TREE-PROTOCOL-2026-11-16.md': RT + '/PROTOCOL-v1.md',
  'REVIEW-COMPARISON-2026-12-08.md': 'docs/review-comparison-2026-12-08/REVIEW-COMPARISON-2026-12-08.md',
  'WORK-SPLIT-2026-11-17.pdf': 'docs/work-split/WORK-SPLIT-2026-11-17.pdf',
};
// a folder directly in docs/program (the unprotected ones)
const DP_FOLDERS = {
  'learning': 'docs/learning', 'agent-session-map': TOOL + '/earlier-rounds/agent-session-map',
  'harness-kit-2026-11-25': KIT + '/results/harness-kit-2026-11-25',
  'library-coverage-2026-12-04': LIB + '/results/library-coverage-2026-12-04',
  'repo-organisation-2026-11-25': 'docs/repo-organisation-2026-11-25', 'pipeline-diagram': 'docs/pipeline-diagram',
  'work-split': 'docs/work-split', 'issues': 'docs/issues', 'review-comparison-2026-12-08': 'docs/review-comparison-2026-12-08',
};

export function map(p) {
  if (p === 'NOTES.md') return MODEL + '/rounds/NOTES-mb-GRAM-2026-12-02.md';
  if (p.startsWith('harness-kit-final/')) return KIT + '/design/final/' + p.slice('harness-kit-final/'.length);
  if (p.startsWith(B)) {
    const seg = p.slice(B.length).split('/');
    if (seg.length === 1) return looseBuild(seg[0]);
    const [d, ...rest] = seg, tail = rest.join('/');
    if (d === 'briefs') return briefPart(rest[0]) + '/rounds/briefs/' + tail;
    if (d === 'units') return unitPart(rest[0]) + '/results/' + tail;
    if (!FOLDERS[d]) throw new Error('no rule for ' + p);
    return FOLDERS[d] + '/' + tail;
  }
  if (p.startsWith(MON + 'round9/')) return TOOL + '/' + p.slice((MON + 'round9/').length);
  if (p.startsWith(MON)) return TOOL + '/earlier-rounds/' + p.slice(MON.length);
  if (p.startsWith(H)) {
    const r = p.slice(H.length), first = r.split('/')[0];
    if (first === 'HOOK-EVAL-PLAN-2026-12-04.md') return 'docs/' + r;
    const part = hypPart(first); if (!part) throw new Error('no rule for ' + p);
    return part + '/design/' + r;
  }
  if (p.startsWith(DP)) {
    const seg = p.slice(DP.length).split('/');
    if (seg.length === 1) return DP_LOOSE[seg[0]] || null;
    const [d, ...rest] = seg;
    const st = /^session-tool-(.+)$/.exec(d);
    if (st) return TOOL + '/review/' + st[1] + '/' + rest.join('/');
    return DP_FOLDERS[d] ? DP_FOLDERS[d] + '/' + rest.join('/') : null;
  }
  return null;
}

// ---- what is on disk -----------------------------------------------------------------------------------------------
const AREAS = ['NOTES.md', 'harness-kit-final', 'research-tree/build', 'docs/program'];
const z = (s) => s.split('\0').filter(Boolean);
const tracked = new Set(z(git('ls-files', '-z', '--', ...AREAS)));
const local = z(git('ls-files', '-z', '--others', '--', ...AREAS)).filter((p) => !p.startsWith('docs/program/evidence/'));
const all = [...tracked, ...local];

const errors = [], rows = [], dest = new Map();
const teammate = (p) => p.startsWith('work/') || p === 'tools/run_checks.sh' || p === '.github/workflows/claude-files-check.yml';
for (const p of all) {
  let to; try { to = map(p); } catch (e) { errors.push(e.message); continue; }
  if (isArchived(p)) { if (to) errors.push(`protected file would move: ${p}`); continue; }
  if (!to) { if (tracked.has(p) || !p.startsWith(DP)) errors.push(`unprotected file with no rule: ${p}`); continue; }
  if (/^library\/journal\//.test(p) || teammate(p) || teammate(to)) errors.push(`journal or teammate path: ${p} -> ${to}`);
  dest.set(p, to); rows.push([p, to, tracked.has(p) ? 'tracked' : 'local']);
}
const seen = new Map();
for (const [p, to] of dest) {
  const k = to.toLowerCase();
  if (seen.has(k)) errors.push(`two files land on ${to}: ${seen.get(k)} and ${p}`); else seen.set(k, p);
  if (existsSync(to)) errors.push(`lands on a path that exists: ${p} -> ${to}`);
}
// a moved file must not land inside a folder that another rule moves as a whole from elsewhere: checked at apply time
// (every operation asserts its target does not exist).

// ---- the operations: whole folders where every file below goes to the same place -----------------------------------
const kids = new Map(); // dir -> Set of child names ("x/" for a folder)
for (const p of all) {
  const seg = p.split('/');
  for (let i = 0; i < seg.length; i++) {
    const dir = seg.slice(0, i).join('/'), name = seg[i] + (i < seg.length - 1 ? '/' : '');
    if (!kids.has(dir)) kids.set(dir, new Set()); kids.get(dir).add(name);
  }
}
const under = (dir) => all.filter((p) => p.startsWith(dir + '/'));
const ops = [];
function plan(dir) {
  const fs = under(dir);
  const first = dest.get(fs[0]);
  const base = first && first.endsWith(fs[0].slice(dir.length)) ? first.slice(0, first.length - fs[0].length + dir.length) : null;
  if (base && fs.every((f) => dest.get(f) === base + f.slice(dir.length)) && !existsSync(base)
    && ![...dest.entries()].some(([p, to]) => !p.startsWith(dir + '/') && (to + '/').toLowerCase().startsWith(base.toLowerCase() + '/') && existsSync(dir + to.slice(base.length)))) {
    ops.push(['dir', fs.some((f) => tracked.has(f)) ? 'git' : 'fs', dir, base, fs.length]);
    return;
  }
  for (const k of [...(kids.get(dir) || [])].sort()) {
    if (k.endsWith('/')) plan(dir + '/' + k.slice(0, -1));
    else { const p = dir + '/' + k; if (dest.has(p)) ops.push(['file', tracked.has(p) ? 'git' : 'fs', p, dest.get(p), 1]); }
  }
}
for (const a of AREAS) { if (a === 'NOTES.md') { if (dest.has(a)) ops.push(['file', 'git', a, dest.get(a), 1]); } else plan(a); }
// a target that holds other targets goes first, so that it is made by its own move and not by a mkdir
ops.sort((x, y) => x[3].split('/').length - y[3].split('/').length || (x[3] < y[3] ? -1 : 1));
const planned = ops.reduce((s, o) => s + o[4], 0);
if (planned !== dest.size) errors.push(`the operations cover ${planned} files, the map ${dest.size}`);

if (errors.length) { console.error(errors.slice(0, 60).join('\n') + (errors.length > 60 ? `\n... and ${errors.length - 60} more` : '')); process.exit(1); }
rows.sort((a, b) => (a[0] < b[0] ? -1 : 1));
writeFileSync(join(HERE, 'MOVE-MAP.tsv'), 'old path\tnew path\tkind\n' + rows.map((r) => r.join('\t')).join('\n') + '\n');
writeFileSync(join(HERE, 'PLAN.tsv'), 'what\thow\told\tnew\tfiles\n' + ops.map((o) => o.join('\t')).join('\n') + '\n');
const by = new Map();
for (const [, to, kind] of rows) { const k = to.split('/').slice(0, to.startsWith('docs/') || to.split('/').length < 3 ? 1 : 2).join('/') + ' (' + kind + ')'; by.set(k, (by.get(k) || 0) + 1); }
console.log(`${rows.length} files (${rows.filter((r) => r[2] === 'tracked').length} tracked), ${ops.length} operations (${ops.filter((o) => o[0] === 'dir').length} whole folders)`);
for (const [k, n] of [...by].sort()) console.log(String(n).padStart(6) + '  ' + k);
