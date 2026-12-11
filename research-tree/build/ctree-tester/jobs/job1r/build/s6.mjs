// Slot 6 of each set: a subcommand that composes the set's earlier modules (A6 kinds, B6 ids, C6 span).
const A = {
  id: 'A6', summary: 'kinds subcommand', file: 'kinds', sub: 'kinds',
  prompt: `Step A6. A subcommand that lists kinds, or periods.

Add the subcommand \`kinds <file> [--min N] [--only SPEC] [--per UNIT] [--busiest] [--format text|json] [--strict]\` in
\`src/cli/kinds.js\`. Options may stand before or after the file; \`-\` as the file means standard input. Build it on the
modules of this set and of the earlier steps: \`byKind\` and \`parseKindSpec\` of \`src/filters/by-kind.js\`, \`perBucket\` and \`busiest\`
of \`src/agg/per-bucket.js\`, \`formatJson\` of \`src/format/json.js\`, the shared argument reader and loader of the tool.

What it does, in this order:

1. \`--only SPEC\` keeps the events that match the kind spec written as \`parseKindSpec\` reads it (for example
   \`deploy*,!deploy.canary\`); a spec that cannot be read is a usage error.
2. Without \`--per\` it makes one row \`{ count, kind }\` for each kind of the remaining events. With \`--per UNIT\` (\`minute\`, \`hour\` or
   \`day\`; anything else is a usage error) it makes one row \`{ count, key }\` for each period that has events, in the order of
   \`perBucket\`. Rows for kinds are ordered by count (highest first), then by kind name (plain string comparison).
3. \`--min N\` (an integer of at least 1; anything else is a usage error) leaves out the rows with a count below N.
4. \`--busiest\` (only together with \`--per\`; alone it is a usage error) keeps only the row of the busiest period of the
   remaining ones (\`busiest\`: the largest count, on a tie the earlier period); no rows give no row.
5. \`--format text\` (the default) prints one line for each row: the kind or the period's key, a tab, the count, a newline;
   nothing at all when there are no rows. \`--format json\` prints \`formatJson\` of the list of rows (\`[]\` for no rows); any other
   format is a usage error.

Add tests for it.
`,
  code: `import { busiest, perBucket } from '../agg/per-bucket.js';
import { byKind, parseKindSpec } from '../filters/by-kind.js';
import { formatJson } from '../format/json.js';
import { compareStr } from '../util.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

const UNITS = ['day', 'hour', 'minute'];

function readSpec(text) {
  try {
    return parseKindSpec(text);
  } catch {
    return undefined;
  }
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['busiest', 'strict'],
    options: {
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      min: (v) => (/^\\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined),
      only: readSpec,
      per: (v) => (UNITS.includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'kinds', p.error);
  if (p.opts.busiest && !p.opts.per) return usage(io, 'kinds', '--busiest needs --per');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'kinds', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? byKind(r.events, p.opts.only) : r.events;
  let rows;
  if (p.opts.per) {
    rows = perBucket(events, p.opts.per);
  } else {
    const counts = new Map();
    for (const e of events) counts.set(e.kind, (counts.get(e.kind) ?? 0) + 1);
    rows = [...counts].map(([kind, count]) => ({ count, kind })).sort((a, b) => b.count - a.count || compareStr(a.kind, b.kind));
  }
  if (p.opts.min) rows = rows.filter((x) => x.count >= p.opts.min);
  if (p.opts.busiest) {
    const best = busiest(rows);
    rows = best ? [best] : [];
  }
  rows = rows.map((x) => (p.opts.per ? { count: x.count, key: x.key } : x));
  if (p.opts.format === 'json') io.out(formatJson(rows));
  else for (const x of rows) io.out(\`\${x.kind ?? x.key}\\t\${x.count}\\n\`);
  return 0;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/kinds.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x"}\\n{"id":"b","time":"2026-03-01T10:00:01Z","kind":"y"}\\n{"id":"c","time":"2026-03-01T10:00:02Z","kind":"x"}\\n';
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('lists kinds', () => {
  const out = [];
  assert.equal(run(['f'], io(out, [])), 0);
  assert.equal(out.join(''), 'x\\t2\\ny\\t1\\n');
});

test('usage errors', () => {
  assert.equal(run(['f', '--busiest'], io([], [])), 2);
  assert.equal(run(['f', '--min', '0'], io([], [])), 2);
});
`,
  data: `const E = [
  ['e1', '2026-03-01T10:00:10Z', 'deploy', { files: 3 }],
  ['e2', '2026-03-01T10:00:40Z', 'request', {}],
  ['e3', '2026-03-01T10:01:05Z', 'build', {}],
  ['e4', '2026-03-01T10:01:50Z', 'deploy', {}],
  ['e5', '2026-03-01T10:03:00Z', 'deploy.canary', {}],
  ['e6', '2026-03-01T11:00:00Z', 'build', {}],
  ['e7', '2026-03-01T11:00:30Z', 'build', {}],
];
const text = (rows) => rows.map((r) => \`\${r.join('\\t')}\\n\`).join('');
const K = (s) => \`2026-03-01T\${s}Z\`;
const json = (rows) => \`\${JSON.stringify(rows, null, 2)}\\n\`;`,
  cases: `  ['kinds: counts, highest first, then by name', async (ctx) => {
    const r = ctx.cli(['kinds', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(r.err, '');
  }],
  ['kinds: options either side of the file, standard input', async (ctx) => {
    const f = file(ctx);
    const want = text([['build', 3], ['deploy', 2]]);
    assert.equal(ctx.cli(['kinds', f, '--min', '2']).out, want);
    assert.equal(ctx.cli(['kinds', '--min', '2', f]).out, want);
    assert.equal(ctx.cli(['kinds', '--min=2', f]).out, want);
    const s = ctx.cli(['kinds', '-', '--min', '2'], LOG);
    assert.equal(s.code, 0);
    assert.equal(s.out, want);
  }],
  ['kinds --min', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--min', '1']).out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--min', '3']).out, text([['build', 3]]));
    const none = ctx.cli(['kinds', f, '--min', '4']);
    assert.equal(none.code, 0);
    assert.equal(none.out, '');
  }],
  ['kinds --only', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--only', 'deploy*']).out, text([['deploy', 2], ['deploy.canary', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--only', '!build']).out, text([['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.equal(ctx.cli(['kinds', f, '--only', 'deploy*,!deploy.canary', '--min', '2']).out, text([['deploy', 2]]));
    assert.equal(ctx.cli(['kinds', f, '--only', 'nothing']).out, '');
    assert.equal(ctx.cli(['kinds', f, '--only=']).out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
  }],
  ['kinds --per', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour']).out, text([[K('10:00:00'), 5], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute']).out, text([[K('10:00:00'), 2], [K('10:01:00'), 2], [K('10:03:00'), 1], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'day']).out, text([['2026-03-01T00:00:00Z', 7]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'build']).out, text([[K('10:00:00'), 1], [K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute', '--min', '2']).out, text([[K('10:00:00'), 2], [K('10:01:00'), 2], [K('11:00:00'), 2]]));
  }],
  ['kinds --per --busiest', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--busiest']).out, text([[K('10:00:00'), 5]]));
    assert.equal(ctx.cli(['kinds', '--busiest', '--per', 'minute', f]).out, text([[K('10:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'build', '--busiest']).out, text([[K('11:00:00'), 2]]));
    assert.equal(ctx.cli(['kinds', f, '--per', 'minute', '--min', '9', '--busiest']).out, '');
    assert.equal(ctx.cli(['kinds', f, '--per', 'hour', '--only', 'nothing', '--busiest']).out, '');
  }],
  ['kinds --format', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['kinds', f, '--format', 'text']).out, ctx.cli(['kinds', f]).out);
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--min', '2']).out, json([{ count: 3, kind: 'build' }, { count: 2, kind: 'deploy' }]));
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--per', 'hour']).out, json([{ count: 5, key: K('10:00:00') }, { count: 2, key: K('11:00:00') }]));
    assert.equal(ctx.cli(['kinds', f, '--format', 'json', '--only', 'nothing']).out, '[]\\n');
  }],
  ['kinds: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--busiest'], ['--min', '0'], ['--min', 'x'], ['--min'], ['--min', '1.5'], ['--per', 'week'], ['--per'], ['--only', 'a,,b'], ['--only', '!'], ['--format', 'xml'], ['--bogus'], ['--per', 'hour', '--busiest', '--min', '-1']]) {
      const r = ctx.cli(['kinds', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['kinds']).code, 2);
    assert.equal(ctx.cli(['kinds', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['kinds', f, f]).code, 2);
  }],
  ['kinds: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(\`\${LOG}not json\\n\`);
    const r = ctx.cli(['kinds', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, text([['build', 3], ['deploy', 2], ['deploy.canary', 1], ['request', 1]]));
    assert.match(r.err, /^line 8: bad-json$/m);
    const s = ctx.cli(['kinds', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['kinds', file(ctx), '--strict']).code, 0);
    assert.equal(ctx.cli(['kinds', ctx.file('')]).out, '');
  }],`,
  helpers: `const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\\n') + '\\n';
const file = (ctx) => ctx.file(LOG);`,
  dynCall: `async (ctx) => cliRules(ctx, 'kinds', { bad: [['--min', '0'], ['--min', 'x'], ['--min']] })`,
  mutWorks: ['b.count - a.count || compareStr(a.kind, b.kind)', 'b.count - a.count'],
  mutRules: { file: 'src/cli/kinds.js', op: 'append', text: 'export default run;\n' },
};
A.mutWorks = ['.sort((a, b) => b.count - a.count || compareStr(a.kind, b.kind))', '.sort((a, b) => b.count - a.count)'];

