// Tests of tools/check-record.mjs through tools/git-hooks/commit-msg, with real `git commit` in a throwaway repository
// (node --test tools/check-record.test.mjs).
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, appendFileSync, rmSync, readFileSync, chmodSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { execFileSync, spawnSync } from 'node:child_process';
import { isWorkResult, optedOut } from './check-record.mjs';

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

test('the shared rule: which paths are work-result documents', () => {
  for (const f of ['docs/x/KIT-STATE.md', 'research-tree/build/RUN-REPORT-2026-12-04.md', 'docs/program/hypotheses/A-HYPOTHESIS-2026-12-02.md'])
    assert.equal(isWorkResult(f), true, f);
  for (const f of ['docs/x/README.md', 'research-tree/build/briefs/X-PLAN.md', 'docs/x/A-PLAN.notes.md', 'library/AUDIT-REPORT.md',
    'docs/program/evidence/x/STATE.md', 'recovered/RUN-REPORT.md', 'docs/x/teaching/PLAN.md', 'docs/x/KIT-STATE.txt', 'research-tree/build/library-fix/D.md'])
    assert.equal(isWorkResult(f), false, f);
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
