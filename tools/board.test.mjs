// Tests of tools/board.mjs (audit 2 M04, M07, M10, M12). Run: node --test tools/board.test.mjs
// Each test builds a made-up repository (a library folder with a journal, a board and the reader prefixes) in a temporary folder.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync, appendFileSync, existsSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { buildBoard, updateBoard, checkBoard, startPart, recordsWithWords, firstSentence, namedIn, tableOf, supersededNames, START_CAP, SECTION_CAP, BROAD_LOOKUP, HOOK_LINES } from './board.mjs';

const TOOL = resolve(dirname(fileURLToPath(import.meta.url)), 'board.mjs');
const rec = (id, kind, extra = {}) => JSON.stringify({ id, kind, status: 'measured', claim: `Claim of ${id}. More words follow here.`, date: '2026-12-01', by: id.split('-')[0], ...extra });
const table = (rows = ['| Ask the owner | r58-0001 | Do not |']) => ['## Before you do this, look this up (one record answers it first)', '| You are about to | Look up | In short |', '|---|---|---|', ...rows].join('\n');
const READERS = '# readers\nx[0-9]+\nlc[0-9]+\n';

function fixture(files, { hand = table(), gaps = '# Known gaps\n- nothing\n', readers = READERS } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'board-test-'));
  for (const [rel, lines] of Object.entries(files)) {
    mkdirSync(dirname(join(root, 'library', 'journal', rel)), { recursive: true });
    writeFileSync(join(root, 'library', 'journal', rel), lines.join('\n') + '\n');
  }
  writeFileSync(join(root, 'library', 'INDEX.md'), `# Board\n\n${hand}\n`);
  if (gaps !== null) writeFileSync(join(root, 'library', 'KNOWN-GAPS.md'), gaps);
  if (readers !== null) writeFileSync(join(root, 'library', 'reader-prefixes.txt'), readers);
  return root;
}
const file = (root, rel) => readFileSync(join(root, 'library', 'board', rel), 'utf8');
const jfile = (root, rel) => join(root, 'library', 'journal', rel);
const gone = (root) => rmSync(root, { recursive: true, force: true });

test('the first sentence: an abbreviation or a decimal does not end it, a short one takes the next, a long one is cut at a word', () => {
  assert.equal(firstSentence('The owner ruled. A second sentence.'), 'The owner ruled. A second sentence');
  assert.equal(firstSentence('Use the tool, e.g. the first one, for 1.5 hours at a stretch. Then stop now and go on to the next piece of the work.'), 'Use the tool, e.g. the first one, for 1.5 hours at a stretch');
  assert.equal(firstSentence('Short one. Then stop now and go on to the next piece.'), 'Short one. Then stop now and go on to the next piece');
  assert.equal(firstSentence('No design questions to the owner; derive, compute or measure instead of asking him which option he prefers. More.'), 'No design questions to the owner; derive, compute or measure instead of asking him which option he prefers');
  const long = firstSentence('word '.repeat(80).trim() + '.');
  assert.ok(long.length <= 150 && long.endsWith('…'), long);
  assert.equal(firstSentence('  one\n  two   three  '), 'one two three');
  assert.equal(firstSentence(''), '');
});

test('tableOf takes the rows under "Before you do this" up to the next heading', () => {
  assert.deepEqual(tableOf('# B\n## Before you do this\n| a |\n| b |\n\n## Next\nx'), ['| a |', '| b |']);
  assert.deepEqual(tableOf('# B\nnothing'), []);
});

test('kind sections: current records of sessions, newest first, from the first sentence; a superseded record and a reader-written one are left out', () => {
  const root = fixture({
    '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling', { date: '2026-11-30' }), rec('r58-0002', 'ruling', { date: '2026-12-01' }), rec('r58-0003', 'ruling', { date: '2026-12-02', supersedes: ['r58-0001'] }), rec('r58-0100', 'fact')],
    '2026-12-02/lc1.jsonl': [rec('lc1-0001', 'ruling')],
    '2026-12-02/x01.jsonl': [rec('x01-0300', 'result')],
  });
  try {
    const r = updateBoard(root);
    assert.equal(r.ok, true, r.error);
    const rulings = file(root, 'rulings.md');
    assert.ok(rulings.indexOf('r58-0003') < rulings.indexOf('r58-0002'), 'newest first');
    assert.match(rulings, /- r58-0002 \[measured\] 2026-12-01 Claim of r58-0002\. More words follow here\n/);
    assert.ok(!/r58-0001/.test(rulings), 'superseded');
    assert.ok(!/lc1-0001/.test(rulings), 'read from a document');
    assert.match(file(root, 'facts.md'), /r58-0100/);
    assert.ok(!existsSync(join(root, 'library', 'board', 'results.md')), 'no result of a session, no file');
    assert.match(file(root, 'files.md'), /`2026-12-02\/x01\.jsonl` \| 1 \|/);
  } finally { gone(root); }
});

