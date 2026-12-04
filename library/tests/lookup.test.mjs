// Tests of library/lookup.sh (round 2, R4: audit-2 M08, M10, M06). Run: node --test library/tests/lookup.test.mjs
// Two kinds. Fixture tests copy lookup.sh into a temporary library with a small journal, so each rule is checked on
// records written for it. Real-journal tests run the audit's own cases against the journal as it stands; they check
// that lookup searched (it does not say "not recorded: no record with id"), not the number of hits, which grows.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, copyFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { run as recall } from './recall-test-5.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const bash = (args, cwd = root, env = {}) => spawnSync('bash', args, { cwd, encoding: 'utf8', maxBuffer: 1 << 26, env: { ...process.env, ...env } });
const rec = (id, kind, claim, extra = {}) => JSON.stringify({ id, kind, status: 'observed', claim, ...extra, date: extra.date || '2026-12-01', by: id.split('-')[0] });

// A temporary library: lookup.sh, reader-prefixes.txt (unless readers === null), a journal and an empty catalogue.
function fixture(records, { readers = 'x[0-9]+\nlc[0-9]+\nlb[0-9]+\nld[0-9]+\n' } = {}) {
  const base = mkdtempSync(join(tmpdir(), 'lookup-test-'));
  const lib = join(base, 'library');
  mkdirSync(join(lib, 'journal', '2026-12-01'), { recursive: true });
  copyFileSync(join(root, 'library', 'lookup.sh'), join(lib, 'lookup.sh'));
  if (readers !== null) writeFileSync(join(lib, 'reader-prefixes.txt'), readers);
  writeFileSync(join(lib, 'journal', '2026-12-01', 'f.jsonl'), records.join('\n') + '\n');
  writeFileSync(join(base, 'catalogue.tsv'), '# empty catalogue\n');
  const look = (...a) => {
    const r = bash([join(lib, 'lookup.sh'), ...a], base, { LIBRARY_CATALOGUE: join(base, 'catalogue.tsv') });
    return { out: r.stdout.trimEnd(), err: r.stderr, rc: r.status, lines: r.stdout.trimEnd().split('\n') };
  };
  return { look, done: () => rmSync(base, { recursive: true, force: true }) };
}
const ids = (lines) => lines.filter((l) => /^[A-Za-z0-9]+-\d+ \|/.test(l)).map((l) => l.split(' |')[0]);

// ---- M08: a word shaped like an id that matches no id is searched as a word
test('M08 an id-shaped word that is no id is searched as a word', () => {
  const f = fixture([
    rec('r1-0001', 'fact', 'RFC 2698 marks a packet green only if both buckets cover its size.'),
    rec('r1-0002', 'fact', 'The checks C-006 and U-01 failed at the gate; FM-06 is the loop check.'),
    rec('r1-0003', 'result', 'The study ran on gpt-5-mini and on gpt 5 alike.'),
    rec('r1-0004', 'fact', 'A figure of 429 dollars.'),
  ]);
  try {
    for (const [w, id] of [['2698', 'r1-0001'], ['C-006', 'r1-0002'], ['U-01', 'r1-0002'], ['FM-06', 'r1-0002'], ['gpt-5', 'r1-0003'], ['429', 'r1-0004']]) {
      const r = f.look(w);
      assert.equal(r.rc, 0, `${w}: ${r.out}`);
      assert.ok(ids(r.lines).includes(id), `${w} finds ${id}: ${r.out}`);
    }
    // an id that exists is still looked up as an id
    const r = f.look('r1-0001');
    assert.equal(r.lines.length, 1);
    assert.match(r.lines[0], /^r1-0001 \| fact \| observed \| RFC 2698/);
    // and a word that is nowhere, id-shaped or not, is "not recorded"
    assert.match(f.look('7777').out, /^not recorded: no record holds "7777"/);
    assert.equal(f.look('7777').rc, 1);
  } finally { f.done(); }
});

test('M08 the audit\'s words are searched in the real journal, not refused as ids', () => {
  for (const w of ['2698', 'C-006', 'FM-06', 'U-01', 'gpt-5', '429']) {
    const r = bash(['library/lookup.sh', w]);
    assert.doesNotMatch(r.stdout, /no record with id/, w);
    assert.equal(r.status, 0, `${w} finds a record: ${r.stdout.slice(0, 200)}`);
  }
  // the records that hold the names of the checks and units
  assert.match(bash(['library/lookup.sh', 'C-006']).stdout, /^lc4-0101 \|/m);
  assert.match(bash(['library/lookup.sh', 'U-01']).stdout, /^lc5-0404 \|/m);
  // a number nowhere in a record is not recorded, with the honest wording
  const r = bash(['library/lookup.sh', '869']);
  assert.doesNotMatch(r.stdout, /no record with id/);
});

