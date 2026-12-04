// Tests of tools/check-record.mjs through tools/git-hooks/commit-msg, with real `git commit` in a throwaway repository
// (node --test tools/check-record.test.mjs).
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, appendFileSync, rmSync, readFileSync, chmodSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { execFileSync, spawnSync } from 'node:child_process';
import { isWorkResult, optedOut, makeIsWorkResult, parseWorkingFolders, recordIndex, holdsName } from './check-record.mjs';
import { landingGaps, noRecordCommits, changedAfterRecord, journalOf, repoNames } from './record-gaps.mjs';

const TOOLS = dirname(fileURLToPath(import.meta.url));
const base = mkdtempSync(join(tmpdir(), 'check-record-test-'));
const repo = join(base, 'repo');
const ID = ['-c', 'user.name=t', '-c', 'user.email=t@example.invalid'];
const g = (cwd, ...a) => execFileSync('git', [...ID, ...a], { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const put = (root, rel, text) => { const p = join(root, ...rel.split('/')); mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, text); };
const rec = (o) => JSON.stringify({ kind: 'result', status: 'measured', date: '2026-12-01', by: 't', ...o });
// A commit with the hooks of the repository; CHECK_RECORD_SAY makes the check say which way it decided.
const commit = (cwd, message) => spawnSync('git', [...ID, 'commit', '-q', '-m', message], { cwd, encoding: 'utf8', env: { ...process.env, CHECK_RECORD_SAY: '1' } });
const stage = (cwd, ...files) => g(cwd, 'add', '--', ...files);
const unstage = (cwd, ...files) => g(cwd, 'rm', '-q', '--cached', '--', ...files);

before(() => {
  mkdirSync(repo);
  g(repo, 'init', '-q', '-b', 'main');
  g(repo, 'config', 'core.autocrlf', 'false');
  put(repo, 'tools/check-record.mjs', readFileSync(join(TOOLS, 'check-record.mjs')));
  put(repo, 'tools/git-hooks/commit-msg', readFileSync(join(TOOLS, 'git-hooks', 'commit-msg')));
  try { chmodSync(join(repo, 'tools/git-hooks/commit-msg'), 0o755); } catch {}
  put(repo, 'library/journal/2026-12-01/t.jsonl', [
    rec({ id: 't-0001', claim: 'the report holds it', evidence: 'docs/a/FOO-REPORT.md' }),
    rec({ id: 't-0002', claim: 'old, see docs/gone/OLD-REPORT.md' }),
    rec({ id: 't-0003', claim: 'replaces t-0002', supersedes: ['t-0002'] }),
  ].join('\n') + '\n');
  put(repo, 'docs/a/FOO-REPORT.md', 'foo\n');
  put(repo, 'conflict.txt', 'base\n');
  g(repo, 'add', '-A'); g(repo, 'commit', '-q', '--no-verify', '-m', 'base');
  g(repo, 'config', 'core.hooksPath', join(repo, 'tools', 'git-hooks'));
});
after(() => { try { rmSync(base, { recursive: true, force: true }); } catch { /* Windows may hold a file */ } });

test('the shared rule: every markdown file the work adds, by place and role, not by name (audit 2, M02)', () => {
  const rule = makeIsWorkResult([]);
  for (const f of ['docs/x/KIT-STATE.md', 'research-tree/build/RUN-REPORT-2026-12-04.md', 'docs/program/hypotheses/A-HYPOTHESIS-2026-12-02.md',
    'research-tree/build/library-fix/D.md', 'research-tree/build/units/kit-speed/lane-3.md', 'docs/program/hypotheses/one-model/review-3.md',
    'research-tree/build/rust-handback/fp-B6.md', 'research-tree/build/model-handback/mb-X.notes.md', 'docs\\x\\windows-path.md', 'docs/x/UPPER.MD'])
    assert.equal(rule(f), true, f);
  for (const f of ['docs/x/README.md', 'research-tree/build/briefs/X-PLAN.md', 'docs/x/A-PLAN.notes.md', 'library/AUDIT-REPORT.md',
    'docs/program/evidence/x/STATE.md', 'recovered/RUN-REPORT.md', 'docs/x/teaching/PLAN.md', 'docs/x/KIT-STATE.txt',
    'research-tree/build/rust-handback/README.md', 'tool/node_modules/pkg/CHANGELOG.md', 'x/target/doc/A.md'])
    assert.equal(rule(f), false, f);
  // the repository's own rule is the same function over its library/working-folders.txt
  assert.equal(isWorkResult('research-tree/build/rust-handback/fp-B6.md'), true);
});

test('working folders: listed folders are working material; a hand-back folder counts whole', () => {
  assert.deepEqual(parseWorkingFolders('# drafts\n\nresearch-tree/build/replays/\n  .\\docs\\Scratch  # a comment\r\n#research-tree/x\n'),
    ['research-tree/build/replays', 'docs/scratch']);
  const rule = makeIsWorkResult(parseWorkingFolders('research-tree/build/replays\ndocs/scratch\nresearch-tree/build'));
  assert.equal(rule('research-tree/build/replays/replay-L38/judge-2.md'), false);
  assert.equal(rule('docs/Scratch/try.md'), false, 'case does not matter');
  assert.equal(rule('docs/scratch-results/A.md'), true, 'a folder is a whole segment');
  assert.equal(rule('docs/scratch.md'), true);
  assert.equal(rule('research-tree/build/rust-handback/l2-a.md'), true, 'a hand-back folder under a listed folder still counts');
  assert.equal(rule('research-tree/build/rust-handback/sub/l2-a.notes.md'), true);
});

test('a record names a file only as whole path segments (audit 2, M14)', () => {
  const r = (id, text) => rec({ id, claim: text });
  const names = ['research-tree/build/units/kit-speed/arch/DESIGN-STATE.md', 'research-tree/build/KIT-DESIGN-STATE.md', 'docs/b/X.md', 'docs/c/Y.md', 'docs/d/W6.md', 'docs/e/Z.md'];
  const idx = recordIndex([
    r('t-1', 'see research-tree/build/KIT-DESIGN-STATE.md and docs/a/X.md.bak'),
    r('t-2', 'the plan is in docs/c/Y.md.'),
    r('t-3', 'as C:\\\\Users\\\\u\\\\repo\\\\docs\\\\d\\\\W6.md#L4 says'),
    r('t-4', 'pw6.md and docs/e/Z.mdx and docs/e/Z.md/old'),
  ], names);
  assert.equal(idx.recorded('research-tree/build/units/kit-speed/arch/DESIGN-STATE.md'), false, 'not through a longer name');
  assert.equal(idx.recorded('research-tree/build/KIT-DESIGN-STATE.md'), true);
  assert.equal(idx.recorded('docs/b/X.md'), false, 'not through X.md.bak');
  assert.equal(idx.recorded('docs/c/Y.md'), true, 'a full stop after the name ends it');
  assert.equal(idx.recorded('docs/d/W6.md'), true, 'a longer path ending in it, with backslashes and an anchor');
  assert.equal(idx.recorded('docs/e/Z.md'), false, 'not through Z.mdx or a folder Z.md/');
  assert.equal(holdsName('a pw6.md b', 'w6.md'), false);
  assert.equal(holdsName('(w6.md)', 'w6.md'), true);
});

test('a roll-up record for a level names the hand-backs of that level only', () => {
  const names = ['research-tree/build/rust-handback/l2-a.md', 'research-tree/build/rust-handback/l2-b.md', 'research-tree/build/rust-handback/l3-a.md', 'docs/x/l2-a.md'];
  const idx = recordIndex([
    rec({ id: 't-1', date: '2026-12-01', claim: 'level 2 landed', evidence: 'research-tree/build/rust-handback/l2-*.md' }),
    rec({ id: 't-2', date: '2026-12-03', claim: 'one more', evidence: 'C:/repo/research-tree/build/rust-handback/l2-b*' }),
    rec({ id: 't-3', claim: 'a folder glob outside hand-backs', evidence: 'docs/x/l2-*.md' }),
  ], names);
  assert.equal(idx.recorded('research-tree/build/rust-handback/l2-a.md'), true);
  assert.equal(idx.recorded('research-tree/build/rust-handback/l3-a.md'), false);
  assert.equal(idx.recorded('docs/x/l2-a.md'), false, 'a glob names only hand-backs');
  assert.equal(idx.newest('research-tree/build/rust-handback/l2-b.md'), '2026-12-03');
  assert.equal(idx.newest('research-tree/build/rust-handback/l2-a.md'), '2026-12-01');
  assert.equal(idx.newest('research-tree/build/rust-handback/l3-a.md'), '');
});

test('the opt-out line: "No record: <reason>" on a line of its own, not in a comment, not empty', () => {
  assert.equal(optedOut('Add the run report\n\nNo record: a scratch run, nothing concluded\n'), true);
  assert.equal(optedOut('x\r\n  no record: lower case and indented\r\n'), true);
  assert.equal(optedOut('x\n\nNo record:\n'), false);
  assert.equal(optedOut('x\n# No record: in a comment\n'), false);
  assert.equal(optedOut('x, No record: not at the start of a line\n'), false);
});

test('refused: an added report that no record names', () => {
  put(repo, 'docs/b/BAR-REPORT.md', 'bar\n'); stage(repo, 'docs/b/BAR-REPORT.md');
  const r = commit(repo, 'Add the bar report');
  assert.notEqual(r.status, 0, r.stderr);
  assert.match(r.stderr, /no current record names:\n  docs\/b\/BAR-REPORT\.md/);
  assert.match(r.stderr, /No record: <reason>/);
  assert.equal(g(repo, 'log', '--format=%s', '-1'), 'base');
});

test('refused: an empty opt-out, or one inside a comment line', () => {
  for (const m of ['Add the bar report\n\nNo record:', 'Add the bar report\n# No record: commented out']) {
    const r = commit(repo, m);
    assert.notEqual(r.status, 0, m);
  }
});

test('passes: the same commit with a "No record: <reason>" line', () => {
  const r = commit(repo, 'Add the bar report\n\nNo record: scratch output of a test run');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /with a "No record:" line: passes/);
});