test('open tasks: a closing record closes them (closes, supersedes, an adjudication for a proposal); NEXT is the newest open task of a session; a task read from a document is listed after, marked, and is never NEXT', () => {
  const root = fixture({
    '2026-12-01/r58.jsonl': [
      rec('r58-0500', 'open', { date: '2026-11-20' }), rec('r58-0501', 'open', { date: '2026-11-25' }), rec('r58-0502', 'open', { date: '2026-11-26' }),
      rec('r58-0503', 'open', { date: '2026-11-27', claim: 'proposed correction of z-0001: wrong.' }), rec('r58-0800', 'adjudication', { see: ['r58-0503'] }),
      rec('r58-0100', 'fact', { closes: ['r58-0502'] }), rec('r58-0504', 'open', { date: '2026-11-28' }), rec('r58-0505', 'open', { date: '2026-11-29', supersedes: ['r58-0504'] }),
    ],
    '2026-12-03/lc1.jsonl': [rec('lc1-0500', 'open', { date: '2026-12-03' })],
  });
  try {
    updateBoard(root);
    const open = file(root, 'open.md');
    const ids = [...open.matchAll(/^- (\S+) /gm)].map((m) => m[1]);
    assert.deepEqual(ids, ['r58-0505', 'r58-0501', 'r58-0500', 'lc1-0500'], 'closed: 0502 (closes), 0503 (adjudication), 0504 (superseded)');
    assert.match(open, /- lc1-0500 \[measured\] 2026-12-03 \[read from a document\] /);
    const s = file(root, 'START.md');
    assert.match(s, /^0\. NEXT r58-0505 \[open\] 2026-11-29 /m);
    assert.match(s, /\(3 open tasks of sessions and 1 read from documents that no later record closes/);
    // the check's own test: NEXT is open
    assert.equal(startPart(root).next, 'r58-0505');
    // closing it moves NEXT
    appendFileSync(jfile(root, '2026-12-01/r58.jsonl'), rec('r58-0101', 'fact', { closes: ['r58-0505'] }) + '\n');
    updateBoard(root);
    assert.equal(startPart(root).next, 'r58-0501');
    // a closing record that is itself superseded closes nothing
    appendFileSync(jfile(root, '2026-12-01/r58.jsonl'), rec('r58-0102', 'fact', { supersedes: ['r58-0101'] }) + '\n');
    assert.equal(startPart(root).next, 'r58-0505');
  } finally { gone(root); }
});

test('no open task of a session: NEXT says so', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] });
  try {
    updateBoard(root);
    assert.match(file(root, 'START.md'), /^0\. NEXT \(no open task of a session/m);
  } finally { gone(root); }
});

test('the start part: the table plus the newest rulings and NEXT fit the cap; a long table leaves room for fewer rulings; a table over the cap is a problem', () => {
  const files = { '2026-12-01/r58.jsonl': Array.from({ length: 60 }, (_, i) => rec(`r58-${String(i + 1).padStart(4, '0')}`, 'ruling', { date: `2026-12-${String(1 + (i % 28)).padStart(2, '0')}` })) };
  const root = fixture(files);
  try {
    const a = startPart(root);
    assert.ok(a.bytes <= START_CAP, `${a.bytes}`);
    assert.ok(a.rulingsShown >= 20, `${a.rulingsShown}`);
    assert.equal(START_CAP, BROAD_LOOKUP - HOOK_LINES);
    assert.equal(checkBoard(root).start.rulingsShown, a.rulingsShown);
    writeFileSync(join(root, 'library', 'INDEX.md'), '# B\n\n' + table(Array.from({ length: 40 }, (_, i) => `| Row ${i} | r58-0001 | ${'word '.repeat(32).trim()} |`)) + '\n');
    const b = startPart(root);
    assert.ok(b.bytes <= START_CAP && b.rulingsShown < a.rulingsShown && b.rulingsShown > 0, `${b.rulingsShown} of ${a.rulingsShown}`);
    writeFileSync(join(root, 'library', 'INDEX.md'), '# B\n\n' + table(Array.from({ length: 60 }, (_, i) => `| Row ${i} | r58-0001 | ${'word '.repeat(32).trim()} |`)) + '\n');
    updateBoard(root);
    const c = checkBoard(root);
    assert.equal(c.ok, false);
    assert.match(c.problems.join('\n'), /the start part is [\d,]+ bytes .*over its cap of 10,704/);
  } finally { gone(root); }
});