// ---- M08: hyphen, space, underscore and plus are one on both sides
test('M08 spelling is folded: first-page, "first page", first+page and first_page are one word', () => {
  const f = fixture([
    rec('r1-0001', 'fact', 'The first-page audit failed.'),
    rec('r1-0002', 'fact', 'The first page showed three sessions.'),
    rec('r1-0003', 'fact', 'On the first slide the page was empty.'),
    rec('r1-0004', 'fact', 'The B+ tree splits a full node.'),
    rec('r1-0005', 'fact', 'The b-tree merges two nodes.'),
    rec('r1-0006', 'fact', 'A plain B tree is meant.'),
  ]);
  try {
    const set = (...a) => ids(f.look('-n', '0', ...a).lines).sort().join(' ');
    assert.equal(set('first-page'), 'r1-0001 r1-0002');
    assert.equal(set('first page'), 'r1-0001 r1-0002');      // one argument: a phrase
    assert.equal(set('First_Page'), 'r1-0001 r1-0002');
    assert.equal(set('first+page'), 'r1-0001 r1-0002');
    // the two words typed apart are two words: both anywhere in the record
    assert.deepEqual(ids(f.look('-n', '0', 'first', 'page').lines).sort(), ['r1-0001', 'r1-0002', 'r1-0003']);
    assert.equal(set('B+ tree'), 'r1-0004 r1-0005 r1-0006');
    assert.equal(set('b-tree'), 'r1-0004 r1-0005 r1-0006');
    assert.equal(set('b tree'), 'r1-0004 r1-0005 r1-0006');
  } finally { f.done(); }
});

// ---- M08: whole word above inside a word; handles above claim; rulings above other kinds; then date
test('M08 order: whole word, then handles, then rulings, then the newest date', () => {
  const f = fixture([
    rec('r1-0001', 'fact', 'Built for macOS only.', { date: '2026-12-04' }),                                   // inside a word, newest
    rec('r1-0002', 'fact', 'The Mac machine was used.', { date: '2026-12-01' }),                                // whole word, claim
    rec('r1-0003', 'fact', 'Nothing about it in the claim.', { handles: ['mac', 'laptop'], date: '2026-11-20' }), // whole word, handles
    rec('r1-0004', 'fact', 'A mac again.', { date: '2026-12-02' }),                                              // whole word, claim, later
    rec('r1-0005', 'ruling', 'The owner ruled on a mac.', { date: '2026-11-25' }),                               // whole word, claim, ruling
  ]);
  try {
    const r = f.look('-n', '0', 'mac');
    // handles first; then claim matches: the ruling before the facts; then newest first; the match inside a word last
    assert.deepEqual(ids(r.lines), ['r1-0003', 'r1-0005', 'r1-0004', 'r1-0002', 'r1-0001'], r.out);
    // a match inside a word is still found (the audit asks for order, not exclusion)
    assert.ok(ids(r.lines).includes('r1-0001'));
  } finally { f.done(); }
});

test('M08 a whole-word match above one inside a word counts words, not records', () => {
  const f = fixture([
    rec('r1-0001', 'fact', 'The graphs show kitchen work.', { date: '2026-12-04' }),   // "kit" inside kitchen; "graph" inside graphs
    rec('r1-0002', 'fact', 'The kit graph is built.', { date: '2026-12-01' }),          // both whole
  ]);
  try {
    assert.deepEqual(ids(f.look('kit', 'graph').lines), ['r1-0002', 'r1-0001']);
  } finally { f.done(); }
});

// ---- M10: reader-written records, from one list
test('M10 library/reader-prefixes.txt holds the four patterns', () => {
  const lines = readFileSync(join(root, 'library', 'reader-prefixes.txt'), 'utf8').split(/\r?\n/).filter((l) => l.trim() && !l.startsWith('#'));
  assert.deepEqual(lines, ['x[0-9]+', 'lc[0-9]+', 'lb[0-9]+', 'ld[0-9]+']);
});

