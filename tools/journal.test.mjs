// Tests of tools/journal.mjs and of the commit check's version-3 rules (unit T8-JOURNAL, 2026-11-24, r57-0056).
// Run: node tools/journal.test.mjs. Each case runs the real tool and real `git commit` in throwaway repositories in a
// temporary folder (removed at the end); nothing in this repository is touched.
import { execFileSync, spawnSync, spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, appendFileSync, copyFileSync, rmSync, chmodSync, utimesSync, renameSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { today } from './journal-rules.mjs';
import { BEGIN, END } from './board.mjs';

const tools = dirname(fileURLToPath(import.meta.url));
let pass = 0, fail = 0;
function expect(name, ok, detail = '') { ok ? pass++ : fail++; console.log(`${ok ? 'pass' : 'FAIL'}  ${name}${ok ? '' : '  (' + String(detail).replace(/\s+/g, ' ').slice(0, 300) + ')'}`); }
const tmp = mkdtempSync(join(tmpdir(), 't8-journal-test-'));
const ID = ['-c', 'user.name=t8-test', '-c', 'user.email=t8-test@example.invalid'];
const rec = (o) => JSON.stringify(o);
let n = 0;
function mk() {
  const root = join(tmp, 'r' + (++n));
  const put = (rel, text) => { mkdirSync(dirname(join(root, rel)), { recursive: true }); writeFileSync(join(root, rel), text); };
  const g = (...a) => execFileSync('git', [...ID, ...a], { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  mkdirSync(root);
  g('init', '-q');
  put('library/journal/2026-11-18/r57.jsonl', rec({ id: 'r57-0150', kind: 'fact', status: 'measured', claim: 'old', date: '2026-11-18', by: 'r57' }) + '\n');
  put('library/journal/2026-11-19/r57.jsonl', rec({ id: 'r57-0103', kind: 'fact', status: 'measured', claim: 'crlf file', date: '2026-11-19', by: 'r57' }) + '\r\n');
  for (const f of ['journal.mjs', 'journal-rules.mjs', 'check-commit.mjs']) put('tools/' + f, readFileSync(join(tools, f)));
  put('tools/git-hooks/pre-commit', readFileSync(join(tools, 'git-hooks', 'pre-commit')));
  try { chmodSync(join(root, 'tools/git-hooks/pre-commit'), 0o755); } catch {}
  put('migration/source-manifest.json', '[]'); put('migration/clinic-manifest.json', '{"files":[]}'); put('.gitattributes', '* -text\n');
  g('add', '-A'); g('commit', '-q', '--no-verify', '-m', 'base');
  g('config', 'core.hooksPath', join(root, 'tools', 'git-hooks'));
  const tool = (args, input) => spawnSync('node', ['tools/journal.mjs', ...args], { cwd: root, input: input == null ? '' : input, encoding: 'utf8' });
  const commit = () => { g('add', '-A'); return spawnSync('git', [...ID, 'commit', '-q', '-m', 'x'], { cwd: root, encoding: 'utf8' }); };
  const read = (rel) => readFileSync(join(root, rel), 'utf8');
  return { root, put, g, tool, commit, read };
}
const T = `library/journal/${today()}/r57.jsonl`;
const out = (r) => (r.stdout || '') + (r.stderr || '');
try {
  const a = mk();
  // dry run, then append; ids above every date folder; fields in the README's order
  let r = a.tool([], rec({ claim: 'first', status: 'measured', kind: 'fact', by: 'r57' }));
  expect('dry run prints the next free id over all date folders (r57-0151) and writes nothing', r.status === 0 && /r57-0151/.test(r.stdout) && /dry run/.test(r.stdout) && spawnSync('git', ['status', '--porcelain'], { cwd: a.root, encoding: 'utf8' }).stdout.trim() === '', out(r));
  r = a.tool(['--append'], rec({ claim: 'first', status: 'measured', kind: 'fact', by: 'r57' }));
  expect('--append adds it with fields in order, date and by filled', r.status === 0 && a.read(T).startsWith(`{"id":"r57-0151","kind":"fact","status":"measured","claim":"first","date":"${today()}","by":"r57"}\n`), out(r) + a.read(T));
  r = a.tool(['--append', '--prefix', 'r57'], JSON.stringify([{ kind: 'fact', status: 'observed', claim: 'second' }, { kind: 'mistake', status: 'observed', claim: 'third, see {#1}', see: ['{#1}'] }]));
  expect('a batch: next ids per kind range, and {#1} names the first record', r.status === 0 && /"id":"r57-0152"/.test(a.read(T)) && a.read(T).includes('{"id":"r57-0600","kind":"mistake","status":"observed","claim":"third, see r57-0152","see":["r57-0152"]'), out(r));
  r = a.tool(['--append', '--date', '2026-11-19'], rec({ id: 'r57', kind: 'fact', status: 'measured', claim: 'into the CRLF file' }));
  expect('an append to a CRLF file keeps CRLF (requested prefix "id": "r57")', r.status === 0 && a.read('library/journal/2026-11-19/r57.jsonl').endsWith('"claim":"into the CRLF file","date":"2026-11-19","by":"r57"}\r\n'), out(r));
  // refusals, nothing written
  const before = a.read(T);
  for (const [name, input, re] of [
    ['a full id is refused', rec({ id: 'r57-0999', kind: 'fact', status: 'measured', claim: 'x' }), /assigned by this tool/],
    ['a bad kind is refused', rec({ by: 'r57', kind: 'idea', status: 'measured', claim: 'x' }), /kind "idea"/],
    ['a field that is no record field is refused', rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'x', source: 'y' }), /not a record field/],
    ['a bad status is refused (the commit check\'s rule)', rec({ by: 'r57', kind: 'fact', status: 'guessed', claim: 'x' }), /status "guessed"/],
    ['a supersedes naming no record is refused', rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'x', supersedes: ['r57-0777'] }), /no record in the journal/],
    ['a record without a claim is refused', rec({ by: 'r57', kind: 'fact', status: 'measured' }), /"claim" is missing/],
    ['evidence that is not a list is refused', rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'x', evidence: 'a.md' }), /list of strings/],
  ]) { r = a.tool(['--append'], input); expect(name, r.status === 1 && re.test(r.stderr) && a.read(T) === before, out(r)); }
  // two runs at once: distinct ids
  const both = await Promise.all([1, 2].map((k) => new Promise((res) => {
    const p = spawn('node', ['tools/journal.mjs', '--append'], { cwd: a.root }); let o = '';
    p.stdout.on('data', (d) => (o += d)); p.stderr.on('data', (d) => (o += d)); p.on('close', (c) => res({ c, o }));
    p.stdin.end(rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'parallel ' + k }));
  })));
  const ids = a.read(T).match(/"id":"r57-01\d\d"/g) || [];
  expect('two appends at once get distinct ids, both written', both.every((b) => b.c === 0) && new Set(ids).size === ids.length && ids.length === 4, JSON.stringify(both) + ids);
  r = a.tool(['--check']);
  expect('--check: every file in a state the tool wrote', r.status === 0, out(r));
  r = a.commit();
  expect('commit of the tool\'s lines passes the commit check', r.status === 0, out(r));
  // a line the tool wrote, removed by hand: the tool refuses to append, the commit check refuses
  a.tool(['--append', '--prefix', 'r57'], JSON.stringify([{ kind: 'fact', status: 'measured', claim: 'to be lost' }, { kind: 'fact', status: 'measured', claim: 'kept' }]));
  writeFileSync(join(a.root, T), a.read(T).split('\n').filter((l) => !l.includes('to be lost')).join('\n'));
  r = a.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'after' }));
  expect('the tool refuses to append to a file changed outside it (t7-0800)', r.status === 1 && /changed outside this tool/.test(r.stderr) && /set back to the last commit|changed/.test(r.stderr), out(r));
  r = a.commit();
  expect('commit check: a line the tool appended since the commit, removed by hand, is refused', r.status !== 0 && /are gone from it/.test(out(r)), out(r));
  a.g('reset', '-q');
  // a hand-written line, and a field moved by hand
  const b = mk();
  appendFileSync(join(b.root, 'library/journal/2026-11-19/r57.jsonl'), rec({ id: 'r57-0104', kind: 'fact', status: 'measured', claim: 'by hand' }) + '\r\n');
  r = b.commit();
  expect('commit check: a valid record appended by hand is refused', r.status !== 0 && /not written by node tools\/journal\.mjs/.test(out(r)), out(r));
  r = b.tool(['--adopt', 'library/journal/2026-11-19/r57.jsonl']);
  expect('--adopt dry run names the line and seals nothing', r.status === 0 && /r57-0104/.test(r.stdout) && /dry run/.test(r.stdout), out(r));
  r = b.tool(['--adopt', 'library/journal/2026-11-19/r57.jsonl', '--apply']);
  b.g('reset', '-q');
  const rc = b.commit();
  expect('--adopt --apply, then the commit passes', r.status === 0 && rc.status === 0, out(r) + out(rc));
  b.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'moved', date: '2026-11-24' }));
  const t = b.read(T), moved = t.replace('"claim":"moved","date":"2026-11-24"', '"date":"2026-11-24","claim":"moved"').replace(/,"date":"2026-11-24","claim":"moved"/, ',"claim":"moved","date":"2026-11-24"');
  writeFileSync(join(b.root, T), t.replace('{"id":"r57-0151","kind":"fact","status":"measured","claim":"moved"', '{"kind":"fact","id":"r57-0151","status":"measured","claim":"moved"'));
  r = b.commit();
  expect('commit check: a tool line rewritten by hand (field moved, t7-0801) is refused', r.status !== 0 && /changed after it wrote them|not written/.test(out(r)), out(r) + moved.length);
  b.g('reset', '-q');
  const c = mk();
  appendFileSync(join(c.root, 'library/journal/2026-11-18/r57.jsonl'), '  ' + rec({ id: 'r57-0103', kind: 'fact', status: 'measured', claim: 'dup' }) + '\n');
  r = c.commit();
  expect('commit check: a reused id hidden by leading spaces is refused', r.status !== 0 && /used more than once/.test(out(r)), out(r));
  r = c.tool(['--adopt', 'library/journal/2026-11-18/r57.jsonl']);
  expect('--adopt refuses a line with a reused id', r.status === 1 && /used more than once/.test(r.stderr), out(r));
  // fix B4 (unit T8-FIX): a lock left by a crashed run 7 s ago is taken over (stale after 21 holds of 281 ms, t8-0104);
  // the old 60 s stale age made the tool wait 10 s and refuse.
  const d = mk();
  const lk = join(d.root, '.git', 'journal-seal.lock');
  writeFileSync(lk, '99999 crashed\n');
  const old = (Date.now() - 7000) / 1000; utimesSync(lk, old, old);
  const t0 = Date.now();
  r = d.tool(['--append'], rec({ claim: 'after a crash', status: 'measured', kind: 'fact', by: 'r57' }));
  expect('a lock left 7 s ago by a crashed run is taken over', r.status === 0 && d.read(T).includes('"claim":"after a crash"'), out(r) + ` ${Date.now() - t0} ms`);

  // ---- numbering version 2 (library audit L07, 2026-12-04): a writer past its kind's range goes on from 1000 ----
  const seed = (x, rel, lines) => { x.put(rel, lines.map(rec).join('\n') + '\n'); x.g('add', '-A'); x.g('commit', '-q', '--no-verify', '-m', 'seed'); };
  const e = mk();
  seed(e, 'library/journal/2026-11-20/r58.jsonl', [{ id: 'r58-0099', kind: 'ruling', status: 'owner', claim: 'the 99th ruling' }, { id: 'r58-0150', kind: 'fact', status: 'measured', claim: 'a fact' }]);
  const E = `library/journal/${today()}/r58.jsonl`;
  r = e.tool(['--append', '--prefix', 'r58'], rec({ kind: 'ruling', status: 'owner', claim: 'the 100th ruling' }));
  expect('L07: a writer past 99 rulings gets r58-1000, not a refusal', r.status === 0 && e.read(E).includes('{"id":"r58-1000","kind":"ruling"'), out(r));
  r = e.tool(['--append', '--prefix', 'r58'], JSON.stringify([{ kind: 'ruling', status: 'owner', claim: 'r101' }, { kind: 'fact', status: 'measured', claim: 'f' }, { kind: 'mistake', status: 'observed', claim: 'm' }, { kind: 'ruling', status: 'owner', claim: 'r102' }]));
  expect('L07: a batch: rulings go on in one sequence (1001, 1002), other kinds keep their ranges (0151, 0600)', r.status === 0 && /added: r58-1001, r58-0151, r58-0600, r58-1002$/m.test(r.stdout), out(r));
  r = e.commit();
  expect('L07: the commit check accepts ids from 1000', r.status === 0, out(r));
  const f = mk();
  seed(f, 'library/journal/2026-11-20/r59.jsonl', [{ id: 'r59-0099', kind: 'ruling', status: 'owner', claim: 'full range' }, { id: 'r59-9999', kind: 'fact', status: 'measured', claim: 'the last four-digit number' }]);
  const F = `library/journal/${today()}/r59.jsonl`;
  r = f.tool(['--append', '--prefix', 'r59'], rec({ kind: 'ruling', status: 'owner', claim: 'past 9999' }));
  expect('L07: past 9999 the number grows to five digits (r59-10000)', r.status === 0 && f.read(F).includes('{"id":"r59-10000","kind":"ruling"'), out(r));
  r = f.tool(['--append', '--prefix', 'r59'], rec({ kind: 'ruling', status: 'owner', claim: 'and on' }));
  expect('L07: the next one is r59-10001 (the scan reads five-digit ids)', r.status === 0 && f.read(F).includes('"id":"r59-10001"'), out(r));
  r = f.commit();
  expect('L07: the commit check accepts five-digit ids', r.status === 0, out(r));
  for (const [name, line, re] of [
    ['L07: the commit check refuses a reused five-digit id', { id: 'r59-10000', kind: 'fact', status: 'measured', claim: 'reuse' }, /"r59-10000" is used more than once/],
    ['L07: the commit check refuses a second spelling of a number (r59-010001)', { id: 'r59-010001', kind: 'fact', status: 'measured', claim: 'alias' }, /is not <prefix>-<number>/],
    ['L07: the commit check refuses a number below 1000 outside its kind\'s range', { id: 'r59-0098', kind: 'fact', status: 'measured', claim: 'wrong range' }, /outside the fact range 100-199/],
  ]) {
    appendFileSync(join(f.root, 'library/journal/2026-11-20/r59.jsonl'), rec(line) + '\n');
    r = f.commit();
    expect(name, r.status !== 0 && re.test(out(r)), out(r));
    f.g('checkout', 'HEAD', '--', 'library/journal/2026-11-20/r59.jsonl');
  }

  // ---- warnings (audit L08, L09): printed, never a refusal ----
  const w = mk();
  const W = `library/journal/${today()}/r57.jsonl`;
  const warn = (o) => w.tool([], rec({ by: 'r57', kind: 'fact', status: 'measured', ...o }));
  r = warn({ claim: 'x '.repeat(435) });
  expect('L08: a claim of 870 characters is warned about, not refused', r.status === 0 && /warning: r57-0151: the claim is 870 characters, over 869/.test(r.stderr), out(r));
  r = warn({ claim: 'x '.repeat(434) });
  expect('L08: a claim of 868 characters is not warned about', r.status === 0 && !/warning/.test(r.stderr), out(r));
  r = warn({ claim: 'short', note: 'n'.repeat(1500) });
  expect('L08: a line over 1,500 characters is warned about', r.status === 0 && /over the README's 1500/.test(r.stderr), out(r));
  r = warn({ claim: 'This figure replaces the one measured on Monday.' });
  expect('L09: a claim that says it replaces, with no supersedes, is warned about', r.status === 0 && /says "replaces" and names no "supersedes"/.test(r.stderr), out(r));
  r = warn({ claim: 'The cap is 60 M instead of 45 M.' });
  expect('L09: "instead of" is warned about', r.status === 0 && /says "instead of"/.test(r.stderr), out(r));
  r = warn({ claim: 'This figure replaces the one measured on Monday.', supersedes: ['r57-0150'] });
  expect('L09: the same claim naming supersedes is not warned about', r.status === 0 && !/warning/.test(r.stderr), out(r));
  r = w.tool([], rec({ by: 'r57', kind: 'open', status: 'open', claim: 'proposed correction of r57-0150: its figure should be replaced by 410 s.' }));
  expect('L09: an open "proposed correction of" (README rule 3: it may not supersede) is not warned about', r.status === 0 && !/warning/.test(r.stderr), out(r));
  r = w.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'It replaces nothing written yet.' }));
  expect('L09: a warned record is still added', r.status === 0 && /warning/.test(r.stderr) && w.read(W).includes('"claim":"It replaces nothing written yet."'), out(r));

  // ---- staging (audit L10): the tool stages what it appends; a commit of what is staged leaves nothing behind ----
  const st = (x) => spawnSync('git', ['status', '--short', '--', 'library/journal'], { cwd: x.root, encoding: 'utf8' }).stdout;
  expect('L10: after --append the file is staged (git status "A ")', /staged: /.test(r.stdout) && st(w) === `A  ${W}\n`, out(r) + JSON.stringify(st(w)));
  r = w.tool([], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'dry' }));
  expect('L10: a dry run stages nothing', !/staged: /.test(r.stdout) && st(w) === `A  ${W}\n`, out(r) + JSON.stringify(st(w)));
  r = spawnSync('git', [...ID, 'commit', '-q', '-m', 'records'], { cwd: w.root, encoding: 'utf8' });
  expect('L10 check: git status --short library/journal is empty after the append and the commit', r.status === 0 && st(w) === '', out(r) + JSON.stringify(st(w)));
  r = w.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'second append' }));
  expect('L10: an append to a committed file is staged as modified (git status "M ")', r.status === 0 && st(w) === `M  ${W}\n`, out(r) + JSON.stringify(st(w)));

  // ---- the board (audit L03): rebuilt after every append; a failure never undoes the append; --check reports it stale ----
  const bd = mk();
  bd.put('tools/board.mjs', readFileSync(join(tools, 'board.mjs')));
  bd.put('library/INDEX.md', '# Board\n\n' + BEGIN + '\n' + END + '\n\n## Rulings\n');
  bd.g('add', '-A'); bd.g('commit', '-q', '--no-verify', '-m', 'board');
  const idx = () => bd.read('library/INDEX.md');
  r = bd.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'on the board' }));
  expect('L03: after --append the board is rebuilt: the new record is in its generated block, JOURNAL-FILES.md written', r.status === 0 && /board: wrote library\/INDEX\.md and library\/JOURNAL-FILES\.md/.test(r.stdout) && /r57-0151/.test(idx()) && /r57-0151/.test(bd.read('library/JOURNAL-FILES.md')), out(r) + idx());
  r = bd.tool(['--check']);
  expect('L03: --check after the append: journal clean, board current, exit 0', r.status === 0 && /board: current/.test(r.stdout) && !/NOT CLEAN|BOARD/.test(r.stdout), out(r));
  r = bd.tool([], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'dry' }));
  expect('L03: a dry run does not touch the board', r.status === 0 && !/board:/.test(r.stdout) && !/r57-0152/.test(idx()), out(r));
  renameSync(join(bd.root, 'tools/board.mjs'), join(bd.root, 'tools/board.mjs.off'));
  r = bd.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'board script missing' }));
  expect('L03: with tools/board.mjs missing the record is added all the same, exit 0, a warning', r.status === 0 && /warning: board not rebuilt/.test(r.stderr) && bd.read(T).includes('"claim":"board script missing"'), out(r));
  renameSync(join(bd.root, 'tools/board.mjs.off'), join(bd.root, 'tools/board.mjs'));
  r = bd.tool(['--check']);
  expect('L03: --check reports the stale generated part (exit 1) and the journal as clean', r.status === 1 && /BOARD  the generated part of library\/INDEX\.md is stale/.test(r.stdout) && /journal: every file/.test(r.stdout) && !/NOT CLEAN/.test(r.stdout), out(r));
  spawnSync('node', ['tools/board.mjs'], { cwd: bd.root, encoding: 'utf8' });
  r = bd.tool(['--check']);
  expect('L03: after node tools/board.mjs, --check passes', r.status === 0 && /board: current/.test(r.stdout), out(r));
  bd.put('library/INDEX.md', '# Board without its markers\n');
  r = bd.tool(['--append'], rec({ by: 'r57', kind: 'fact', status: 'measured', claim: 'board cannot be built' }));
  expect('L03: a board that cannot be built (no markers): record added, exit 0, the error passed on', r.status === 0 && /warning: board not rebuilt \(library\/INDEX\.md has no generated block/.test(r.stderr) && /the records are added all the same/.test(r.stderr) && bd.read(T).includes('"claim":"board cannot be built"'), out(r));
} finally {
  try { rmSync(tmp, { recursive: true, force: true }); } catch {}
}
console.log(`${pass} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