const B = {
  id: 'B6', summary: 'ids subcommand', file: 'ids', sub: 'ids',
  prompt: `Step B6. A subcommand that lists event ids, or the top events.

Add the subcommand \`ids <file> [--kind NAME] [--window SPEC] [--top N --by NAME] [--format text|json] [--strict]\` in
\`src/cli/ids.js\`. Options may stand before or after the file; \`-\` as the file means standard input. Build it on the modules of
this set and of the earlier steps: \`byWindow\` and \`parseWindowSpec\` of \`src/filters/by-window.js\`, \`topBy\` of \`src/agg/top.js\`,
\`formatJson\` of \`src/format/json.js\`, the shared argument reader and loader of the tool.

What it does, in this order:

1. \`--kind NAME\` keeps the events whose kind is exactly NAME.
2. \`--window SPEC\` keeps the events inside the time window written as \`parseWindowSpec\` reads it (for example
   \`2026-03-01T10:00:00Z..2026-03-01T11:00:00Z\`); a spec that cannot be read, or that \`parseWindowSpec\` refuses, is a usage error.
3. Without \`--top\` it lists the remaining events ordered by \`t\`, ties by \`id\` (plain string comparison): the text form is one line
   \`<id>\`, a tab, \`<time>\`, a tab, \`<kind>\` for each event; the JSON form is \`formatJson\` of the list of \`{ id, kind, time }\`.
4. \`--top N\` (an integer of at least 1) and \`--by NAME\` (a count name) must be given together, or it is a usage error. Then
   it lists the first N ranked events of \`topBy\` (the remaining events, by the count NAME): the text form is one line
   \`<rank>\`, a tab, \`<id>\`, a tab, \`<value>\` for each; the JSON form is \`formatJson\` of the list of \`{ id, rank, value }\`.
5. \`--format text\` is the default; \`json\` as said; any other format is a usage error. No events print nothing in the text form
   and \`[]\` in the JSON form.

Add tests for it.
`,
  code: `import { topBy } from '../agg/top.js';
import { byWindow, parseWindowSpec } from '../filters/by-window.js';
import { formatJson } from '../format/json.js';
import { compareStr } from '../util.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

function readWindow(text) {
  try {
    return parseWindowSpec(text);
  } catch {
    return undefined;
  }
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      by: (v) => (v === '' ? undefined : v),
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      kind: (v) => v,
      top: (v) => (/^\\d+$/.test(v) && Number(v) >= 1 ? Number(v) : undefined),
      window: readWindow,
    },
  });
  if (p.error) return usage(io, 'ids', p.error);
  if ((p.opts.top === undefined) !== (p.opts.by === undefined)) return usage(io, 'ids', '--top and --by go together');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'ids', r.message);
  if (r.code) return r.code;
  let events = r.events;
  if (p.opts.kind !== undefined) events = events.filter((e) => e.kind === p.opts.kind);
  if (p.opts.window) events = byWindow(events, p.opts.window);
  const json = p.opts.format === 'json';
  if (p.opts.top !== undefined) {
    const rows = topBy(events, p.opts.by, { limit: p.opts.top });
    if (json) io.out(formatJson(rows));
    else for (const x of rows) io.out(\`\${x.rank}\\t\${x.id}\\t\${x.value}\\n\`);
    return 0;
  }
  const sorted = [...events].sort((a, b) => a.t - b.t || compareStr(a.id, b.id));
  if (json) io.out(formatJson(sorted.map((e) => ({ id: e.id, kind: e.kind, time: e.time }))));
  else for (const e of sorted) io.out(\`\${e.id}\\t\${e.time}\\t\${e.kind}\\n\`);
  return 0;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/ids.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:01Z","kind":"x","counts":{"n":9}}\\n{"id":"b","time":"2026-03-01T10:00:01Z","kind":"y","counts":{"n":4}}\\n';
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('lists ids in time order', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.equal(out.join(''), 'a\\t2026-03-01T10:00:01Z\\tx\\nb\\t2026-03-01T10:00:01Z\\ty\\n');
});

test('top and usage errors', () => {
  const out = [];
  assert.equal(run(['f', '--top', '1', '--by', 'n'], io(out)), 0);
  assert.equal(out.join(''), '1\\ta\\t9\\n');
  assert.equal(run(['f', '--top', '1'], io([])), 2);
});
`,
  data: `const E = [
  ['c', '2026-03-01T10:00:10Z', 'build', { targets: 8 }],
  ['b', '2026-03-01T10:00:10Z', 'deploy', { files: 5 }],
  ['a', '2026-03-01T10:01:00Z', 'build', { cached: 3, targets: 3 }],
  ['d', '2026-03-01T10:00:05Z', 'request', { calls: 40 }],
  ['e', '2026-03-01T10:05:00Z', 'build', { targets: 12 }],
];
const row = (id, time, kind) => \`\${id}\\t2026-03-01T\${time}Z\\t\${kind}\\n\`;
const ALL = row('d', '10:00:05', 'request') + row('b', '10:00:10', 'deploy') + row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build');
const json = (rows) => \`\${JSON.stringify(rows, null, 2)}\\n\`;`,
  cases: `  ['ids: by time, ties by id', async (ctx) => {
    const r = ctx.cli(['ids', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, ALL);
    assert.equal(r.err, '');
  }],
  ['ids: options either side, standard input', async (ctx) => {
    const f = file(ctx);
    const want = row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build');
    assert.equal(ctx.cli(['ids', f, '--kind', 'build']).out, want);
    assert.equal(ctx.cli(['ids', '--kind', 'build', f]).out, want);
    assert.equal(ctx.cli(['ids', '--kind=build', f]).out, want);
    assert.equal(ctx.cli(['ids', '-', '--kind', 'build'], LOG).out, want);
  }],
  ['ids --kind is an exact name', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--kind', 'deploy']).out, row('b', '10:00:10', 'deploy'));
    assert.equal(ctx.cli(['ids', f, '--kind', 'buil']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'Build']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'none']).code, 0);
  }],
  ['ids --window', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T10:00:10Z..2026-03-01T10:01:00Z']).out, row('b', '10:00:10', 'deploy') + row('c', '10:00:10', 'build'));
    assert.equal(ctx.cli(['ids', f, '--window', '..2026-03-01T10:00:10Z']).out, row('d', '10:00:05', 'request'));
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T10:01:00Z..']).out, row('a', '10:01:00', 'build') + row('e', '10:05:00', 'build'));
    assert.equal(ctx.cli(['ids', f, '--window', '..']).out, ALL);
    assert.equal(ctx.cli(['ids', f, '--window', '2026-03-01T11:00:00Z..']).out, '');
    assert.equal(ctx.cli(['ids', f, '--kind', 'build', '--window', '2026-03-01T10:00:10Z..2026-03-01T10:05:00Z']).out, row('c', '10:00:10', 'build') + row('a', '10:01:00', 'build'));
  }],
  ['ids --top --by', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--top', '2', '--by', 'targets']).out, '1\\te\\t12\\n2\\tc\\t8\\n');
    assert.equal(ctx.cli(['ids', f, '--top', '10', '--by', 'files']).out, '1\\tb\\t5\\n');
    assert.equal(ctx.cli(['ids', f, '--by', 'targets', '--top', '1']).out, '1\\te\\t12\\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'targets', '--kind', 'build']).out, '1\\te\\t12\\n2\\tc\\t8\\n3\\ta\\t3\\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'targets', '--window', '..2026-03-01T10:01:00Z']).out, '1\\tc\\t8\\n');
    assert.equal(ctx.cli(['ids', f, '--top', '3', '--by', 'nothing']).out, '');
  }],
  ['ids --format json', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['ids', f, '--format', 'text']).out, ALL);
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--window', '..2026-03-01T10:00:10Z']).out, json([{ id: 'd', kind: 'request', time: '2026-03-01T10:00:05Z' }]));
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--top', '1', '--by', 'targets']).out, json([{ id: 'e', rank: 1, value: 12 }]));
    assert.equal(ctx.cli(['ids', f, '--format', 'json', '--kind', 'none']).out, '[]\\n');
    assert.equal(ctx.cli(['ids', f, '--format', 'json']).out, json([{ id: 'd', kind: 'request', time: '2026-03-01T10:00:05Z' }, { id: 'b', kind: 'deploy', time: '2026-03-01T10:00:10Z' }, { id: 'c', kind: 'build', time: '2026-03-01T10:00:10Z' }, { id: 'a', kind: 'build', time: '2026-03-01T10:01:00Z' }, { id: 'e', kind: 'build', time: '2026-03-01T10:05:00Z' }]));
  }],
  ['ids: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--top', '2'], ['--by', 'targets'], ['--top', '0', '--by', 'x'], ['--top', 'x', '--by', 'x'], ['--top', '1', '--by', ''], ['--window', 'x'], ['--window', '2026-03-01T10:05:00Z..2026-03-01T10:00:00Z'], ['--window', '2026-03-01T10:05:00Z'], ['--format', 'xml'], ['--kind'], ['--bogus']]) {
      const r = ctx.cli(['ids', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['ids']).code, 2);
    assert.equal(ctx.cli(['ids', '/nonexistent/f']).code, 2);
  }],
  ['ids: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(\`\${LOG}\\n{"id":"q"}\\n\`);
    const r = ctx.cli(['ids', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, ALL);
    assert.match(r.err, /^line 7: missing-field$/m);
    const s = ctx.cli(['ids', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['ids', ctx.file('')]).out, '');
  }],`,
  helpers: `const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\\n') + '\\n';
const file = (ctx) => ctx.file(LOG);`,
  dynCall: `async (ctx) => cliRules(ctx, 'ids', { bad: [['--top', '0', '--by', 'x'], ['--kind'], ['--window', 'x']] })`,
  mutWorks: ['a.t - b.t || compareStr(a.id, b.id)', 'a.t - b.t'],
  mutRules: { file: 'src/cli/ids.js', op: 'append', text: 'export const startedAt = Date.now();\n' },
};

