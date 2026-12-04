// Tests of tools/board.mjs. Run: node --test tools/board.test.mjs
// Each test builds a made-up repository (a library folder with a journal and a board) in a temporary folder.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync, appendFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { buildBoard, updateBoard, checkBoard, runsOf, namedIn, BEGIN, END } from './board.mjs';

const TOOL = resolve(dirname(fileURLToPath(import.meta.url)), 'board.mjs');
const rec = (id, kind, extra = {}) => JSON.stringify({ id, kind, status: 'measured', claim: `claim of ${id}`, date: '2026-12-01', by: id.split('-')[0], ...extra });

function fixture(files, board) {
  const root = mkdtempSync(join(tmpdir(), 'board-test-'));
  for (const [rel, lines] of Object.entries(files)) {
    mkdirSync(dirname(join(root, 'library', 'journal', rel)), { recursive: true });
    writeFileSync(join(root, 'library', 'journal', rel), lines.join('\n') + '\n');
  }
  writeFileSync(join(root, 'library', 'INDEX.md'), board);
  return root;
}
const BOARD = (hand) => ['# Board', hand, '## Journal files', BEGIN, END, '## Known gaps', ''].join('\n');
const blockOf = (root) => /board:generated:begin[^\n]*\n([\s\S]*?)<!-- board:generated:end/.exec(readFileSync(join(root, 'library', 'INDEX.md'), 'utf8'))[1];

test('runs: consecutive numbers join, a pair stays a pair, ids keep their width', () => {
  assert.equal(runsOf([1, 2, 3, 5, 7, 8], 'r58'), 'r58-0001 to r58-0003, r58-0005, r58-0007, r58-0008');
  assert.equal(runsOf([99998, 99999, 100000], 'z'), 'z-99998 to z-100000');
});

test('named: an id, a run with and without the prefix repeated, ids of five digits', () => {
  const n = namedIn('see r58-0001 and a-0003 to a-0005, b-0010 to 0012; c-10000');
  for (const id of ['r58-0001', 'a-0003', 'a-0004', 'a-0005', 'b-0010', 'b-0011', 'b-0012', 'c-10000']) assert.ok(n.has(id), id);
  assert.ok(!n.has('a-0006'));
});