test('passes: an added report a committed record names; refused: one named only by a superseded record', () => {
  put(repo, 'docs/a2/FOO-REPORT.md', 'a different foo\n'); // same name, other bytes: not a copy, and the name is no longer unique
  put(repo, 'docs/gone/OLD-REPORT.md', 'old\n'); stage(repo, 'docs/gone/OLD-REPORT.md', 'docs/a2/FOO-REPORT.md');
  let r = commit(repo, 'Add old and foo');
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /docs\/gone\/OLD-REPORT\.md/);
  assert.match(r.stderr, /docs\/a2\/FOO-REPORT\.md/);
  unstage(repo, 'docs/gone/OLD-REPORT.md', 'docs/a2/FOO-REPORT.md');
  put(repo, 'docs/h/FOO-REPORT.md', 'foo\n'); stage(repo, 'docs/h/FOO-REPORT.md'); // a byte-identical copy of the recorded one
  r = commit(repo, 'A hand-over copy of the foo report');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /each named by a current record: passes/);
});

test('a record counts only when it is staged in the same commit (or committed before)', () => {
  put(repo, 'docs/d/NEW-PLAN.md', 'plan\n');
  appendFileSync(join(repo, 'library/journal/2026-12-01/t.jsonl'), rec({ id: 't-0004', claim: 'the plan', evidence: 'docs/d/NEW-PLAN.md' }) + '\n');
  stage(repo, 'docs/d/NEW-PLAN.md');
  let r = commit(repo, 'Add the plan');
  assert.notEqual(r.status, 0, 'the record is on disk but not staged: refused');
  stage(repo, 'library/journal/2026-12-01/t.jsonl');
  r = commit(repo, 'Add the plan and its record');
  assert.equal(r.status, 0, r.stderr);
});

