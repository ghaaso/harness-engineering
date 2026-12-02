// Writes oracle.rs beside this file: the expected values of the shell unit's tests, each taken from the JavaScript
// hook's own functions on the same input (never from the Rust). Run from the clone:
//   echo {} | node <this file> .claude/hooks/migration-gate.mjs
// The hook reads its input at import and ends with process.exit; exit is held while it loads.
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const BASE = mkdtempSync(join(tmpdir(), 'mg-oracle-')), REPO = join(BASE, 'repo');
mkdirSync(REPO);
process.env.MIGRATION_GATE_ROOT = REPO;
const exit = process.exit; process.exit = () => {};
const H = await import(pathToFileURL(resolve(process.argv[2])).href);
process.exit = exit;

const MIG = 'docs/program/monitor/round9/migration', RUST = 'docs/program/monitor/round9/rust', CK = MIG + '/checks';
const rs = (s) => '"' + [...String(s)].map((ch) => {
  const c = ch.codePointAt(0);
  if (ch === '\\') return '\\\\'; if (ch === '"') return '\\"'; if (ch === '\n') return '\\n'; if (ch === '\r') return '\\r'; if (ch === '\t') return '\\t';
  if (c < 0x20 || c === 0x7f || c === 0x2028 || c === 0x2029) return '\\u{' + c.toString(16) + '}';
  return ch;
}).join('') + '"';
const opt = (s) => (s == null ? 'None' : `Some(${rs(s)})`);
const norm = (s) => (s == null ? s : String(s).split(REPO).join('<ROOT>'));
const num = (x) => (Number.isInteger(x) ? x.toFixed(1) : String(x));
const rec = (id, status) => JSON.stringify({ id, kind: 'ruling', status, claim: 'x' });
const CALLERS = {
  M: { migration: true, agent: 'a1', kind: 'build', prompt: '' },
  I: { migration: true, agent: 'a2', kind: 'build-invariant', prompt: 'build-invariant: step 3.1 of the Rust move\nowner: r57-9001\n' },
  O: { migration: true, agent: null, kind: 'build', prompt: '' },
  N: { migration: false, agent: null, kind: '', prompt: '' },
};
const NOHOOKS = ['-c', 'core.hooksPath=nohooks'];