test('pages: a long section goes on to the next page, every file stays within one section, and a page that is no longer needed is removed', () => {
  const claim = 'A ruling with a first sentence that runs on to a fair length so that the lines are long enough to fill pages quickly, yes ' + 'x'.repeat(40);
  const files = { '2026-12-01/r58.jsonl': Array.from({ length: 200 }, (_, i) => rec(`r58-${String(i + 1).padStart(4, '0')}`, 'ruling', { claim })) };
  const root = fixture(files);
  try {
    updateBoard(root);
    const names = readdirSync(join(root, 'library', 'board')).filter((n) => /^rulings/.test(n)).sort();
    assert.ok(names.length >= 2, names.join());
    for (const n of readdirSync(join(root, 'library', 'board'))) assert.ok(Buffer.byteLength(file(root, n)) <= SECTION_CAP, `${n} is over the section cap`);
    assert.match(file(root, 'rulings.md'), /page 1 of \d/);
    assert.match(file(root, 'rulings-2.md'), /page 2 of \d/);
    // fewer records: the second page goes
    writeFileSync(jfile(root, '2026-12-01/r58.jsonl'), files['2026-12-01/r58.jsonl'].slice(0, 20).join('\n') + '\n');
    const r = updateBoard(root);
    assert.ok(r.wrote.some((w) => /rulings-2\.md \(removed\)/.test(w)), r.wrote.join());
    assert.ok(!existsSync(join(root, 'library', 'board', 'rulings-2.md')));
    assert.equal(checkBoard(root).ok, true);
  } finally { gone(root); }
});

test('check: a hand-written line that names a superseded record is refused, and naming its successor passes (INDEX.md and KNOWN-GAPS.md)', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling'), rec('r58-0002', 'ruling', { supersedes: ['r58-0001'] })] },
    { hand: table(['| Ask | r58-0001 | Do not |']), gaps: '# Gaps\n- a run r58-0001 to r58-0002 and more\n- also z-0009 that is no record\n' });
  try {
    updateBoard(root);
    const c = checkBoard(root);
    assert.equal(c.ok, false);
    const text = c.problems.join('\n');
    assert.match(text, /library\/INDEX\.md line \d+ names r58-0001, which r58-0002 supersedes: name r58-0002/);
    assert.match(text, /library\/KNOWN-GAPS\.md line 2 names r58-0001/);
    assert.ok(!/z-0009/.test(text));
    writeFileSync(join(root, 'library', 'INDEX.md'), `# B\n\n${table(['| Ask | r58-0002 | Do not |'])}\n`);
    writeFileSync(join(root, 'library', 'KNOWN-GAPS.md'), '# Gaps\n- a record r58-0002\n');
    updateBoard(root);
    assert.equal(checkBoard(root).ok, true, checkBoard(root).problems.join('\n'));
    assert.deepEqual(supersededNames({ x: 'r58-0001' }, { superseded: new Map([['r58-0001', ['r58-0002']]]) }), [{ file: 'x', line: 1, id: 'r58-0001', by: 'r58-0002' }]);
  } finally { gone(root); }
});

test('update is idempotent; check is stale after an append, missing in a fresh checkout, and current after an update; the hand-written files are never changed', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] });
  try {
    const c0 = checkBoard(root);
    assert.equal(c0.ok, false);
    assert.match(c0.problems[0], /missing/);
    assert.ok(updateBoard(root).wrote.includes('library/board/START.md'));
    assert.equal(checkBoard(root).ok, true);
    assert.deepEqual(updateBoard(root).wrote, [], 'nothing to change the second time');
    const hand = [readFileSync(join(root, 'library', 'INDEX.md'), 'utf8'), readFileSync(join(root, 'library', 'KNOWN-GAPS.md'), 'utf8')];
    appendFileSync(jfile(root, '2026-12-01/r58.jsonl'), rec('r58-0002', 'ruling') + '\n');
    const c = checkBoard(root);
    assert.equal(c.ok, false);
    assert.match(c.problems[0], /not current: .*stale/);
    assert.equal(updateBoard(root).ok, true);
    assert.equal(checkBoard(root).ok, true);
    assert.match(file(root, 'rulings.md'), /r58-0002/);
    assert.deepEqual([readFileSync(join(root, 'library', 'INDEX.md'), 'utf8'), readFileSync(join(root, 'library', 'KNOWN-GAPS.md'), 'utf8')], hand);
  } finally { gone(root); }
});

