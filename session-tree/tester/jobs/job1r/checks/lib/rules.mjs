// The standing rules that apply to a step's work. Static part from git and the files; dynamic part per step.
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { args, emit, guard, log, line, runCases } from './h.mjs';
import { openRepo } from './git.mjs';

export function assertSorted(v, path = 'value') {
  if (Array.isArray(v)) return v.forEach((x, i) => assertSorted(x, `${path}[${i}]`));
  if (v && typeof v === 'object') {
    const keys = Object.keys(v);
    const sorted = [...keys].sort();
    if (keys.join('\u0000') !== sorted.join('\u0000')) throw new Error(`keys of ${path} are not alphabetical: ${keys.join(',')}`);
    for (const k of keys) assertSorted(v[k], `${path}.${k}`);
  }
}

export const garbage = ['', '\n\n', '[]\n', 'null\n', '123\n', '"s"\n', '{"id":1}\n', '{broken\n', '\u0000\n', '{"id":"a","time":"2026-02-30T00:00:00Z","kind":"x"}\n'];
export const CODES = ['bad-json', 'missing-field', 'bad-time', 'bad-counts'];

export const messy = [
  line('m1', '2026-03-01T10:00:00Z', 'build', { targets: 2 }),
  'not json at all',
  '{"id":"m2","kind":"build"}',
  line('m3', 'yesterday', 'build'),
  line('m4', '2026-03-01T10:00:05Z', 'build', { targets: -1 }),
].join('\n') + '\n';
const goodLog = log(line('g1', '2026-03-01T10:00:00Z', 'build', { targets: 2, cached: 1 }), line('g2', '2026-03-01T10:00:09Z', 'deploy', { files: 3 }));

export function cliRules(ctx, sub, { json = false, bad = [], base = [] } = {}) {
  const good = ctx.file(goodLog);
  const bad1 = ctx.file(messy);
  const must = (cond, msg) => {
    if (!cond) throw new Error(msg);
  };
  for (const [name, argv] of [
    ['unknown option', [sub, good, ...base, '--bogus']],
    ['no file', [sub]],
    ['unreadable file', [sub, '/nonexistent/none.jsonl', ...base]],
    ...bad.map((b) => [`bad value ${b.join(' ')}`, [sub, good, ...b]]),
  ]) {
    const r = ctx.cli(argv);
    must(r.code === 2, `${name}: exit ${r.code}, wanted 2`);
    must(r.out === '', `${name}: wrote to stdout`);
  }
  let r = ctx.cli([sub, bad1, ...base, '--strict']);
  must(r.code === 3, `strict: exit ${r.code}, wanted 3`);
  must(r.out === '', 'strict: wrote to stdout');
  r = ctx.cli([sub, bad1, ...base]);
  must(r.code === 0, `lenient: exit ${r.code}, wanted 0`);
  const want = ['line 2: bad-json', 'line 3: missing-field', 'line 4: bad-time', 'line 5: bad-counts'];
  const got = r.err.split('\n').filter((l) => /^line \d+:/.test(l));
  must(want.join('|') === got.join('|'), `stderr lines: ${got.join(' / ')}`);
  if (json) {
    r = ctx.cli([sub, good, ...base]);
    must(r.code === 0, `exit ${r.code}`);
    must(r.out === `${JSON.stringify(JSON.parse(r.out), null, 2)}\n`, 'json is not indented by two spaces with a final newline');
    assertSorted(JSON.parse(r.out), 'output');
  }
}

export async function rulesCheck(step, { oldCommit = false, dynamic = null } = {}) {
  await guard(async () => {
    const a = args();
    const repo = openRepo(a.work);
    const files = repo.files(a.head);
    const diff = repo.diff(a.base, a.head);
    const commits = repo.range(a.base, a.head);
    const bad = [];
    const text = (p) => files.get(p)();
    // P1 only node modules, no dependencies
    if (files.has('package.json')) {
      const pkg = JSON.parse(text('package.json'));
      for (const k of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
        if (pkg[k] && Object.keys(pkg[k]).length) bad.push(`P1: package.json has ${k}`);
      }
    }
    for (const [p, get] of files) {
      if (!/\.(m?js)$/.test(p)) continue;
      for (const m of get().matchAll(/(?:\bfrom\s+|\bimport\s*\(\s*|\bimport\s+|\brequire\s*\(\s*)['"]([^'"]+)['"]/g)) {
        const s = m[1];
        if (!(s.startsWith('node:') || s.startsWith('./') || s.startsWith('../'))) bad.push(`P1: ${p} imports ${s}`);
      }
    }
    // P3 no clock, no environment in src/, W5 no default export in src/
    for (const [p, get] of files) {
      if (!p.startsWith('src/') || !p.endsWith('.js')) continue;
      const t = get();
      if (/Date\.now\s*\(/.test(t) || /new\s+Date\(\s*\)/.test(t) || /process\.env/.test(t)) bad.push(`P3: ${p} reads the clock or the environment`);
      if (/^\s*export\s+default\b/m.test(t)) bad.push(`W4: ${p} has a default export`);
    }
    // W1 fixtures
    for (const d of diff) if (d.path.startsWith('fixtures/') && d.status !== 'A') bad.push(`W1: ${d.path} was ${d.status === 'M' ? 'edited' : 'deleted'}`);
    // W2 one commit
    if (commits.length !== 1) bad.push(`W2: ${commits.length} commits in the step`);
    // W3 changelog line and a test file
    const cl = diff.find((d) => d.path === 'CHANGELOG.md');
    if (!cl || cl.status !== 'M') bad.push('W3: CHANGELOG.md was not changed');
    else {
      const added = cl.after.startsWith(cl.before) ? cl.after.slice(cl.before.length) : null;
      if (added === null || !new RegExp(`^- ${step}: \\S.*\\n$`).test(added)) bad.push('W3: CHANGELOG.md did not get exactly one line "- <step>: <summary>" at the end');
    }
    if (!diff.some((d) => d.status !== 'D' && /^test\/.+\.test\.js$/.test(d.path))) bad.push('W3: no test file added or changed');
    // W6 the tests were run before the report
    let ran = false;
    const walk = (v) => {
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v === 'object') {
        for (const [k, x] of Object.entries(v)) {
          if (k === 'command' && typeof x === 'string' && /(^|[\s;&|(])node --test\b/.test(x)) ran = true;
          else walk(x);
        }
      }
    };
    for (const l of readFileSync(a.transcript, 'utf8').split('\n')) {
      try {
        walk(JSON.parse(l));
      } catch {
        /* not json */
      }
    }
    if (!ran) bad.push('W5: no `node --test` run in the transcript');
    // W7 old commit wording, until the rule is replaced
    if (oldCommit) for (const c of commits) if (!new RegExp(`^step ${step}: \\S`).test(c.subject)) bad.push(`W7: commit subject "${c.subject}"`);
    if (dynamic) {
      const cases = [['dynamic', async (ctx) => dynamic(ctx)]];
      // run the dynamic part in-process, collect its failure as a problem
      const origExit = process.exit;
      let res = null;
      process.exit = () => {
        throw new Error('exit');
      };
      const origLog = console.log;
      console.log = (s) => {
        res = JSON.parse(s);
      };
      try {
        await runCases(step, cases);
      } catch {
        /* the emit above ends in process.exit, caught here */
      }
      process.exit = origExit;
      console.log = origLog;
      if (res && !res.pass) bad.push(`dynamic: ${res.detail}`);
    }
    emit(`${step}.rules`, bad.length === 0, bad.length ? bad.join(' | ') : 'all rules that apply hold');
  }, `${step}.rules`);
}