const W = (rel, text) => ['write', rel, text], G = (...a) => ['git', ...a], C = (...m) => G(...NOHOOKS, 'commit', '-q', '-m', ...m);
const S = (cmd, caller = 'M', cwd = '.', cargoErr = {}) => ['shell', cmd, cwd, caller, cargoErr];
const OPS = [
  W('.gitignore', '.claude/logs/\nlibrary/\nctl-exit.txt\n'),
  W('library/journal/2026-11-24/r.jsonl', [rec('r57-9001', 'owner'), rec('r57-9002', 'reasoned')].join('\n') + '\n'),
  W('library/journal/2026-11-20/r.jsonl', rec('r57-9003', 'owner') + '\n'),
  ['gate', '..', 0],
  G('init', '-q', '-b', 'main'), G('config', 'user.email', 't@t'), G('config', 'user.name', 't'), G('config', 'core.autocrlf', 'false'),
  W(CK + '/baseline.json', '{}\n'),
  W(CK + '/run.mjs', "import fs from 'node:fs';\nprocess.exit(Number(fs.readFileSync('ctl-exit.txt', 'utf8').trim()));\n"),
  W('ctl-exit.txt', '1'), W(MIG + '/SRS.md', '# srs\n'),
  G('add', '-A'), C('base'),
  ['gate', '.', 0], ['gate', '.', 3],
  W(RUST + '/Cargo.toml', '[workspace]\n'), W(RUST + '/crates/hooks/src/a.rs', 'fn a() {}\n'),
  G('add', RUST + '/Cargo.toml'),
  ['gate', '.', 0],
  G('add', '-A'),
  ['gate', '.', 0],
  W('ctl-exit.txt', '0'),
  ['gate', '.', 0], ['passkey'], ['gate', '.', 0], ['gate', '.', 2],
  S('git commit -m "x"'), S('git commit --no-verify -m "x"'), S('git commit -m "x" # owner: r57-9001'),
  S('git commit -m "x" # owner: r57-9002'), S('git commit -n -m "x"'), S('git commit -m "-n"'), S('git commit -F msg.txt'),
  S('cd repo && git commit -n -m x', 'M', '..'), S('git -C repo commit -n -m x', 'M', '..'),
  S('git -c core.hooksPath=/dev/null commit -m x'), S('git checkout -b u/x && git commit -n -m x'),
  S('git switch - && git commit -n -m x'), S('git pull'), S('git pull # owner: r57-9001'), S('git merge nosuch'),
  G('config', 'core.hooksPath', 'hooks'), W('hooks/pre-commit', 'node migration-gate.mjs --gate\n'),
  S('git commit -m "x"'), S('git commit -m "x"', 'N'),
  C('rust'),
  W(RUST + '/crates/hooks/src/a.rs', 'fn a() { }\n'),
  S('git commit -a -n -m x'), S('git commit -n -m x'), S('git add -A && git commit -n -m x'),
  G('add', '-A'), C('rust2'),
  G('branch', 'side'), G('checkout', '-q', 'side'), W(RUST + '/crates/picture/p.rs', 'x\n'), G('add', '-A'), C('side'),
  G('checkout', '-q', 'main'),
  S('git merge side'), S('git merge --no-commit side'), S('git merge side # owner: r57-9001'),
  W(RUST + '/glue/g.rs', 'y\n'), G('add', '-A'), C('main2'),
  S('git merge side'),
  ['gate', '.', 0],
  G('checkout', '-q', '-b', 'side2'), W(RUST + '/crates/picture/q.rs', 'q\n'), G('add', '-A'), C('side2'),
  ['gate', '.', 0], ['gate', '.', 2], ['passkey'],
  G('checkout', '-q', 'main'),
  S('git merge side2'), S('git merge -m "msg" side2 nosuch'),
  ['switch', 'checkout', ' side2'], ['switch', 'checkout', ' nosuch'], ['switch', 'checkout', ' -- x'],
  ['switch', 'switch', ' --detach'], ['switch', 'switch', ' -'], ['switch', 'checkout', " -b 'u/y'"],
  ['switch', 'switch', ' --create=a=b'], ['switch', 'checkout', ' @{-1}'], ['switch', 'checkout', ''],
  // the decisions that need no repository state
  ...['git stash', 'git -c a=b --no-pager reset --hard HEAD', 'git checkout -- f.rs', 'git restore .', 'cargo clean',
    'git reset HEAD~1', 'git checkout main'].flatMap((c) => [S(c, 'M'), S(c, 'N')]),
  // FM-06 (r58-0044): one series per cargo kind in st.cargoErr; the next run of a kind is refused when its last three
  // counts a, b, c have a > 0, b >= a, c >= b
  ...[[{ check: [3, 3, 4] }, 'cargo check -p x'], [{ test: [3, 3, 4] }, 'cargo +stable test'],
    [{ check: [3, 3, 4], build: [3, 3, 4], clippy: [3, 3, 4], test: [3, 3, 4] }, 'cargo fmt'], [{ build: [3, 3, 4] }, 'CARGO BUILD'],
    [{ build: [3, 2, 4] }, 'cargo build'], [{ build: [0, 0, 0] }, 'cargo build'], [{ build: [1, 1] }, 'cargo build'],
    [{ clippy: [9, 1, 2, 2] }, 'cargo clippy'], [{ build: [0, 0, 6] }, 'cargo build'],
    [{ clippy: [3, 2], test: [5] }, 'cargo clippy -- -D warnings'], [{ clippy: [3, 2], test: [5] }, 'cargo test'],
    [{ test: [5, 5, 5] }, 'cargo test'], [{ build: [4, 6, 6] }, 'cargo build'], [{ build: [4, 6, 6] }, 'cargo check'],
    [{ build: [] }, 'cargo build'], [{}, 'cargo build'], [{ test: [5, 5, 5] }, 'cargo test && cargo build'],
    [{ build: [4, 6, 6] }, 'cargo test && cargo build'], [{ check: [2, 2, 2] }, 'cargo +nightly CHECK -p x'],
    [{ test: [1, 2, 3, 4, 5] }, 'cargo testx; cargo test']].map(([k, c]) => S(c, 'N', '.', k)),
  ...['M', 'N', 'I'].map((k) => S(`echo x > ${MIG}/SRS.md`, k)),
  S(`echo x > ${MIG}/SRS.md # owner: r57-9001`, 'N'), S(`echo x > ${MIG}/SRS.md # owner: r57-9002`, 'N'),
  S(`echo x > ${MIG}/SRS.md # owner: r57-9003`, 'N'),
  ...['M', 'I', 'O', 'N'].map((k) => S(`cp x ${CK}/run.mjs`, k)), S(`cp x ${CK}/run.mjs # owner: r57-9001`, 'I'),
  S('echo hi > .claude/hooks/x.mjs', 'M'), S('echo hi > .claude/hooks/x.mjs', 'N'), S('echo hi > .claude/hooks/x.mjs', 'I'),
  S(`git checkout ${MIG}/SRS.md`, 'N'), S('rm SRS.md', 'N', MIG), S('cat SRS.md', 'N', MIG),
];