test('passes: files that are not work results', () => {
  for (const [f, t] of [['docs/e/README.md', 'r\n'], ['docs/briefs/X-PLAN.md', 'b\n'], ['docs/f/Y-PLAN.notes.md', 'n\n'], ['library/Z-REPORT.md', 'l\n'], ['docs/g/run.txt', 't\n']]) {
    put(repo, f, t); stage(repo, f);
  }
  const r = commit(repo, 'Notes and briefs');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /adds no work-result document: passes/);
});

test('refused: a document named for its subject, not its kind; passes: one under a working folder', () => {
  put(repo, 'docs/k/lane-3-measure.md', 'lane\n'); stage(repo, 'docs/k/lane-3-measure.md');
  let r = commit(repo, 'Add the lane measure');
  assert.notEqual(r.status, 0, r.stderr);
  assert.match(r.stderr, /docs\/k\/lane-3-measure\.md/);
  unstage(repo, 'docs/k/lane-3-measure.md');
  put(repo, 'library/working-folders.txt', '# working material\ndocs/drafts\n');
  put(repo, 'docs/drafts/try-2.md', 'a draft\n'); stage(repo, 'docs/drafts/try-2.md');
  r = commit(repo, 'A draft');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /adds no work-result document: passes/);
});

test('record-gaps landing: a unit landed without a record is reported (audit 2, M03)', () => {
  put(repo, 'research-tree/build/rust-handback/l2-a.md', 'unit l2-a\n');
  put(repo, 'research-tree/build/rust-handback/l2-ab.md', 'unit l2-ab\n');
  put(repo, 'research-tree/build/rust-handback/mb-G-NOTES.md', 'unit mb-G\n');
  put(repo, 'research-tree/build/units/U3/report.md', 'unit U3\n');
  put(repo, 'research-tree/build/units/U3/README.md', 'guide\n');
  const gaps = (unit, merge) => landingGaps(repo, unit, merge);
  assert.deepEqual(gaps('l2-a').unrecorded, ['research-tree/build/rust-handback/l2-a.md'], 'not l2-ab');
  assert.deepEqual(gaps('mb-G').handbacks, ['research-tree/build/rust-handback/mb-G-NOTES.md']);
  assert.deepEqual(gaps('U3').unrecorded, ['research-tree/build/units/U3/report.md']);
  assert.deepEqual(gaps('none').handbacks, []);
  // a record naming the hand-back, on disk and not committed, counts; so does a roll-up record for the level
  appendFileSync(join(repo, 'library/journal/2026-12-01/t.jsonl'), rec({ id: 't-0005', claim: 'U3 done', evidence: 'research-tree/build/units/U3/report.md' }) + '\n'
    + rec({ id: 't-0006', claim: 'level 2 done', evidence: 'research-tree/build/rust-handback/l2-*.md' }) + '\n');
  assert.deepEqual(gaps('U3').unrecorded, []);
  assert.deepEqual(gaps('l2-a').unrecorded, []);
  assert.deepEqual(gaps('mb-G').unrecorded, ['research-tree/build/rust-handback/mb-G-NOTES.md']);
  // the command line, as land.mjs calls it
  const cli = spawnSync(process.execPath, [join(TOOLS, 'record-gaps.mjs'), 'landing', 'mb-G', '--repo', repo, '--json'], { encoding: 'utf8' });
  assert.equal(cli.status, 0, cli.stderr);
  assert.deepEqual(JSON.parse(cli.stdout).unrecorded, ['research-tree/build/rust-handback/mb-G-NOTES.md']);
  // with --merge: a work-result document the merge adds counts as the unit's, wherever it sits
  g(repo, 'checkout', '-q', '-b', 'u/m1');
  put(repo, 'docs/m/m1-findings.md', 'm1\n'); stage(repo, 'docs/m/m1-findings.md');
  assert.equal(commit(repo, 'm1\n\nNo record: landed below').status, 0);
  g(repo, 'checkout', '-q', 'main');
  g(repo, 'merge', '-q', '--no-ff', '--no-edit', 'u/m1');
  assert.deepEqual(gaps('m1', 'HEAD').unrecorded, ['docs/m/m1-findings.md']);
  g(repo, 'reset', '-q', '--hard', 'HEAD^1');
});

