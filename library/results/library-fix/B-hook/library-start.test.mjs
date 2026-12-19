// Tests of the library start hook (version 1, 2026-12-04). Run: node --test .claude/hooks/library-start.test.mjs
// (this file sits beside library-start.mjs). The pure function startText is imported; the hook itself is also run as
// the app runs it, in a made-up repository that holds a copy of it and a copy of the real board.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

process.env.LIBRARY_START_AS_MODULE = '1';
const { LIBRARY_START_AS_MODULE: _drop, ...CLEAN_ENV } = process.env; // what the app gives the hook: no such variable
const here = dirname(fileURLToPath(import.meta.url));
const HOOK = join(here, 'library-start.mjs');
const { startText, untrackedJournal, MAX } = await import('./library-start.mjs');

// the real board: the nearest library/INDEX.md above this file
let up = here;
while (!existsSync(join(up, 'library', 'INDEX.md')) && dirname(up) !== up) up = dirname(up);
const REAL_BOARD = join(up, 'library', 'INDEX.md');

const row = (a, b, c) => `| ${a} | ${b} | ${c} |`;
const board = (rows, next = '0. NEXT r57-0533 [open] The owner\'s word on the plan.') => [
  '# Board', 'x', '## Before you do this, look this up (one record answers it first)', '| You are about to | Look up | In short |', '|---|---|---|', ...rows,
  '## The owner\'s rulings', '- r57-0001 [owner] ...', '## Open', next, '   - r57-0531 [open] a sub-item'];

