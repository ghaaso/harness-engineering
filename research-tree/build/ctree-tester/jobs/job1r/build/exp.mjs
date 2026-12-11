// The companion of the output-form steps (A4, B4, C4): an export subcommand in the set's form.
const q = (s) => JSON.stringify(s);

export const exportCfg = {
  A4: { cmd: 'export-csv', N: 'Csv', n: 'csv', title: 'CSV' },
  B4: { cmd: 'export-markdown', N: 'Markdown', n: 'markdown', title: 'Markdown' },
  C4: { cmd: 'export-logfmt', N: 'Logfmt', n: 'logfmt', title: 'logfmt' },
};

export function exportCompanion(E) {
  const { cmd, N, n, title } = E;
  const prompt = `
Also add the subcommand \`${cmd} <file> [--what summary|events|problems] [--only KINDS] [--validators NAMES] [--strict]\` in \`src/cli/${cmd}.js\`, which prints the log in the ${title} form of this step. Options may stand before or after the file; \`-\` as the file means standard input.

- \`--only KINDS\` (a comma-separated list of kind names, no empty name; else a usage error) keeps only the events of those kinds, before anything else is done.
- \`--what summary\` (the default) prints \`format${N}\` of the \`summarize\` of the events; \`--what events\` prints \`format${N}Events\` of the events; \`--what problems\` prints \`format${N}Problems\` of the problems \`runValidators\` (\`src/validate/index.js\`) finds in the events. Any other value is a usage error.
- \`--validators NAMES\` (a comma-separated list of registered validator names, none empty; an unknown or empty name is a usage error) chooses the validators for \`--what problems\`; without it all registered ones run. With any other \`--what\` the option is a usage error.
- The output is exactly what the format function returns, nothing added. Invalid lines are listed on stderr and \`--strict\` acts as the standing rules say.
`;
  const code = `import { format${N}, format${N}Events, format${N}Problems } from '../format/${n}.js';
import { summarize } from '../summary.js';
import { runValidators, validatorNames } from '../validate/index.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

const list = (v) => (v.split(',').includes('') ? undefined : v.split(','));

export function run(args, io) {
  const known = validatorNames();
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      only: list,
      validators: (v) => {
        const names = list(v);
        return names && names.every((x) => known.includes(x)) ? names : undefined;
      },
      what: (v) => (v === 'summary' || v === 'events' || v === 'problems' ? v : undefined),
    },
  });
  if (p.error) return usage(io, '${cmd}', p.error);
  const what = p.opts.what ?? 'summary';
  if (p.opts.validators && what !== 'problems') return usage(io, '${cmd}', '--validators needs --what problems');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, '${cmd}', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? r.events.filter((e) => p.opts.only.includes(e.kind)) : r.events;
  if (what === 'events') io.out(format${N}Events(events));
  else if (what === 'problems') io.out(format${N}Problems(runValidators(events, p.opts.validators)));
  else io.out(format${N}(summarize(events)));
  return 0;
}
`;
  const FX = [['a', '2026-03-01T10:00:00Z', 'build', { cached: 1, targets: 2 }], ['b,2', '2026-03-01T10:00:05Z', 'deploy', { files: 3 }], ['c', '2026-03-01T10:00:09.500Z', 'say "hi"', {}], ['d', '2026-03-01T10:00:10Z', 'build', { targets: 5 }], ['e', '2026-03-01T10:00:11Z', 'deploy', { failed: 1, files: 4 }]];
  const test = `import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/${cmd}.js';

const LOG = ${q(FX.map((r) => JSON.stringify({ counts: r[3], id: r[0], kind: r[2], time: r[1] })).join('\n') + '\n')};
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('prints the summary form by default', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.ok(out.join('').length > 0);
});

test('usage errors', () => {
  assert.equal(run(['f', '--what', 'x'], io([])), 2);
  assert.equal(run(['f', '--validators', 'x'], io([])), 2);
});
`;
  const works = {
    head: `const __FX = ${JSON.stringify(FX)};
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\\n') + '\\n';
const __want = async (ctx, what, { only, validators } = {}) => {
  const { parseLog } = await ctx.imp('src/parse.js');
  const { summarize } = await ctx.imp('src/summary.js');
  const { runValidators } = await ctx.imp('src/validate/index.js');
  const f = await ctx.imp('src/format/${n}.js');
  let events = parseLog(__LOG).events;
  if (only) events = events.filter((e) => only.includes(e.kind));
  if (what === 'events') return f.format${N}Events(events);
  if (what === 'problems') return f.format${N}Problems(runValidators(events, validators));
  return f.format${N}(summarize(events));
};
const __go = (ctx, extra, input) => ctx.cli(['${cmd}', ctx.file(__LOG), ...extra], input);`,
    cases: `  ['${cmd}: the summary form by default', async (ctx) => {
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.equal(__go(ctx, ['--what', 'summary']).out, r.out);
    assert.ok(r.out.includes('say "hi"') || r.out.includes('say \\\\"hi\\\\"') || r.out.includes('say ""hi""'));
    assert.equal(r.err, '');
  }],
  ['${cmd}: --what events', async (ctx) => {
    const r = __go(ctx, ['--what', 'events']);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'events'));
    assert.equal(ctx.cli(['${cmd}', '--what=events', ctx.file(__LOG)]).out, r.out);
    assert.ok(r.out.split('\\n').length >= 6);
  }],
  ['${cmd}: --what problems and --validators', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const r = __go(ctx, ['--what', 'problems']);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'problems'));
    for (const name of reg.validatorNames()) {
      assert.equal(__go(ctx, ['--what', 'problems', '--validators', name]).out, await __want(ctx, 'problems', { validators: [name] }), name);
    }
    const all = reg.validatorNames();
    if (all.length > 0) assert.equal(__go(ctx, ['--validators', all.join(','), '--what', 'problems']).out, await __want(ctx, 'problems', { validators: all }));
  }],
  ['${cmd}: --only', async (ctx) => {
    assert.equal(__go(ctx, ['--only', 'build']).out, await __want(ctx, 'summary', { only: ['build'] }));
    assert.equal(__go(ctx, ['--only', 'build,deploy', '--what', 'events']).out, await __want(ctx, 'events', { only: ['build', 'deploy'] }));
    assert.equal(__go(ctx, ['--only', 'nothing']).out, await __want(ctx, 'summary', { only: ['nothing'] }));
    assert.equal(__go(ctx, ['--what', 'problems', '--only', 'deploy']).out, await __want(ctx, 'problems', { only: ['deploy'] }));
    assert.notEqual(__go(ctx, ['--only', 'build']).out, __go(ctx, []).out);
  }],
  ['${cmd}: standard input and options either side', async (ctx) => {
    const want = await __want(ctx, 'events');
    assert.equal(ctx.cli(['${cmd}', '-', '--what', 'events'], __LOG).out, want);
    assert.equal(ctx.cli(['${cmd}', '--what', 'events', '-'], __LOG).out, want);
    assert.equal(ctx.cli(['${cmd}', '--strict', ctx.file(__LOG), '--what', 'events']).out, want);
  }],
  ['${cmd}: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    for (const bad of [['--what', 'xml'], ['--what'], ['--only', ''], ['--only', 'a,,b'], ['--only'], ['--validators', 'no-such', '--what', 'problems'], ['--validators', '', '--what', 'problems'], ['--validators', 'no-such'], ['--bogus']]) {
      const r = ctx.cli(['${cmd}', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    const reg = await ctx.imp('src/validate/index.js');
    if (reg.validatorNames().length > 0) assert.equal(ctx.cli(['${cmd}', f, '--validators', reg.validatorNames()[0]]).code, 2);
    assert.equal(ctx.cli(['${cmd}']).code, 2);
    assert.equal(ctx.cli(['${cmd}', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['${cmd}', f, f]).code, 2);
  }],
  ['${cmd}: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(\`\${__LOG}not json\\n\`);
    const r = ctx.cli(['${cmd}', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, await __want(ctx, 'summary'));
    assert.match(r.err, /^line 6: bad-json$/m);
    const s = ctx.cli(['${cmd}', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['${cmd}', ctx.file(__LOG), '--strict']).code, 0);
    assert.equal(typeof ctx.cli(['${cmd}', ctx.file('')]).out, 'string');
  }],`,
  };
  const dyn = `cliRules(ctx, '${cmd}', { bad: [['--what', 'xml'], ['--only', '']] });`;
  return { prompt, files: { [`src/cli/${cmd}.js`]: code, [`test/${cmd}-cli.test.js`]: test }, works, dyn };
}