test('passes: a merge commit, though it brings in a report no record names', () => {
  g(repo, 'checkout', '-q', '-b', 'side');
  put(repo, 'docs/s/SIDE-REPORT.md', 'side\n'); put(repo, 'conflict.txt', 'side\n');
  stage(repo, 'docs/s/SIDE-REPORT.md', 'conflict.txt');
  assert.equal(commit(repo, 'Side report\n\nNo record: made on the side line').status, 0);
  put(repo, 'docs/s2/SIDE2-REPORT.md', 'side2\n'); stage(repo, 'docs/s2/SIDE2-REPORT.md');
  assert.equal(commit(repo, 'Second side report\n\nNo record: made on the side line').status, 0);
  g(repo, 'checkout', '-q', 'main');
  put(repo, 'conflict.txt', 'main\n'); stage(repo, 'conflict.txt');
  assert.equal(commit(repo, 'Main changes the same line').status, 0);
  // A merge that stops on a conflict and is finished with `git commit`.
  const m = spawnSync('git', [...ID, 'merge', '-q', 'side~1'], { cwd: repo, encoding: 'utf8' });
  assert.notEqual(m.status, 0, 'the merge stops on the conflict');
  put(repo, 'conflict.txt', 'both\n'); stage(repo, 'conflict.txt');
  let r = commit(repo, 'Merge the side line');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /a merge commit: passes/);
  assert.equal(g(repo, 'rev-list', '--parents', '-1', 'HEAD').split(' ').length, 3);
  // A merge git finishes by itself (git merge runs commit-msg too).
  r = spawnSync('git', [...ID, 'merge', '--no-ff', '-m', 'Merge the second side report', 'side'], { cwd: repo, encoding: 'utf8', env: { ...process.env, CHECK_RECORD_SAY: '1' } });
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /a merge commit: passes/);
});