test('a board with no look-up table, or with no INDEX.md, is a problem to report; the build still works; no reader-prefixes file marks nothing', () => {
  const root = fixture({ '2026-12-01/lc1.jsonl': [rec('lc1-0001', 'fact')] }, { hand: 'no table here', readers: null });
  try {
    assert.equal(updateBoard(root).ok, true);
    assert.match(checkBoard(root).problems.join('\n'), /no look-up table/);
    assert.match(file(root, 'facts.md'), /lc1-0001/, 'with no prefix list nothing is reader-written');
    rmSync(join(root, 'library', 'INDEX.md'));
    assert.match(checkBoard(root).problems.join('\n'), /INDEX\.md is missing/);
  } finally { gone(root); }
});

test('records whose words are on the board: a new ruling is counted, a closed task is not, readers apart', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling'), rec('r58-0500', 'open'), rec('r58-0501', 'open', { closes: ['r58-0500'] })], '2026-12-02/lc1.jsonl': [rec('lc1-0001', 'fact'), rec('lc1-0500', 'open')] });
  try {
    updateBoard(root);
    const w = recordsWithWords(root);
    assert.equal(w.closedTasks, 1);
    assert.equal(w.sessions.total, 2); assert.equal(w.sessions.withWords, 2);
    assert.equal(w.readers.total, 2); assert.equal(w.readers.withWords, 1, 'only its open task');
    assert.equal(w.all.total, 4);
    appendFileSync(jfile(root, '2026-12-01/r58.jsonl'), rec('r58-0002', 'ruling', { claim: 'The owner ruled on the zebra crossing. Detail.' }) + '\n');
    updateBoard(root);
    const w2 = recordsWithWords(root);
    assert.equal(w2.sessions.total, 3); assert.equal(w2.sessions.withWords, 3);
    assert.match(file(root, 'rulings.md'), /r58-0002 \[measured\] 2026-12-01 The owner ruled on the zebra crossing/);
    assert.match(file(root, 'START.md'), /The owner ruled on the zebra crossing/);
    // a line that names the id but not its words does not count
    writeFileSync(join(root, 'library', 'KNOWN-GAPS.md'), '- r58-0001 something else entirely\n');
    const b = buildBoard(root);
    b.files.delete('library/board/rulings.md'); b.files.delete('library/board/START.md');
    assert.equal(recordsWithWords(root, b).sessions.withWords, 1, 'the two rulings are on no line with their words now; only the open task r58-0501 is');
  } finally { gone(root); }
});

test('the command line: --check exits 1 on a missing board and 0 on a current one and prints bytes; --root points at another checkout; --print lists the files', () => {
  const root = fixture({ '2026-12-01/r58.jsonl': [rec('r58-0001', 'ruling')] });
  try {
    const run = (...a) => spawnSync(process.execPath, [TOOL, '--root', root, ...a], { encoding: 'utf8' });
    assert.equal(run('--check').status, 1);
    assert.match(run('--check').stdout, /not current/);
    assert.equal(run().status, 0);
    const ok = run('--check');
    assert.equal(ok.status, 0);
    assert.match(ok.stdout, /board: current \(start part [\d,]+ of 10,704 bytes: table [\d,]+, 1 newest rulings and NEXT/);
    assert.match(ok.stdout, /records whose words are on the board: 1 of 1 current records of sessions/);
    assert.equal(run('--check', '--cap', '100').status, 1, 'a smaller cap is held');
    const p = run('--print').stdout;
    assert.match(p, /library\/board\/START\.md +\d+ bytes/);
    assert.match(p, /library\/board\/rulings\.md/);
  } finally { gone(root); }
});

test('namedIn still reads ids and runs', () => {
  const n = namedIn('see r58-0001 and a-0003 to a-0005, b-0010 to 0012; c-10000');
  for (const id of ['r58-0001', 'a-0003', 'a-0004', 'a-0005', 'b-0010', 'b-0011', 'b-0012', 'c-10000']) assert.ok(n.has(id), id);
});

test('this repository: the board builds, the start part holds its cap, no reader-written record is in a kind section, no hand-written line names a superseded record', () => {
  const top = resolve(dirname(TOOL), '..');
  const b = buildBoard(top);
  assert.ok(b.journal.records.length > 4000);
  assert.ok(b.start.bytes <= START_CAP, `${b.start.bytes}`);
  assert.ok(b.start.rulingsShown >= 5, `${b.start.rulingsShown} newest rulings`);
  assert.ok(b.start.next && b.view.ts.isOpen(b.start.next));
  assert.ok(!/x\d+-\d{4}/.test(b.files.get('library/board/rulings.md') || ''));
  assert.deepEqual(supersededNames(b.handText, b.view.ts), []);
  for (const [rel, text] of b.files) assert.ok(Buffer.byteLength(text) <= SECTION_CAP, rel);
});