test('M10 a record of a reader prefix is marked and listed after the top session\'s own', () => {
  const f = fixture([
    rec('lc2-0001', 'ruling', 'The owner ruled on a proof of concept.', { date: '2026-12-04' }),
    rec('r1-0001', 'fact', 'A proof of concept was shown.', { date: '2026-11-01' }),
    rec('x05-0001', 'fact', 'A proof of concept in a paper.', { date: '2026-12-03' }),
    rec('lb1-0001', 'fact', 'A proof of concept backfilled.', { date: '2026-12-04' }),
    rec('ld9-0001', 'fact', 'A proof of concept of depth.', { date: '2026-12-04' }),
    rec('lc10-0001', 'fact', 'A proof of concept in a larger batch.', { date: '2026-12-04' }),
    rec('lf-0001', 'fact', 'A proof of concept of a fixing session.', { date: '2026-12-04' }),
  ]);
  try {
    const r = f.look('-n', '0', 'proof of concept');
    const recs = r.lines.filter((l) => /^[A-Za-z0-9]+-\d+ \|/.test(l));
    const marked = (id) => /\[read from a document\]/.test(recs.find((l) => l.startsWith(id + ' |')) || '');
    for (const id of ['lc2-0001', 'x05-0001', 'lb1-0001', 'ld9-0001', 'lc10-0001']) assert.ok(marked(id), `${id} is marked`);
    for (const id of ['r1-0001', 'lf-0001']) assert.ok(!marked(id), `${id} is not marked`);
    // no reader record stands among the top session's own: every unmarked line comes before every marked one
    const flags = recs.map((l) => /\[read from a document\]/.test(l));
    assert.ok(flags.indexOf(true) > flags.lastIndexOf(false), r.out);
    assert.match(r.lines[0], /^# 2 current records of the top session and its child sessions, then 5 records read from documents/);
    // the id lookup marks the same
    assert.match(f.look('lc2-0001').out, /^lc2-0001 \| ruling \| observed \| \[read from a document\] The owner ruled/);
    assert.doesNotMatch(f.look('r1-0001').out, /read from a document/);
  } finally { f.done(); }
});

test('M10 with no reader-prefixes file nothing is marked, and lookup says so on stderr', () => {
  const f = fixture([rec('lc2-0001', 'fact', 'A proof of concept.')], { readers: null });
  try {
    const r = f.look('proof');
    assert.doesNotMatch(r.out, /read from a document/);
    assert.match(r.err, /reader-prefixes\.txt is missing/);
  } finally { f.done(); }
});

test('M10 in the real journal proof of concept marks lc2-0001 as read from a document', () => {
  const r = bash(['library/lookup.sh', 'proof', 'of', 'concept']);
  const line = r.stdout.split('\n').find((l) => l.startsWith('lc2-0001 |'));
  assert.ok(line, 'lc2-0001 is listed');
  assert.match(line, /\[read from a document\]/);
  // no marked record stands before an unmarked one
  const recs = r.stdout.split('\n').filter((l) => /^[A-Za-z0-9]+-\d+ \|/.test(l)).map((l) => /\[read from a document\]/.test(l));
  assert.ok(recs.indexOf(true) > recs.lastIndexOf(false) || !recs.includes(false));
  assert.equal(readFileSync(join(root, 'library', 'lookup.sh'), 'utf8').includes('x[0-9]'), false, 'lookup keeps no list of its own');
});

// ---- M06: an open task closed by a current record's "closes" field
test('M06 an open task that a current record closes is marked closed', () => {
  const f = fixture([
    rec('r1-0100', 'open', 'Decide the width of the gate.'),
    rec('r1-0101', 'open', 'Decide the colour of the gate.'),
    rec('r1-0102', 'open', 'Decide the height of the gate.'),
    rec('r1-0103', 'fact', 'The gate is open.'),                                          // not an open task, named in closes below
    rec('lb1-0001', 'result', 'The width of the gate was decided: two metres.', { closes: ['r1-0100', 'r1-0103'] }),
    rec('lb1-0002', 'result', 'The height of the gate was decided.', { closes: ['r1-0102'] }),
    rec('lb1-0003', 'result', 'Correction: the height of the gate was not decided.', { supersedes: ['lb1-0002'] }),
  ]);
  try {
    const r = f.look('-n', '0', 'gate');
    const line = (id) => r.lines.find((l) => l.startsWith(id + ' |')) || '';
    assert.match(line('r1-0100'), /^r1-0100 \| open \| observed \| \[CLOSED by lb1-0001\] Decide the width/);
    assert.doesNotMatch(line('r1-0101'), /CLOSED/);                                       // nobody closes it
    assert.doesNotMatch(line('r1-0102'), /CLOSED/);                                       // its closing record is superseded
    assert.doesNotMatch(line('r1-0103'), /CLOSED/);                                       // not an open task: no mark
    // the id lookup marks it too
    assert.match(f.look('r1-0100').out, /^r1-0100 \| open \| observed \| \[CLOSED by lb1-0001\] Decide the width/);
    assert.doesNotMatch(f.look('r1-0101').out, /CLOSED/);
    // a closing record of a reader prefix keeps its own mark; a closed task read from a document carries both
    const g = fixture([rec('lc1-0001', 'open', 'Decide the lane count.'), rec('r1-0001', 'result', 'The lane count was decided.', { closes: ['lc1-0001'] })]);
    try { assert.match(g.look('lane').out, /^lc1-0001 \| open \| observed \| \[CLOSED by r1-0001\] \[read from a document\] Decide/m); } finally { g.done(); }
  } finally { f.done(); }
});

// ---- the real library: recall test 5 and the shape of the output
test('recall test 5 still answers at least 9 of 10 questions from the first ten lines', () => {
  const rows = recall();
  const n = rows.filter((r) => r.found).length;
  assert.ok(n >= 9, `${n} of ${rows.length}: ${rows.filter((r) => !r.found).map((r) => r.q).join(' / ')}`);
});

test('lookup stays without Node at run time (the catalogue builder is optional)', () => {
  const src = readFileSync(join(root, 'library', 'lookup.sh'), 'utf8');
  assert.ok(!/node\s+-e|node\s+<</.test(src));
  assert.match(src, /command -v node/);
});
