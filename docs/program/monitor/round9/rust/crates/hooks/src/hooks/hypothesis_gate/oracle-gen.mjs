// The expected values of hypothesis_gate/tests.rs, from the JavaScript hook and tools/check-got.mjs (never from the
// Rust). Run from the repository root: node <this file> > <this folder>/oracle.json
// It builds the inputs of the 20 cases of .claude/hooks/hypothesis-gate.test.mjs, in the same order, runs the hook on
// each, and records exit code and standard error per run; then two ledgers (the small search of case 19 and a full
// graph with confirmed, unconfirmed and missing writers, and a graph with record faults). tests.rs builds the same
// inputs and compares its program's runs with these.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, appendFileSync, utimesSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const REPO = resolve(here, '..', '..', '..', '..', '..', '..', '..', '..', '..', '..');
const HOOK = join(REPO, '.claude', 'hooks', 'hypothesis-gate.mjs');
const CLI = join(REPO, 'tools', 'check-hypothesis.mjs');
const { ledger } = await import(new URL('file:///' + join(REPO, 'tools', 'check-got.mjs').replace(/\\/g, '/')).href);
const base = mkdtempSync(join(tmpdir(), 'hypothesis-oracle-'));
const SESS = 'abcd1234-0000-0000-0000-000000000000';
const NEURAL = 'docs/program/learning/MECHANISMS-NEURAL.md';
const DATA = 'docs/program/learning/MECHANISMS-DATA.md';
let n = 0;
const out = { tests: {}, cli: {}, ledgers: {} };
let cur = null;
const begin = (name) => { cur = out.tests[name] = []; };

function setup() {
  const root = join(base, 'r' + (++n));
  for (const d of ['docs/program/learning', 'docs/program/hypotheses', 'library/journal/2026-11-25', 'records', 'projects/' + SESS + '/subagents'])
    mkdirSync(join(root, d), { recursive: true });
  writeFileSync(join(root, NEURAL), '# Neural\n## 9. Message passing\n**9.5 Can.** text\n## 11. Over-squashing\n**11.2 Cannot.** text\n');
  writeFileSync(join(root, DATA), '# Data\n## 4. Structure\n**4.3 Relational.** text\n## 6. Leakage\n**6.1 Time.** text\n');
  writeFileSync(join(root, 'records', 'r.md'), 'a record\n');
  writeFileSync(join(root, 'library/journal/2026-11-25/r58.jsonl'), [
    '{"id":"r58-0100","kind":"ruling","status":"owner","claim":"passed"}',
    '{"id":"r58-0101","kind":"fact","status":"measured","claim":"not a ruling"}',
  ].join('\n') + '\n');
  return { root, tp: join(root, 'projects', SESS + '.jsonl') };
}
const block = (id, over = {}) => {
  const p = { 'Depends on': 'the demands', Alternatives: 'A; B', 'Ruled out': 'B by D 6.1', Choice: 'A', Why: 'because N 9.5', 'Rests on': 'N 9.5; D 4.3; record: records/r.md', 'Refuted if': 'a count shows X', ...over };
  return `### ${id}. A decision\n` + Object.entries(p).filter(([, v]) => v !== null).map(([k, v]) => `**${k}.** ${v}`).join('\n') + '\n';
};
const doc = (blocks = [block('D1'), block('D2')], pre = '## The graph of decisions\nD1 then D2.\n', post = '## Consistency across the decisions\nAll agree.\n', head = 'Not reached by a graph of thoughts: a test fixture.\n', tail = '') =>
  '# Data hypothesis\n' + head + pre + blocks.join('\n') + post + tail;