test('passes: a commit outside the main checkout (a linked worktree runs the same hook)', () => {
  const wt = join(base, 'wt');
  g(repo, 'worktree', 'add', '-q', '-b', 'land', wt);
  put(wt, 'docs/w/WT-REPORT.md', 'landed\n'); stage(wt, 'docs/w/WT-REPORT.md');
  const r = commit(wt, 'A landing commit');
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stderr, /outside the main checkout: passes/);
});

test('record-gaps lists: commits with "No record:", and documents changed after their newest naming record (audit 2, M03)', () => {
  const nr = noRecordCommits(repo, '2000-01-01');
  assert.ok(nr.some((c) => c.reason === 'scratch output of a test run' && c.subject === 'Add the bar report'), JSON.stringify(nr));
  assert.ok(!nr.some((c) => /commented out/.test(c.reason)));
  // t-0001 (2026-12-01) names docs/a/FOO-REPORT.md; a change committed on 2026-12-03 puts it on the list
  put(repo, 'docs/a/FOO-REPORT.md', 'foo, a later result\n'); stage(repo, 'docs/a/FOO-REPORT.md');
  g(repo, 'commit', '-q', '--date=2026-12-03T12:00:00', '-m', 'A later result in the foo report');
  const late = changedAfterRecord(repo, '2000-01-01');
  const row = late.find((d) => d.path === 'docs/a/FOO-REPORT.md');
  assert.ok(row, JSON.stringify(late));
  assert.equal(row.changed, '2026-12-03');
  assert.equal(row.newest_record, '2026-12-01');
  assert.deepEqual(row.ids, ['t-0001']);
  assert.ok(!late.some((d) => d.path === 'docs/a2/FOO-REPORT.md'), 'a document no record names is not on this list');
});