test('the block lists the current records of sessions no hand-written line names, by kind, as runs', () => {
  const root = fixture({
    '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling'), rec('r58-0002', 'ruling'), rec('r58-0003', 'ruling'), rec('r58-0004', 'ruling'), rec('r58-0100', 'fact', { handles: ['kit', 'tool'] })],
    '2026-12-02/r58.jsonl': [rec('r58-0005', 'ruling'), rec('r58-0006', 'ruling', { supersedes: ['r58-0004'] })],
    '2026-12-02/x01.jsonl': [rec('x01-0300', 'result')],
  }, BOARD('Named by hand: r58-0002 and r58-0100.'));
  try {
    const r = updateBoard(root);
    assert.equal(r.ok, true, r.error);
    const block = blockOf(root);
    assert.match(block, /4 current records/);
    assert.match(block, /- ruling \(4\): r58-0001, r58-0003, r58-0005, r58-0006\n/);
    assert.ok(!/r58-0100/.test(block), 'a record the hand-written part names is not listed');
    assert.ok(!/r58-0004/.test(block), 'a superseded record is not listed');
    assert.ok(!/x01-/.test(block), 'extractor records are not listed');
    const dir = readFileSync(join(root, 'library', 'JOURNAL-FILES.md'), 'utf8');
    assert.match(dir, /`2026-12-01\/r58\.jsonl` \| 5 \(4 current\) \|/);
    assert.match(dir, /`2026-12-02\/x01\.jsonl` \| 1 \|/);
    assert.match(dir, /- `r58`: 2026-12-01 ruling r58-0001, r58-0003/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('a proposal an adjudication closes is not listed; one still open is', () => {
  const root = fixture({
    '2026-12-01/a.jsonl': [rec('a-0300', 'result'), rec('a-0500', 'open', { claim: 'proposed correction of z-0001: wrong', see: ['z-0001'] }), rec('a-0501', 'open', { claim: 'proposed correction of z-0002: wrong' }),
      rec('a-0800', 'adjudication', { see: ['a-0500'] })],
  }, BOARD('x'));
  try {
    assert.equal(updateBoard(root).ok, true);
    const b = blockOf(root);
    assert.match(b, /- open \(1\): a-0501/);
    assert.ok(!/a-0500/.test(b));
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('the block is at most one line per kind, however many writers there are', () => {
  const files = {};
  for (let i = 0; i < 30; i++) files[`2026-12-03/w${i}.jsonl`] = [rec(`w${i}-0001`, 'ruling'), rec(`w${i}-0100`, 'fact')];
  const root = fixture(files, BOARD('x'));
  try {
    assert.equal(updateBoard(root).ok, true);
    const lines = blockOf(root).trim().split('\n');
    assert.equal(lines.length, 3, lines.join('\n')); // the lead line, ruling, fact
    assert.match(lines[1], /^- ruling \(30\): w0-0001, w1-0001/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('update is idempotent, check goes stale after an append and passes after an update', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] }, BOARD('x'));
  try {
    assert.equal(checkBoard(root).ok, false, 'stale before the first update');
    assert.deepEqual(updateBoard(root).wrote.sort(), ['library/INDEX.md', 'library/JOURNAL-FILES.md']);
    assert.equal(checkBoard(root).ok, true);
    assert.deepEqual(updateBoard(root).wrote, [], 'nothing to change the second time');
    appendFileSync(join(root, 'library', 'journal', '2026-12-01', 'r58.jsonl'), rec('r58-0002', 'ruling') + '\n');
    const c = checkBoard(root);
    assert.equal(c.ok, false);
    assert.match(c.problems[0], /stale.*r58-0002/);
    assert.equal(updateBoard(root).ok, true);
    assert.equal(checkBoard(root).ok, true);
    assert.match(blockOf(root), /r58-0001, r58-0002/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('check reports a board over its cap; the hand-written part is never changed', () => {
  const hand = Array.from({ length: 30 }, (_, i) => `line ${i}`).join('\n');
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] }, BOARD(hand));
  try {
    updateBoard(root);
    const before = readFileSync(join(root, 'library', 'INDEX.md'), 'utf8').replace(/<!-- board:generated:begin[\s\S]*<!-- board:generated:end[^\n]*/, '');
    const c = checkBoard(root, 20);
    assert.equal(c.ok, false);
    assert.match(c.problems.join(' '), /over its cap of 20/);
    appendFileSync(join(root, 'library', 'journal', '2026-12-01', 'r58.jsonl'), rec('r58-0002', 'ruling') + '\n');
    updateBoard(root);
    const after = readFileSync(join(root, 'library', 'INDEX.md'), 'utf8').replace(/<!-- board:generated:begin[\s\S]*<!-- board:generated:end[^\n]*/, '');
    assert.equal(after, before);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('a board with no markers is refused, and CRLF line ends are kept', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] }, '# Board\nno markers\n');
  try {
    const r = updateBoard(root);
    assert.equal(r.ok, false);
    assert.match(r.error, /no generated block/);
    writeFileSync(join(root, 'library', 'INDEX.md'), BOARD('x').replace(/\n/g, '\r\n'));
    assert.equal(updateBoard(root).ok, true);
    const text = readFileSync(join(root, 'library', 'INDEX.md'), 'utf8');
    assert.ok(!/[^\r]\n/.test(text), 'every line end is still CRLF');
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('ids of five digits, runs of three, and a line that is no record', () => {
  const root = fixture({ '2026-12-01/big.jsonl': [rec('big-10000', 'ruling'), rec('big-10001', 'ruling'), '{not json'] }, BOARD('x'));
  try {
    const r = updateBoard(root);
    assert.equal(r.ok, true);
    assert.equal(r.bad.length, 1);
    assert.match(blockOf(root), /big-10000, big-10001/);
    appendFileSync(join(root, 'library', 'journal', '2026-12-01', 'big.jsonl'), rec('big-10002', 'ruling') + '\n');
    updateBoard(root);
    assert.match(blockOf(root), /big-10000 to big-10002/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('the command line: --check exits 1 on a stale board and 0 on a current one; --root points at another checkout', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] }, BOARD('x'));
  try {
    const run = (...a) => spawnSync(process.execPath, [TOOL, '--root', root, ...a], { encoding: 'utf8' });
    assert.equal(run('--check').status, 1);
    assert.match(run('--check').stdout, /stale/);
    assert.equal(run().status, 0);
    const ok = run('--check');
    assert.equal(ok.status, 0);
    assert.match(ok.stdout, /current/);
    assert.match(run('--print').stdout, /ruling \(1\): r58-0001/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('buildBoard on this repository does not throw and names no extractor record', () => {
  const b = buildBoard();
  assert.ok(b.journal.records.length > 4000);
  assert.ok(!b.listed.some((r) => /^x\d+$/.test(r.prefix)));
});