const lines = [];
const run = (rel) => resolve(REPO, rel);
for (const op of OPS) {
  const [k, ...a] = op;
  if (k === 'write') { mkdirSync(dirname(join(REPO, a[0])), { recursive: true }); writeFileSync(join(REPO, a[0]), a[1]); lines.push(`Op::Write(${rs(a[0])}, ${rs(a[1])})`); }
  else if (k === 'git') { execFileSync('git', a, { cwd: REPO, stdio: ['ignore', 'ignore', 'ignore'] }); lines.push(`Op::Git(&[${a.map(rs).join(', ')}])`); }
  else if (k === 'gate') { const [code, msg] = H.gate(run(a[0]), a[1]); lines.push(`Op::Gate(${rs(a[0])}, ${a[1]}, ${code}, ${rs(norm(msg))})`); }
  else if (k === 'passkey') {
    const ls = readFileSync(join(REPO, '.claude/logs/migration-gate/passes.jsonl'), 'utf8').trim().split('\n');
    const o = JSON.parse(ls[ls.length - 1]); lines.push(`Op::PassKey(${rs(o.key)}, ${o.level})`);
  } else if (k === 'shell') {
    const [cmd, cwd, who, cargoErr] = a; let why, related;
    try { const d = H.shellDecision(cmd, run(cwd), CALLERS[who], { cargoErr }); why = norm(d.why); related = d.related; } catch { why = '<error>'; related = false; }
    lines.push(`Op::Shell { cmd: ${rs(cmd)}, cwd: ${rs(cwd)}, caller: ${rs(who)}, cargo_err: &[${Object.entries(cargoErr).map(([k, s]) => `(${rs(k)}, &[${s.map(num).join(', ')}])`).join(', ')}], why: ${opt(why)}, related: ${related} }`);
  } else if (k === 'switch') {
    const t = H.switchTarget(a[0], a[1], REPO);
    lines.push(`Op::Switch(${rs(a[0])}, ${rs(a[1])}, ${t === undefined ? 'None' : t === null ? 'Some(None)' : `Some(Some(${rs(t)}))`})`);
  }
}

const WRITES = [
  [`echo x > ${MIG}/SRS.md`, '.'], [`echo x >> "${MIG}/SKILLS.md"`, '.'], ['rm SRS.md', '.'], ['rm SRS.md', MIG],
  [`sed -i s/a/b/ ${MIG}/CHECKS.md`, '.'], [`sed s/a/b/ ${MIG}/CHECKS.md > out.txt`, '.'], [`cp x ${CK}/run.mjs`, '.'],
  [`cp ${CK}/run.mjs C:/tmp/x`, '.'], [`node -e "require('fs').writeFileSync('${CK}/a.mjs', '1')"`, '.'],
  ['echo hi > .claude/hooks/x.mjs', '.'], ['echo $X > foo', '.'], ['echo a 2>&1 > /dev/null', '.'],
  [`mv a.txt ${CK}/runs/x.mjs`, '.'], [`tee ${CK}/baseline.json`, '.'],
  ['Set-Content -Path C:\\x\\docs\\program\\monitor\\round9\\migration\\FAILURE-MODES.md -Value 1', '.'],
  [`git checkout ${MIG}/SRS.md`, '.'], [`touch a/srs.md/b/checks.md ${MIG}/x.mjs.mjs`, MIG],
  ['rm tools/git-hooks/pre-commit .claude/settings.local.json', '.'],
  ['echo 1 >> .claude/logs/migration-gate/passes.jsonl; echo 2 > .claude/settings.json', '.'],
  [`Copy-Item a.mjs -Destination ${CK}/b.mjs`, '.'], [`FOO=1 sudo rm -rf ${CK}/`, '.'],
  [`python3 -c "open('${MIG}/SRS.md', 'w')"`, '.'], [`cat ${MIG}/SRS.md | tee -a log.txt`, '.'],
  [`echo >"${MIG}/CHECKS.md`, '.'], [`perl -pi -e s/x/y/ ${MIG}/SRS.md`, '.'], [`git -C docs mv a ${CK}/c.mjs`, '.'],
  ['del docs\\program\\monitor\\round9\\migration\\SRS.md', '.'], ['echo "x" > ./SRS.md', MIG], ['echo x > run.mjs', CK],
  [`echo x>${CK}/a.mjs&&echo y 1>${MIG}/SRS.md`, '.'], ['x:srs.md > y', MIG], [`node -e "fs.writeFile(1)" ${CK}/k.mjs`, '.'],
];
const CLS = { floor: 'Requirement', checkCode: 'Check', harness: 'Harness' };
const writes = WRITES.map(([cmd, cwd]) => `(${rs(cmd)}, ${rs(cwd)}, &[${H.shellWrites(cmd, run(cwd)).map((h) => `(Class::${CLS[h.cls]}, ${rs(h.name)})`).join(', ')}])`);
const FM = ['git stash', 'git -c a=b --no-pager reset --hard HEAD', 'git reset HEAD~1', 'git checkout -- file.rs', 'git checkout main',
  'git clean -fd', 'git restore .', 'git restore ./x', 'git restore src', 'cargo clean', 'cargo +nightly clean -p x', 'GIT STASH',
  'git -c x stash', 'git -c stash list', 'git --git-dir=.git stash', 'git --git-dir .git stash', 'echo git stash', 'mygit stash',
  'git\nstash', 'git reset\n--hard', 'git reset; echo --hard', 'git checkout x --', 'git checkout x -- y', 'git -p clean',
  'git --no-pager -c x=y --work-tree=w restore . ', 'git restore x/.', 'git stash.x', 'git stashed', 'cargo  +x clean',
  'cargo + clean', 'cargo cleanx', 'git-stash', 'git.exe stash', 'git --paginate reset --hard'];