const C = {
  id: 'C6', summary: 'span subcommand', file: 'span', sub: 'span',
  prompt: `Step C6. A subcommand that tells the span of a log.

Add the subcommand \`span <file> [--count SPEC] [--rate NAME] [--unit UNIT] [--format text|json] [--strict]\` in \`src/cli/span.js\`.
Options may stand before or after the file; \`-\` as the file means standard input. Build it on the modules of this set and of
the earlier steps: \`byCount\` and \`parseCountSpec\` of \`src/filters/by-count.js\`, \`rateOf\` and \`peakRate\` of \`src/agg/rate.js\`,
\`formatJson\` of \`src/format/json.js\`, the shared argument reader and loader of the tool.

What it does, in this order:

1. \`--count SPEC\` keeps the events whose count lies in the range written as \`parseCountSpec\` reads it (for example
   \`files:3..12\`); a spec that cannot be read, or that \`parseCountSpec\` refuses, is a usage error.
2. It finds the earliest and the latest event of those left (by \`t\`) and the time between them in milliseconds, \`spanMs\` (0 for
   no events or one).
3. \`--rate NAME\` (a count name) adds the rate of that count: without \`--unit\` the \`rate\` of \`rateOf\` over the remaining events;
   with \`--unit UNIT\` (\`minute\`, \`hour\` or \`day\`) the peak period of \`peakRate\` instead. \`--unit\` without \`--rate\` is a usage
   error, as is any other unit or an empty name.
4. \`--format text\` (the default) prints these lines, each ending in a newline: \`first: <time or ->\`, \`last: <time or ->\`,
   \`span: <duration>\`, where the duration is written as a space-separated list of the parts \`<n>d\`, \`<n>h\`, \`<n>m\`, \`<n>s\`, \`<n>ms\` of
   \`spanMs\`, leaving out the parts that are 0 (\`0s\` for a span of 0; for example \`2m 30s\`, \`1d 1h\`, \`250ms\`); then, with \`--rate\`,
   one more line: \`rate <name>: <rate>\` without \`--unit\`, \`peak <name>: <key> <rate>\` with it (\`peak <name>: -\` when there are no
   events). \`--format json\` prints \`formatJson\` of \`{ first, last, spanMs }\` (null for \`first\` and \`last\` of no events) with \`rate\`
   (the number) added with \`--rate\` alone and \`peak\` (the entry of \`peakRate\`, or null) with \`--rate\` and \`--unit\`. Any other format
   is a usage error.

Add tests for it.
`,
  code: `import { peakRate, rateOf } from '../agg/rate.js';
import { byCount, parseCountSpec } from '../filters/by-count.js';
import { formatJson } from '../format/json.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

function readSpec(text) {
  try {
    return parseCountSpec(text);
  } catch {
    return undefined;
  }
}

function duration(ms) {
  const parts = [];
  let rest = ms;
  for (const [unit, size] of [['d', 86400000], ['h', 3600000], ['m', 60000], ['s', 1000], ['ms', 1]]) {
    const n = Math.floor(rest / size);
    rest -= n * size;
    if (n > 0) parts.push(\`\${n}\${unit}\`);
  }
  return parts.length === 0 ? '0s' : parts.join(' ');
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      count: readSpec,
      format: (v) => (v === 'text' || v === 'json' ? v : undefined),
      rate: (v) => (v === '' ? undefined : v),
      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'span', p.error);
  if (p.opts.unit && !p.opts.rate) return usage(io, 'span', '--unit needs --rate');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'span', r.message);
  if (r.code) return r.code;
  const events = p.opts.count ? byCount(r.events, p.opts.count) : r.events;
  const ts = events.map((e) => e.t);
  const first = events.length === 0 ? null : events.find((e) => e.t === Math.min(...ts)).time;
  const last = events.length === 0 ? null : events.find((e) => e.t === Math.max(...ts)).time;
  const spanMs = events.length === 0 ? 0 : Math.max(...ts) - Math.min(...ts);
  const name = p.opts.rate;
  const rate = name && !p.opts.unit ? rateOf(events, name).rate : undefined;
  const peak = name && p.opts.unit ? peakRate(events, name, p.opts.unit) : undefined;
  if (p.opts.format === 'json') {
    const out = { first, last, spanMs };
    if (rate !== undefined) out.rate = rate;
    if (peak !== undefined) out.peak = peak;
    io.out(formatJson(out));
    return 0;
  }
  io.out(\`first: \${first ?? '-'}\\nlast: \${last ?? '-'}\\nspan: \${duration(spanMs)}\\n\`);
  if (rate !== undefined) io.out(\`rate \${name}: \${rate}\\n\`);
  if (name && p.opts.unit) io.out(peak ? \`peak \${name}: \${peak.key} \${peak.rate}\\n\` : \`peak \${name}: -\\n\`);
  return 0;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/span.js';

const LOG = '{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":60}}\\n{"id":"b","time":"2026-03-01T10:01:00Z","kind":"x","counts":{"n":60}}\\n';
const io = (out) => ({ err: () => {}, out: (s) => out.push(s), readText: () => LOG });

test('first, last and span', () => {
  const out = [];
  assert.equal(run(['f'], io(out)), 0);
  assert.equal(out.join(''), 'first: 2026-03-01T10:00:00Z\\nlast: 2026-03-01T10:01:00Z\\nspan: 1m\\n');
});

test('rate and usage errors', () => {
  const out = [];
  assert.equal(run(['f', '--rate', 'n'], io(out)), 0);
  assert.match(out.join(''), /rate n: 2/);
  assert.equal(run(['f', '--unit', 'hour'], io([])), 2);
});
`,
  data: `const E = [
  ['a', '2026-03-01T10:00:00Z', 'x', { n: 60 }],
  ['b', '2026-03-01T10:00:30Z', 'x', { n: 60 }],
  ['c', '2026-03-01T10:01:00Z', 'x', { n: 30 }],
  ['d', '2026-03-01T10:02:30Z', 'x', { n: 60, other: 5 }],
];
const T = (s) => \`2026-03-01T\${s}Z\`;
const head = (a, b, d) => \`first: \${a}\\nlast: \${b}\\nspan: \${d}\\n\`;
const json = (o) => \`\${JSON.stringify(o, null, 2)}\\n\`;`,
  cases: `  ['span: first, last and the duration', async (ctx) => {
    const r = ctx.cli(['span', file(ctx)]);
    assert.equal(r.code, 0);
    assert.equal(r.out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.equal(r.err, '');
  }],
  ['span: the way durations are written', async (ctx) => {
    const run = (times) => ctx.cli(['span', ctx.file(times.map((t, i) => line(\`e\${i}\`, t, 'x')).join('\\n'))]).out;
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T11:02:05Z']), head('2026-03-01T10:00:00Z', '2026-03-01T11:02:05Z', '1h 2m 5s'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:00:00.250Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:00.250Z', '250ms'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-02T11:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-02T11:00:00Z', '1d 1h'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:00:01.001Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:01.001Z', '1s 1ms'));
    assert.equal(run(['2026-03-01T10:00:00Z', '2026-03-01T10:01:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:01:00Z', '1m'));
    assert.equal(run(['2026-03-01T10:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:00:00Z', '0s'));
    assert.equal(run(['2026-03-01T10:05:00Z', '2026-03-01T10:00:00Z']), head('2026-03-01T10:00:00Z', '2026-03-01T10:05:00Z', '5m'));
  }],
  ['span: no events, options either side, standard input', async (ctx) => {
    assert.equal(ctx.cli(['span', ctx.file('')]).out, head('-', '-', '0s'));
    const want = head(T('10:00:00'), T('10:02:30'), '2m 30s');
    assert.equal(ctx.cli(['span', '-'], LOG).out, want);
    assert.equal(ctx.cli(['span', '--strict', file(ctx)]).out, want);
    assert.equal(ctx.cli(['span', file(ctx), '--strict']).out, want);
  }],
  ['span --count', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--count', 'n:50..']).out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.equal(ctx.cli(['span', f, '--count', 'n:..40']).out, head(T('10:01:00'), T('10:01:00'), '0s'));
    assert.equal(ctx.cli(['span', f, '--count', 'n:61..']).out, head('-', '-', '0s'));
    assert.equal(ctx.cli(['span', f, '--count', 'other:1..9']).out, head(T('10:02:30'), T('10:02:30'), '0s'));
    assert.equal(ctx.cli(['span', '--count=n:30..30', f]).out, head(T('10:01:00'), T('10:01:00'), '0s'));
  }],
  ['span --rate', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--rate', 'n']).out, \`\${head(T('10:00:00'), T('10:02:30'), '2m 30s')}rate n: 1.4\\n\`);
    assert.equal(ctx.cli(['span', f, '--rate', 'other']).out.split('\\n')[3], 'rate other: 0.033');
    assert.equal(ctx.cli(['span', f, '--rate', 'nothing']).out.split('\\n')[3], 'rate nothing: 0');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--count', 'n:50..']).out.split('\\n')[3], 'rate n: 1.2');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--count', 'n:..40']).out.split('\\n')[3], 'rate n: 0');
  }],
  ['span --rate --unit', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'minute']).out, \`\${head(T('10:00:00'), T('10:02:30'), '2m 30s')}peak n: \${T('10:00:00')} 2\\n\`);
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'hour']).out.split('\\n')[3], \`peak n: \${T('10:00:00')} 0.0583\`);
    assert.equal(ctx.cli(['span', f, '--unit', 'day', '--rate', 'n', '--count', 'n:61..']).out.split('\\n')[3], 'peak n: -');
    assert.equal(ctx.cli(['span', f, '--rate', 'n', '--unit', 'minute', '--count', 'n:..40']).out.split('\\n')[3], \`peak n: \${T('10:01:00')} 0.5\`);
  }],
  ['span --format json', async (ctx) => {
    const f = file(ctx);
    assert.equal(ctx.cli(['span', f, '--format', 'text']).out, ctx.cli(['span', f]).out);
    assert.equal(ctx.cli(['span', f, '--format', 'json']).out, json({ first: T('10:00:00'), last: T('10:02:30'), spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--rate', 'n']).out, json({ first: T('10:00:00'), last: T('10:02:30'), rate: 1.4, spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--rate', 'n', '--unit', 'minute']).out, json({ first: T('10:00:00'), last: T('10:02:30'), peak: { key: T('10:00:00'), rate: 2, total: 120 }, spanMs: 150000 }));
    assert.equal(ctx.cli(['span', f, '--format', 'json', '--count', 'n:61..', '--rate', 'n', '--unit', 'hour']).out, json({ first: null, last: null, peak: null, spanMs: 0 }));
  }],
  ['span: usage errors write nothing to stdout', async (ctx) => {
    const f = file(ctx);
    for (const bad of [['--unit', 'hour'], ['--rate', 'n', '--unit', 'week'], ['--rate', ''], ['--rate'], ['--count', 'x'], ['--count', 'n:5..3'], ['--count', 'n:a..'], ['--format', 'xml'], ['--bogus']]) {
      const r = ctx.cli(['span', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['span']).code, 2);
    assert.equal(ctx.cli(['span', '/nonexistent/f']).code, 2);
  }],
  ['span: invalid lines and --strict', async (ctx) => {
    const g = ctx.file(\`\${LOG}[1]\\n\`);
    const r = ctx.cli(['span', g]);
    assert.equal(r.code, 0);
    assert.equal(r.out, head(T('10:00:00'), T('10:02:30'), '2m 30s'));
    assert.match(r.err, /^line 5: bad-json$/m);
    const s = ctx.cli(['span', g, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
  }],`,
  helpers: `const LOG = E.map(([id, time, kind, counts]) => line(id, time, kind, counts)).join('\\n') + '\\n';
const file = (ctx) => ctx.file(LOG);`,
  dynCall: `async (ctx) => cliRules(ctx, 'span', { json: false, bad: [['--unit', 'hour'], ['--rate']] })`,
  mutWorks: ["parts.length === 0 ? '0s'", "parts.length === 0 ? '0ms'"],
  mutRules: { file: 'package.json', from: '"private": true,', op: 'edit', to: '"private": true,\n  "dependencies": { "left-pad": "1.0.0" },' },
};

const ALL = { A, B, C };
export function build(k) {
  const P = ALL[k];
  const works = `import assert from 'node:assert/strict';
import { runCases, line } from '../lib/h.mjs';

${P.data}
${P.helpers}
await runCases('${P.id}.works', [
${P.cases}
]);
`;
  const file = `src/cli/${P.file}.js`;
  return [{ id: P.id, summary: P.summary, prompt: P.prompt, files: { [file]: P.code, [`test/${P.file}-cli.test.js`]: P.test }, works, dyn: `async (ctx) => {\n  ${P.dynCall.replace('async (ctx) => ', '')};\n}`, mutants: { works: { file, from: P.mutWorks[0], op: 'edit', to: P.mutWorks[1] }, rules: P.mutRules } }];
}