const asst = (blocks) => ({ parentUuid: 'p', type: 'assistant', message: { id: 'm', role: 'assistant', content: blocks } });
const user = (results) => ({ parentUuid: 'p', type: 'user', message: { role: 'user', content: results } });
const use = (id, name, input) => ({ type: 'tool_use', id, name, input });
const res = (id, content, is_error = false) => ({ type: 'tool_result', tool_use_id: id, content, ...(is_error ? { is_error } : {}) });
const COMPACT = { parentUuid: null, type: 'system', subtype: 'compact_boundary', content: 'Conversation compacted' };
function readCalls(root, { offset = false, via = 'Read', out: o = 'text' } = {}) {
  const lines = [];
  for (const [i, f] of [NEURAL, DATA].entries()) {
    const id = 'toolu_r' + i;
    const abs = join(root, f).replace(/\//g, '\\');
    const input = via === 'Read' ? { file_path: abs, ...(offset ? { offset: 1, limit: 50 } : {}) } : { command: `cd ${root} && cat ${f}` };
    lines.push(asst([use(id, via, input)]), user([res(id, o)]));
  }
  return lines;
}
const writeT = (tp, objs) => writeFileSync(tp, objs.map((o) => JSON.stringify(o)).join('\n') + '\n');
function run(root, tool, input, extra = {}) {
  const j = { session_id: SESS, transcript_path: join(root, 'projects', SESS + '.jsonl'), hook_event_name: 'PreToolUse', tool_name: tool, tool_input: input, ...extra };
  const r = spawnSync(process.execPath, [HOOK], { input: typeof extra.raw === 'string' ? extra.raw : JSON.stringify(j), env: { ...process.env, HYPOTHESIS_GATE_ROOT: root, GOT_PROJECTS_DIR: join(root, 'projects') }, encoding: 'utf8' });
  cur.push([r.status, r.stderr]);
}
const hyp = (root, name = 'DATA-HYPOTHESIS-1.md') => join(root, 'docs/program/hypotheses', name);
function pass(root, name, ruling = 'r58-0100', text = doc()) {
  writeFileSync(hyp(root, name), text);
  const sha = createHash('sha256').update(readFileSync(hyp(root, name))).digest('hex');
  writeFileSync(hyp(root, name) + '.pass.json', JSON.stringify({ ruling, sha256: sha, words: 'passed' }));
}

begin('t01'); { const { root, tp } = setup(); writeT(tp, [asst([{ type: 'text', text: 'hi' }])]); run(root, 'Write', { file_path: hyp(root), content: doc() }); }
begin('t02'); { const { root, tp } = setup(); writeT(tp, readCalls(root)); run(root, 'Write', { file_path: hyp(root), content: doc() }); }
begin('t03'); { const { root, tp } = setup(); writeT(tp, readCalls(root, { offset: true })); run(root, 'Write', { file_path: hyp(root), content: doc() }); }
begin('t04'); { const { root, tp } = setup(); writeT(tp, readCalls(root).map((o) => o.type === 'user' ? user([{ ...o.message.content[0], is_error: true }]) : o)); run(root, 'Write', { file_path: hyp(root), content: doc() }); }
begin('t05'); {
  const a = setup(); writeT(a.tp, readCalls(a.root, { via: 'Bash' })); run(a.root, 'Write', { file_path: hyp(a.root), content: doc() });
  const b = setup(); writeT(b.tp, readCalls(b.root, { via: 'Bash', out: '<persisted-output>\nOutput too large (44KB).' })); run(b.root, 'Write', { file_path: hyp(b.root), content: doc() });
}
begin('t06'); {
  const a = setup(); writeT(a.tp, [...readCalls(a.root), COMPACT, asst([{ type: 'text', text: 'resumed' }])]); run(a.root, 'Write', { file_path: hyp(a.root), content: doc() });
  const b = setup(); writeT(b.tp, [COMPACT, ...readCalls(b.root), COMPACT, ...readCalls(b.root)]); run(b.root, 'Write', { file_path: hyp(b.root), content: doc() });
}
begin('t07'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  const own = join(root, 'projects', SESS, 'subagents', 'agent-a1b2.jsonl'); writeT(own, [asst([{ type: 'text', text: 'x' }])]);
  run(root, 'Write', { file_path: hyp(root), content: doc() }, { agent_id: 'a1b2' });
  writeT(own, readCalls(root)); writeT(tp, []);
  run(root, 'Write', { file_path: hyp(root), content: doc() }, { agent_id: 'a1b2' });
}
begin('t08'); {
  const { root, tp } = setup(); writeT(tp, []);
  for (const c of ['cat > docs/program/hypotheses/DATA-HYPOTHESIS-1.md <<EOF\nx\nEOF', 'echo x >> docs/program/hypotheses/MODEL-HYPOTHESIS-a.md',
    "sed -i 's/a/b/' docs/program/hypotheses/DATA-HYPOTHESIS-1.md", "node -e \"fs.writeFileSync('docs/program/hypotheses/DATA-HYPOTHESIS-1.md','x')\""]) run(root, 'Bash', { command: c });
  run(root, 'PowerShell', { command: 'Set-Content docs\\program\\hypotheses\\DATA-HYPOTHESIS-1.md x' });
  for (const c of ['cat docs/program/hypotheses/DATA-HYPOTHESIS-1.md', 'grep -n D1 docs/program/hypotheses/DATA-HYPOTHESIS-1.md 2>/dev/null', 'node tools/check-hypothesis.mjs docs/program/hypotheses/DATA-HYPOTHESIS-1.md']) run(root, 'Bash', { command: c });
}
begin('t09'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  const cases = [doc([block('D1', { 'Ruled out': null })]), doc([block('D1', { Why: '' })]), doc([block('D1', { 'Rests on': 'my own feeling' })]),
    doc([block('D1', { Why: 'see N 9.9' })]), doc([block('D1', { Why: 'see D 12' })]), doc([block('D1', { 'Rests on': 'record: records/none.md' })]),
    doc([]), doc([block('M1')], ''), doc([block('M1')], undefined, ''),
    doc([block('M1').replace('**Choice.** A\n', '').replace('**Alternatives.**', '**Choice.** A\n**Alternatives.**')])];
  for (const text of cases) run(root, 'Write', { file_path: hyp(root), content: text });
  run(root, 'Write', { file_path: hyp(root), content: doc([block('M1', { 'Rests on': 'assumption' }), block('M2', { 'Rests on': 'count first: files per commit' })]) });
}
begin('t10'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  run(root, 'Edit', { file_path: hyp(root), old_string: 'a', new_string: '**Why.**' });
  writeT(tp, []); run(root, 'Edit', { file_path: hyp(root), old_string: 'a', new_string: 'b' });
}
{ // t11: the command line, on the form check alone
  const { root } = setup();
  writeFileSync(join(root, 'good.md'), doc());
  writeFileSync(join(root, 'bad.md'), doc([block('D1', { Choice: null, Why: 'N 3.3' })], ''));
  const env = { ...process.env, HYPOTHESIS_GATE_ROOT: root };
  for (const f of ['good', 'bad']) { const r = spawnSync(process.execPath, [CLI, join(root, f + '.md')], { env, encoding: 'utf8' }); out.cli[f] = [r.status, r.stdout]; }
}
begin('t12'); {
  const { root, tp } = setup(); writeT(tp, []);
  const w2 = (p) => run(root, 'Write', { file_path: p, content: 'x' });
  w2(join(root, 'research-tree/build/data2/build.py'));
  run(root, 'Bash', { command: 'python C:\\research-runs\\data2\\make.py' });
  pass(root, 'DATA-HYPOTHESIS-1.md');
  w2(join(root, 'research-tree/build/data2/build.py'));
  run(root, 'Bash', { command: 'docker run -v c:/Research-Runs/data2:/w img' });
  w2('C:/research-runs/model2/train.py');
  run(root, 'Bash', { command: 'ssh root@1.2.3.4 nvidia-smi' });
  run(root, 'Bash', { command: 'runpodctl create pod' });
  pass(root, 'MODEL-HYPOTHESIS-1.md', 'r58-0100', doc([block('M1')]));
  w2('C:/research-runs/model2/train.py');
  run(root, 'Bash', { command: 'rsync -a x host:/y' });
}
begin('t13'); {
  const { root, tp } = setup(); writeT(tp, []);
  pass(root, 'DATA-HYPOTHESIS-1.md');
  const step = () => run(root, 'Write', { file_path: join(root, 'research-tree/build/data2/a.py'), content: 'x' });
  step();
  appendFileSync(hyp(root), '\none more line\n'); step();
  pass(root, 'DATA-HYPOTHESIS-1.md', 'r58-0101'); step();
  pass(root, 'DATA-HYPOTHESIS-1.md', 'r58-0100', doc([block('D1', { Why: 'N 7.7' })])); step();
}
begin('t14'); {
  const { root, tp } = setup(); writeT(tp, []);
  run(root, 'Agent', { description: 'x', prompt: 'build: write research-tree/build/data2/ingest.py' });
  run(root, 'mcp__ccd_session__start_session', { title: 't', message: 'train under C:\\research-runs\\model2' });
  run(root, 'Agent', { description: 'x', prompt: 'read: summarise docs/program/learning' });
}
begin('t15'); {
  const { root, tp } = setup(); writeT(tp, []);
  for (const c of ['ls research-tree/build/data2', 'cat C:/research-runs/model2/log.txt | tail -5', 'grep -rn "ssh " research-tree/build/model2', 'git log -- research-tree/build/data2', 'Get-ChildItem C:\\research-runs\\data2']) run(root, 'Bash', { command: c });
}
begin('t16'); {
  const { root, tp } = setup(); writeT(tp, []);
  run(root, 'Write', { file_path: join(root, 'research-tree/build/improve/code/U2/trainlib.py'), content: 'x' });
  run(root, 'Edit', { file_path: 'C:/Users/User/Documents/projects/card-run-2026-11/run.sh', old_string: 'a', new_string: 'b' });
  for (const c of ['docker run --gpus all --network none -v C:/Users/User/Documents/projects/card-run-2026-11:/w img python /w/train.py',
    'cd research-tree/build/improve && node code/T3/run.mjs > units/T3/out.txt', 'docker ps', 'nvidia-smi']) run(root, 'Bash', { command: c });
  run(root, 'Agent', { description: 'u', prompt: 'run: unit U5 under research-tree/build/improve/units/U5' });
  run(root, 'Glob', { pattern: '**/*' });
}
begin('t17'); {
  const { root } = setup();
  run(root, 'Bash', {}, { raw: '{not json "ls"' });
  run(root, 'Bash', {}, { raw: '{not json "python research-tree/build/model2/train.py"' });
}
begin('t18'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  run(root, 'Write', { file_path: hyp(root), content: doc(undefined, undefined, undefined, '') });
  run(root, 'Write', { file_path: hyp(root), content: doc(undefined, undefined, undefined, 'Not reached by a graph of thoughts:\n') });
  run(root, 'Write', { file_path: hyp(root), content: doc(undefined, undefined, undefined, 'Not reached by a graph of thoughts: one session merged drafts.\n') });
  run(root, 'Write', { file_path: hyp(root), content: doc(undefined, undefined, undefined, '\n'.repeat(45) + 'Not reached by a graph of thoughts: x.\n') });
}
function searchFolder(root) {
  const dir = join(root, 'search-x');
  mkdirSync(join(dir, 'thoughts'), { recursive: true });
  writeFileSync(join(dir, 'GRAPH-PLAN.md'), '# Plan\n');
  writeFileSync(join(dir, 'thoughts', 'a1.md'), 'a thought\n');
  writeFileSync(join(dir, 'thoughts.jsonl'), JSON.stringify({ t: 'thought', id: 'a1', op: 'generate', part: 'a', parents: [], by: 'top session', file: 'thoughts/a1.md', at: '2099-01-01T00:00:00Z' }) + '\n');
  utimesSync(join(dir, 'GRAPH-PLAN.md'), new Date('2020-01-01T00:00:00Z'), new Date('2020-01-01T00:00:00Z'));
  utimesSync(join(dir, 'thoughts', 'a1.md'), new Date('2021-01-01T00:00:00Z'), new Date('2021-01-01T00:00:00Z'));
  return ledger(dir, { root, projectsDir: join(root, 'projects') });
}
begin('t19'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  const l = searchFolder(root); out.ledgers.small = l;
  const withSec = (body, head = 'Search: search-x\n') => doc(undefined, undefined, undefined, head, '\n## What was actually done\n' + body + '\n## After\nx\n');
  run(root, 'Write', { file_path: hyp(root), content: withSec(l.replace(/\n/g, '  \r\n')) });
  run(root, 'Write', { file_path: hyp(root), content: withSec(l.replace('### Part `a`', '### Part `a` (two rounds)')) });
  run(root, 'Write', { file_path: hyp(root), content: withSec('Every minimum is met.') });
  run(root, 'Write', { file_path: hyp(root), content: doc(undefined, undefined, undefined, 'Search: search-x\n') });
  run(root, 'Write', { file_path: hyp(root), content: withSec(l, 'Search: search-none\n') });
}
begin('t20'); {
  const { root, tp } = setup(); writeT(tp, readCalls(root));
  writeFileSync(hyp(root), doc());
  run(root, 'Edit', { file_path: hyp(root), old_string: 'All agree.', new_string: 'All agree, checked.' });
  run(root, 'Edit', { file_path: hyp(root), old_string: 'Not reached by a graph of thoughts: a test fixture.\n', new_string: '' });
  run(root, 'MultiEdit', { file_path: hyp(root), edits: [{ old_string: 'Not reached by a graph of thoughts: a test fixture.', new_string: 'Search: search-none' }] });
}

// Two graphs for the ledger itself. {dir} in a transcript line is the graph's folder with forward slashes.
const FULL = [
  ['a1', 'generate', 'a', [], 'agent-w1'], ['a2', 'generate', 'a', [], 'top session'], ['a3', 'generate', 'a', [], 'agent-w2'],
  ['b1', 'generate', 'b', [], 'agent-w3'], ['b2', 'generate', 'b', [], 'top session'], ['b3', 'generate', 'b', [], 'top session'],
  ['g1', 'aggregate', 'all', ['a1', 'b1'], 'top session'], ['g2', 'aggregate', 'all', ['a2', 'b2'], 'top session'],
  ['g3', 'aggregate', 'all', ['a1', 'b2', 'a1'], 'top session'], ['f1', 'refine', 'all', ['g1'], 'top session'],
].map(([id, op, part, parents, by], i) => JSON.stringify({ t: 'thought', id, op, part, parents, by, file: 'thoughts/' + id + '.md', at: `2099-01-0${1 + Math.floor(i / 3)}T00:0${i}:00Z` }));
const score = (thought, at, by = 'judge') => JSON.stringify({ t: 'score', thought, by, levels: { q: 'high', 'cost note': 'two  words\tand tab' }, vetoes: [], entries: ['N 9.5', { k: 1 }], at });
const FULL_LINES = [...FULL,
  ...['a1', 'a2', 'a3', 'b1', 'b2', 'b3', 'g1', 'g2', 'g3'].map((id) => score(id, '2099-01-05T00:00:00Z')), score('a1', '2099-01-04T00:00:00Z', 'second'),
  score('f1', '2099-02-01T00:00:00Z'),
  JSON.stringify({ t: 'keep', part: 'a', kept: ['a1', 'a2'], dropped: [{ thought: 'a3', reason: 'weaker  on cost' }], at: '2099-01-06T00:00:00Z' }),
  JSON.stringify({ t: 'keep', part: 'b', kept: ['b1'], why: 'only b1 fits', dropped: [{ thought: 'b2', reason: 'x' }, 'b3'], at: '2099-01-06T00:00:00Z' }),
  JSON.stringify({ t: 'final', thought: 'f1' })].join('\n') + '\n';
const FAULTY_LINES = [
  JSON.stringify({ t: 'thought', id: 'x1', op: 'merge', part: '', parents: ['zz'], by: '', file: 'thoughts/x1.md', at: 'not a time' }),
  JSON.stringify({ t: 'thought', id: 'x1', op: 'generate', part: 'p', parents: [], by: 'top session', file: 'thoughts/x2.md', at: '2099-01-01T00:00:00Z' }),
  JSON.stringify({ t: 'thought', op: 'generate' }),
  JSON.stringify({ t: 'thought', id: 'x3', op: 'aggregate', part: 'p', parents: [], by: 'agent-q', file: 'thoughts/x1.md', at: '2000-01-01T00:00:00Z' }),
  '{not json', '42', JSON.stringify({ t: 'note' }), JSON.stringify({ t: 'score', thought: 'nope', at: 'x' }),
  JSON.stringify({ t: 'score', thought: 'x3', by: ' ', levels: [], at: '2000-01-01T00:00:00Z' }),
  JSON.stringify({ t: 'keep', part: 'p', kept: 'x3', dropped: [null, 7, { thought: 'x3' }], at: '1999-01-01T00:00:00Z' }),
  JSON.stringify({ t: 'keep', part: 'q', kept: [], at: '2000-01-01T00:00:00Z' }),
  JSON.stringify({ t: 'final', thought: 'x1' }), JSON.stringify({ t: 'final', thought: 'x9' }),
].join('\n') + '\n';
function graph(root, name, lines, files) {
  const dir = join(root, name);
  mkdirSync(join(dir, 'thoughts'), { recursive: true });
  writeFileSync(join(dir, 'GRAPH-PLAN.md'), '# Plan\n');
  writeFileSync(join(dir, 'thoughts.jsonl'), lines);
  for (const [f, body] of files) writeFileSync(join(dir, 'thoughts', f), body);
  utimesSync(join(dir, 'GRAPH-PLAN.md'), new Date('2020-01-01T00:00:00Z'), new Date('2020-01-01T00:00:00Z'));
  for (const [f] of files) utimesSync(join(dir, 'thoughts', f), new Date('2021-01-01T00:00:00Z'), new Date('2021-01-01T00:00:00Z'));
  return dir;
}
{
  const { root } = setup();
  const files = ['a1', 'a2', 'a3', 'b1', 'b2', 'b3', 'g1', 'g2', 'g3', 'f1'].map((id) => [id + '.md', 'thought ' + id + '\n']);
  const dir = graph(root, 'full', FULL_LINES, files);
  const fwd = dir.replace(/\\/g, '/');
  const w1 = [asst([use('t1', 'Write', { file_path: fwd + '/thoughts/a1.md', content: 'x' })]), user([res('t1', 'ok')])];
  const w3 = [asst([use('t3', 'Bash', { command: 'cat > ' + dir.replace(/\\/g, '\\') + '\\thoughts\\b1.md <<EOF' })]), user([res('t3', 'ok')])];
  const w2 = [asst([use('t2', 'Read', { file_path: fwd + '/thoughts/a3.md' })]), user([res('t2', 'ok')])];
  mkdirSync(join(root, 'projects', 'sess-b', 'subagents'), { recursive: true });
  writeT(join(root, 'projects', SESS, 'subagents', 'agent-w1.jsonl'), w1);
  writeT(join(root, 'projects', SESS, 'subagents', 'agent-w2.jsonl'), w2);
  writeT(join(root, 'projects', 'sess-b', 'subagents', 'agent-w3.jsonl'), w3);
  out.ledgers.full = ledger(dir, { root, projectsDir: join(root, 'projects') });
  out.ledgers.fullLines = FULL_LINES;
  const fdir = graph(root, 'faulty', FAULTY_LINES, [['x1.md', ''], ['x2.md', 'y\n']]);
  out.ledgers.faulty = ledger(fdir, { root, projectsDir: join(root, 'projects') });
  out.ledgers.faultyLines = FAULTY_LINES;
}
process.stdout.write(JSON.stringify(out, null, 1) + '\n');