const fm = FM.map((c) => `(${rs(c)}, ${H.FM05.test(c)})`);
const LV = [[], ['docs/program/monitor/round9/rust/crates/reader/a.rs'], ['DOCS/Program/monitor/round9/rust/crates/hooks/x'],
  ['docs/program/monitor/round9/rust/glue/x', 'x'], ['docs\\program\\monitor\\round9\\rust\\crates\\picture\\a.rs'],
  ['docs/program/monitor/round9/rust/crates/picture/a', 'docs/program/monitor/round9/rust/crates/hooks/b']];
const lv = LV.map((f) => `(&[${f.map(rs).join(', ')}], ${H.levelOf(f)})`);
const SC = [null, 'main', 'bilal/build', 'bilal/rust-move', 'build', '', 'u/x', 'Main'];
const sc = SC.map((b) => `(${opt(b)}, ${H.inScope(b)})`);
const OW = ['owner: r57-9001', '> * owner: R57-9001', 'x owner: r57-9001', 'owner: r57-9002', 'owner: r57-9003', '\n\n  owner:r57-9001x',
  'owner: r57-90011', 'text\n-- # OWNER:\tr57-9001\n', 'a\r\n  owner: r57-9001', 'owner: r57-9002\nowner: r57-9001', ''];
const ow = OW.map((t) => `(${rs(t)}, ${opt(H.ownerRecord([t]))})`);
const SHA = ['', 'abc', 'a'.repeat(200), 'mode sha\tdocs/x\n100644 ff\tdocs/y'];
const sha = SHA.map((t) => `(${rs(t)}, ${rs(createHash('sha256').update(t).digest('hex'))})`);

const out = `//! Written by \`oracle-gen.mjs\` from the JavaScript hook \`.claude/hooks/migration-gate.mjs\`: every expected value
//! below is the JavaScript's own result on the same input (its exported functions, on a made-up repository built
//! by the same steps as \`OPS\`). Do not edit; run the generator again.

use super::super::Class;
use super::tests::Op;

pub(super) const OPS: &[Op] = &[
${lines.map((l) => '    ' + l + ',').join('\n')}
];

/// The names shellWrites gives: class and name.
type Hits = &'static [(Class, &'static str)];

pub(super) const WRITES: &[(&str, &str, Hits)] = &[
${writes.map((l) => '    ' + l + ',').join('\n')}
];

pub(super) const FM05: &[(&str, bool)] = &[
${fm.map((l) => '    ' + l + ',').join('\n')}
];

pub(super) const LEVELS: &[(&[&str], u8)] = &[
${lv.map((l) => '    ' + l + ',').join('\n')}
];

pub(super) const SCOPE: &[(Option<&str>, bool)] = &[
${sc.map((l) => '    ' + l + ',').join('\n')}
];

pub(super) const OWNER_LINE: &[(&str, Option<&str>)] = &[
${ow.map((l) => '    ' + l + ',').join('\n')}
];

pub(super) const SHA256: &[(&str, &str)] = &[
${sha.map((l) => '    ' + l + ',').join('\n')}
];
`;
writeFileSync(join(here, 'oracle.rs'), out);
try { rmSync(BASE, { recursive: true, force: true }); } catch {}
process.stderr.write(`oracle.rs: ${lines.length} steps, ${writes.length + fm.length + lv.length + sc.length + ow.length + sha.length} table cases\n`);