test('a small board: the table, the next task, the finishing-work line; nothing cut, nothing shortened', () => {
  const { text, cap } = startText(board([row('Ask the owner', 'r57-0001', 'Do not')]), 'startup');
  assert.equal(cap, null);
  assert.match(text, /look this up[\s\S]*Ask the owner \| r57-0001 \| Do not[\s\S]*Next open task on the board: NEXT r57-0533/);
  assert.match(text, /add its results as records/);
  assert.match(text, /library\/README\.md rule 4/);
  assert.ok(!/\(cut|shortened|left out/.test(text));
  assert.ok(!/r57-0531/.test(text), 'only the NEXT line, not its sub-items');
});

test('over the limit: every row stays, only the "In short" cells are shortened, the NEXT task is whole', () => {
  const rows = Array.from({ length: 44 }, (_, i) => row(`Do thing number ${i}`, `r57-${String(i + 1).padStart(4, '0')}, t8-0${100 + i}`, 'word '.repeat(60).trim()));
  const next = '0. NEXT r57-0533 [open] ' + 'a long task '.repeat(30).trim();
  const { text, cap } = startText(board(rows, next), 'startup');
  assert.ok(text.length <= MAX, `${text.length} characters`);
  assert.ok(cap > 20 && cap < 300, `cap ${cap}`);
  for (let i = 0; i < 44; i++) assert.ok(text.includes(`Do thing number ${i} | r57-${String(i + 1).padStart(4, '0')}, t8-0${100 + i} |`), `row ${i}`);
  assert.ok(text.includes(next.replace(/^\d+\.\s+/, '')), 'the NEXT task is whole');
  assert.match(text, /shortened here to \d+ characters/);
  assert.ok(!/\(cut/.test(text));
  assert.ok(text.indexOf('Next open task') > text.lastIndexOf('Do thing number 43'), 'the NEXT task comes after the table, as version 0 had it');
});

test('a table that cannot fit even without its third column loses its last rows, not the NEXT task', () => {
  const rows = Array.from({ length: 300 }, (_, i) => row(`A row about something that is asked ${i}`, `r57-${String(i + 1).padStart(4, '0')}, r57-${String(i + 400).padStart(4, '0')}`, 'x'));
  const { text } = startText(board(rows), 'startup');
  assert.ok(text.length <= MAX, `${text.length} characters`);
  assert.match(text, /last \d+ rows of the table are left out/);
  assert.match(text, /Next open task on the board: NEXT r57-0533/);
  assert.ok(text.includes('A row about something that is asked 0 |'));
});

test('journal files git does not track are named, six at most, with the count of the rest', () => {
  const b = board([row('a', 'r57-0001', 'b')]);
  assert.ok(!/does not track/.test(startText(b, 'startup', []).text));
  const three = startText(b, 'startup', ['2026-12-01/kd1.jsonl', '2026-12-01/fp1.jsonl', '2026-12-02/r58.jsonl']).text;
  assert.match(three, /does not track yet[^\n]*2026-12-01\/kd1\.jsonl, 2026-12-01\/fp1\.jsonl, 2026-12-02\/r58\.jsonl\./);
  const nine = startText(b, 'startup', Array.from({ length: 9 }, (_, i) => `2026-12-01/w${i}.jsonl`)).text;
  assert.match(nine, /w5\.jsonl and 3 more/);
});

test('after a compaction the text says so; no board table or no NEXT line is said plainly', () => {
  assert.match(startText(board([row('a', 'r57-0001', 'b')]), 'compact').text, /just compacted/);
  const r = startText(['# Board', 'nothing here'], 'startup').text;
  assert.match(r, /look-up table was not found/);
  assert.match(r, /no line marked NEXT/);
});

test('untrackedJournal: only journal files git does not track', () => {
  const root = mkdtempSync(join(tmpdir(), 'ls-test-'));
  try {
    const git = (...a) => spawnSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.invalid', '-c', 'core.hooksPath=', '-C', root, ...a], { encoding: 'utf8', env: CLEAN_ENV });
    mkdirSync(join(root, 'library', 'journal', '2026-12-01'), { recursive: true });
    writeFileSync(join(root, 'library', 'journal', '2026-12-01', 'a.jsonl'), '{}\n');
    writeFileSync(join(root, 'notes.md'), 'n\n');
    assert.equal(git('init', '-q').status, 0);
    git('add', '-A'); git('commit', '-q', '--no-verify', '-m', 'fixture');
    writeFileSync(join(root, 'library', 'journal', '2026-12-01', 'b.jsonl'), '{}\n');
    writeFileSync(join(root, 'library', 'new.md'), 'n\n');
    assert.deepEqual(untrackedJournal(root), ['2026-12-01/b.jsonl']);
    assert.deepEqual(untrackedJournal(join(root, 'no-such-folder')), []);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('the hook as the app runs it: JSON out, the real board carried whole, under the limit, no cut', () => {
  const root = mkdtempSync(join(tmpdir(), 'ls-run-'));
  try {
    mkdirSync(join(root, '.claude', 'hooks'), { recursive: true });
    mkdirSync(join(root, 'library'), { recursive: true });
    copyFileSync(HOOK, join(root, '.claude', 'hooks', 'library-start.mjs'));
    copyFileSync(REAL_BOARD, join(root, 'library', 'INDEX.md'));
    for (const source of ['startup', 'compact']) {
      const r = spawnSync(process.execPath, [join(root, '.claude', 'hooks', 'library-start.mjs')], { input: JSON.stringify({ hook_event_name: 'SessionStart', source }), encoding: 'utf8', env: CLEAN_ENV });
      assert.equal(r.status, 0, r.stderr);
      const ctx = JSON.parse(r.stdout).hookSpecificOutput.additionalContext;
      assert.ok(ctx.length <= MAX, `${source}: ${ctx.length} characters`);
      assert.ok(!/\(cut/.test(ctx), `${source}: a cut line`);
      assert.match(ctx, /Next open task on the board: NEXT /);
      const lines = readFileSync(REAL_BOARD, 'utf8').split(/\r?\n/);
      const t0 = lines.findIndex((l) => /^## Before you do this/.test(l));
      const t1 = lines.findIndex((l, i) => i > t0 && /^## /.test(l));
      const dataRows = lines.slice(t0 + 3, t1).filter((l) => /^\|/.test(l));
      for (const l of dataRows) {
        const [a, b] = l.replace(/^\|\s?/, '').split(/\s\|\s/);
        assert.ok(ctx.includes(`| ${a} | ${b} |`), `${source}: the row "${a.slice(0, 50)}" is missing or changed`);
      }
    }
    assert.ok(existsSync(join(root, '.claude', 'logs', 'library-start.jsonl')), 'the hook logs each start');
    const bad = spawnSync(process.execPath, [join(root, '.claude', 'hooks', 'library-start.mjs')], { input: 'not json', encoding: 'utf8', env: CLEAN_ENV });
    assert.equal(bad.status, 0);
    assert.ok(JSON.parse(bad.stdout).hookSpecificOutput.additionalContext.length > 100);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('the hook with no board prints a one-line pointer and exits 0', () => {
  const root = mkdtempSync(join(tmpdir(), 'ls-none-'));
  try {
    mkdirSync(join(root, '.claude', 'hooks'), { recursive: true });
    copyFileSync(HOOK, join(root, '.claude', 'hooks', 'library-start.mjs'));
    const r = spawnSync(process.execPath, [join(root, '.claude', 'hooks', 'library-start.mjs')], { input: '{}', encoding: 'utf8', env: CLEAN_ENV });
    assert.equal(r.status, 0);
    assert.match(JSON.parse(r.stdout).hookSpecificOutput.additionalContext, /could not read it/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
