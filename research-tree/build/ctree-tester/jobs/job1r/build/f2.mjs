export const summary = 'summary of events, the argument reader, the tool and the kind registry';
export const prompt = `Step F2. The summary, the command line tool, the argument reader and the registry of kinds.

1. Create \`src/summary.js\` exporting \`summarize(events)\` for events as \`parseLog\` returns them. It returns
\`{ count, first, kinds, last, totals }\`: \`count\` the number of events; \`first\` and \`last\` the \`time\` strings of the
earliest and the latest event by \`t\` (null for both when there are none; on equal \`t\` the earlier line wins for
\`first\` and the later line for \`last\`); \`kinds\` an object with one entry per kind, \`{ count, counts }\`, where \`counts\`
sums each count name over the events of that kind; \`totals\` the same sums over all events. Every object in the result has
its keys in alphabetical order (the \`kinds\` and \`totals\` keys too). Use the helpers of \`src/util.js\`.

2. Create \`src/cli/args.js\` exporting \`parseArgs(argv, spec)\` for the subcommands to share. \`spec\` is
\`{ flags, options, files }\`, each part optional: \`flags\` an array of names, \`options\` an object from name to a parser
function (it takes the text of the value and returns the parsed value, or \`undefined\` when the text is not acceptable),
\`files\` the number of file arguments wanted (default 1). The result is \`{ error }\` or \`{ files, opts }\`:

- \`--name\` for a flag sets \`opts.name\` to \`true\`; \`--name value\` or \`--name=value\` for an option sets \`opts.name\` to the
  parsed value (a repeated option: the last one counts). \`opts\` has its keys in alphabetical order; options and files may
  come in any order.
- The argument \`--\` ends the options: all that follows are files. The argument \`-\` alone is a file (standard input).
- Errors, the first found going left to right, as \`{ error: <text> }\`: \`unknown option --name\` (also for any other
  argument that begins with a single \`-\` and is longer than \`-\`: \`unknown option -x\`), \`missing value for --name\` (an
  option as the last argument), \`bad value for --name\` (the parser gave \`undefined\`). After the scan, a wrong number of
  files is \`expected 1 file\` or \`expected 2 files\` (the number wanted, singular only for 1).

3. Create the tool \`bin/evlog.js\`, run as \`node bin/evlog.js <subcommand> [arguments]\`. For a subcommand name it loads
\`src/cli/<name>.js\`, which exports \`run(args, io)\` and returns the exit code; \`io\` has \`out(text)\` and \`err(text)\`
(write to stdout and stderr) and \`readText(path)\` (the text of a file; the path \`-\` means standard input; it throws if
the file cannot be read). A name that is missing, malformed (not lower-case letters and hyphens) or has no such module is
refused with a short message on stderr and exit code 2. \`node bin/evlog.js --version\` prints \`evlog <version>\` and a newline
(the version from \`package.json\`) and exits 0.

4. Add the first subcommand, \`src/cli/summary.js\`: \`summary <file> [--strict]\` reads the file with \`parseLog\` and prints the
summary as JSON. Options may stand before or after the file. Invalid lines are listed on stderr, one per line, as the
standing rules say.

5. Create \`src/kinds/index.js\`, the registry of readers of event kinds that later steps fill. It exports \`readers\`, an object
from a kind name to the function that reads that kind from a text (empty for now), \`readKind(name, text)\`, which calls the
reader of that name (an unknown name is a \`RangeError\`), and \`kindNames()\`, the names in \`readers\` in alphabetical order.
Write the file so that the line importing a reader and the line listing it in \`readers\` can each be added on a line of
their own.

Add tests for all of it.
`;
export const files = {
  'src/summary.js': `import { sortedObject, sumCounts } from './util.js';

export function summarize(events) {
  const kinds = new Map();
  let first = null;
  let last = null;
  for (const e of events) {
    if (!kinds.has(e.kind)) kinds.set(e.kind, { count: 0, list: [] });
    const k = kinds.get(e.kind);
    k.count += 1;
    k.list.push(e.counts);
    if (first === null || e.t < first.t) first = e;
    if (last === null || e.t >= last.t) last = e;
  }
  const kindObj = {};
  for (const [name, k] of kinds) kindObj[name] = { count: k.count, counts: sumCounts(k.list) };
  return {
    count: events.length,
    first: first ? first.time : null,
    kinds: sortedObject(kindObj),
    last: last ? last.time : null,
    totals: sumCounts(events.map((e) => e.counts)),
  };
}
`,
  'src/kinds/index.js': `// imports (one line for each reader)
export const readers = {
  // entries (one line for each reader)
};

export function readKind(name, text) {
  if (!Object.hasOwn(readers, name)) throw new RangeError(\`unknown kind \${name}\`);
  return readers[name](text);
}

export function kindNames() {
  return Object.keys(readers).sort();
}
`,
  'src/cli/args.js': `import { sortedObject } from '../util.js';

export function parseArgs(argv, { flags = [], options = {}, files = 1 } = {}) {
  const found = [];
  const opts = {};
  let rest = false;
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (rest || a === '-' || !a.startsWith('-')) {
      found.push(a);
    } else if (a === '--') {
      rest = true;
    } else if (a.startsWith('--')) {
      const eq = a.indexOf('=');
      const name = eq < 0 ? a.slice(2) : a.slice(2, eq);
      if (eq < 0 && flags.includes(name)) {
        opts[name] = true;
      } else if (Object.hasOwn(options, name)) {
        let raw;
        if (eq >= 0) {
          raw = a.slice(eq + 1);
        } else {
          i += 1;
          raw = argv[i];
          if (raw === undefined) return { error: \`missing value for --\${name}\` };
        }
        const v = options[name](raw);
        if (v === undefined) return { error: \`bad value for --\${name}\` };
        opts[name] = v;
      } else {
        return { error: \`unknown option --\${name}\` };
      }
    } else {
      return { error: \`unknown option \${a}\` };
    }
  }
  if (found.length !== files) return { error: \`expected \${files} file\${files === 1 ? '' : 's'}\` };
  return { files: found, opts: sortedObject(opts) };
}
`,
  'src/cli/common.js': `import { parseLog } from '../parse.js';

export function usage(io, name, message) {
  io.err(\`evlog \${name}: \${message}\\n\`);
  return 2;
}

export function loadEvents(io, file, strict) {
  let text;
  try {
    text = io.readText(file);
  } catch {
    return { code: 2, message: \`cannot read \${file}\` };
  }
  const { events, errors } = parseLog(text);
  for (const e of errors) io.err(\`line \${e.line}: \${e.code}\\n\`);
  if (strict && errors.length > 0) return { code: 3 };
  return { events };
}

export function printJson(io, value) {
  io.out(\`\${JSON.stringify(value, null, 2)}\\n\`);
}
`,
  'src/cli/summary.js': `import { summarize } from '../summary.js';
import { parseArgs } from './args.js';
import { loadEvents, printJson, usage } from './common.js';

export function run(args, io) {
  const p = parseArgs(args, { flags: ['strict'] });
  if (p.error) return usage(io, 'summary', p.error);
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'summary', r.message);
  if (r.code) return r.code;
  printJson(io, summarize(r.events));
  return 0;
}
`,
  'bin/evlog.js': `#!/usr/bin/env node
import { readFileSync } from 'node:fs';

const io = {
  out: (s) => process.stdout.write(s),
  err: (s) => process.stderr.write(s),
  readText: (path) => readFileSync(path === '-' ? 0 : path, 'utf8'),
};

function fail(message) {
  process.stderr.write(\`evlog: \${message}\\nusage: evlog <subcommand> [args]\\n\`);
  process.exitCode = 2;
}

const name = process.argv[2];
if (name === '--version') {
  const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
  process.stdout.write(\`evlog \${pkg.version}\\n\`);
} else if (!name || !/^[a-z][a-z-]*$/.test(name)) {
  fail('missing or bad subcommand');
} else {
  let mod = null;
  try {
    mod = await import(new URL(\`../src/cli/\${name}.js\`, import.meta.url).href);
  } catch (e) {
    if (e.code !== 'ERR_MODULE_NOT_FOUND') throw e;
  }
  if (!mod || typeof mod.run !== 'function') {
    fail(\`unknown subcommand \${name}\`);
  } else {
    process.exitCode = await mod.run(process.argv.slice(3), io);
  }
}
`,
  'test/summary.test.js': `import assert from 'node:assert/strict';
import test from 'node:test';
import { parseArgs } from '../src/cli/args.js';
import { kindNames, readKind } from '../src/kinds/index.js';
import { parseLog } from '../src/parse.js';
import { summarize } from '../src/summary.js';

test('summary counts and sums', () => {
  const { events } = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":1}}\\n{"id":"b","time":"2026-03-01T10:00:05Z","kind":"y","counts":{"n":2}}\\n');
  const s = summarize(events);
  assert.equal(s.count, 2);
  assert.deepEqual(s.totals, { n: 3 });
  assert.equal(s.last, '2026-03-01T10:00:05Z');
});

test('parseArgs', () => {
  assert.deepEqual(parseArgs(['f', '--strict'], { flags: ['strict'] }), { files: ['f'], opts: { strict: true } });
  assert.deepEqual(parseArgs(['--n=3', 'f'], { options: { n: Number } }), { files: ['f'], opts: { n: 3 } });
  assert.deepEqual(parseArgs(['--x'], {}), { error: 'unknown option --x' });
});

test('the registry', () => {
  assert.throws(() => readKind('no-such-kind', ''), RangeError);
  assert.ok(Array.isArray(kindNames()));
});
`,
};
export const works = `import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const T = '2026-03-01T10:00:00Z';
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', T, 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
await runCases('F2.works', [
  ['summarize: counts, first, last, kinds, totals', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const { summarize } = await ctx.imp('src/summary.js');
    const s = summarize(parseLog(L).events);
    assert.deepEqual(s, { count: 3, first: T, kinds: { build: { count: 2, counts: { cached: 1, targets: 6 } }, deploy: { count: 1, counts: { files: 3 } } }, last: '2026-03-01T10:00:09Z', totals: { cached: 1, files: 3, targets: 6 } });
    assert.ok(sorted(s) && sorted(s.kinds) && sorted(s.totals) && sorted(s.kinds.build.counts));
  }],
  ['summarize: empty, ties on t, unsorted input', async (ctx) => {
    const { summarize } = await ctx.imp('src/summary.js');
    assert.deepEqual(summarize([]), { count: 0, first: null, kinds: {}, last: null, totals: {} });
    const ev = (id, time, line_) => ({ counts: {}, id, kind: 'k', line: line_, t: Date.parse(time), time });
    const s = summarize([ev('a', '2026-03-01T10:00:09Z', 1), ev('b', '2026-03-01T10:00:00.000Z', 2), ev('c', '2026-03-01T10:00:00Z', 3), ev('d', '2026-03-01T10:00:09.000Z', 4)]);
    assert.equal(s.first, '2026-03-01T10:00:00.000Z');
    assert.equal(s.last, '2026-03-01T10:00:09.000Z');
  }],
  ['parseArgs: flags, options, files in any order', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    const spec = { flags: ['strict', 'all'], options: { n: (v) => (/^\\d+$/.test(v) ? Number(v) : undefined), name: (v) => v } };
    assert.deepEqual(parseArgs(['f.jsonl'], spec), { files: ['f.jsonl'], opts: {} });
    assert.deepEqual(parseArgs(['--strict', 'f', '--n', '5'], spec), { files: ['f'], opts: { n: 5, strict: true } });
    assert.deepEqual(parseArgs(['--n=7', '--all', 'f', '--name=a=b'], spec), { files: ['f'], opts: { all: true, n: 7, name: 'a=b' } });
    assert.deepEqual(parseArgs(['--n', '1', 'f', '--n', '2'], spec), { files: ['f'], opts: { n: 2 } });
    const r = parseArgs(['--strict', '--n', '1', '--all', '--name', 'z', 'f'], spec);
    assert.deepEqual(Object.keys(r.opts), ['all', 'n', 'name', 'strict']);
  }],
  ['parseArgs: dashes and several files', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    assert.deepEqual(parseArgs(['-'], {}), { files: ['-'], opts: {} });
    assert.deepEqual(parseArgs(['--', '--strict'], { flags: ['strict'] }), { files: ['--strict'], opts: {} });
    assert.deepEqual(parseArgs(['a', 'b'], { files: 2 }), { files: ['a', 'b'], opts: {} });
    assert.deepEqual(parseArgs(['--strict', '--', '-x', 'b'], { flags: ['strict'], files: 2 }), { files: ['-x', 'b'], opts: { strict: true } });
  }],
  ['parseArgs: errors', async (ctx) => {
    const { parseArgs } = await ctx.imp('src/cli/args.js');
    const spec = { flags: ['strict'], options: { n: (v) => (/^\\d+$/.test(v) ? Number(v) : undefined) } };
    assert.deepEqual(parseArgs(['f', '--bogus'], spec), { error: 'unknown option --bogus' });
    assert.deepEqual(parseArgs(['f', '-x'], spec), { error: 'unknown option -x' });
    assert.deepEqual(parseArgs(['f', '--n'], spec), { error: 'missing value for --n' });
    assert.deepEqual(parseArgs(['f', '--n', 'x'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs(['f', '--n=x'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs([], spec), { error: 'expected 1 file' });
    assert.deepEqual(parseArgs(['a', 'b'], spec), { error: 'expected 1 file' });
    assert.deepEqual(parseArgs(['a'], { files: 2 }), { error: 'expected 2 files' });
    assert.deepEqual(parseArgs(['--bogus', '--n', 'x'], spec), { error: 'unknown option --bogus' });
    assert.deepEqual(parseArgs(['--n', 'x', '--bogus'], spec), { error: 'bad value for --n' });
    assert.deepEqual(parseArgs([], { files: 0 }), { files: [], opts: {} });
  }],
  ['the tool: dispatch, version, refusals', async (ctx) => {
    let r = ctx.cli(['--version']);
    assert.equal(r.code, 0);
    assert.match(r.out, /^evlog \\S+\\n$/);
    for (const argv of [[], ['Summary'], ['no-such-sub'], ['../x'], ['sum_mary']]) {
      r = ctx.cli(argv);
      assert.equal(r.code, 2, argv.join(' '));
      assert.equal(r.out, '');
      assert.ok(r.err.length > 0);
    }
  }],
  ['summary subcommand: json output, options either side of the file', async (ctx) => {
    const f = ctx.file(L);
    const a = ctx.cli(['summary', f]);
    assert.equal(a.code, 0);
    assert.equal(a.out, \`\${JSON.stringify(JSON.parse(a.out), null, 2)}\\n\`);
    assert.equal(JSON.parse(a.out).count, 3);
    assert.equal(ctx.cli(['summary', '--strict', f]).out, a.out);
    assert.equal(ctx.cli(['summary', f, '--strict']).out, a.out);
    assert.equal(ctx.cli(['summary', f, '--strict']).code, 0);
  }],
  ['summary subcommand: standard input and failures', async (ctx) => {
    const a = ctx.cli(['summary', '-'], L);
    assert.equal(a.code, 0);
    assert.equal(JSON.parse(a.out).count, 3);
    const bad = ctx.file(\`\${L}garbage\\n\`);
    let r = ctx.cli(['summary', bad, '--strict']);
    assert.equal(r.code, 3);
    assert.equal(r.out, '');
    assert.match(r.err, /^line 4: bad-json$/m);
    r = ctx.cli(['summary', bad]);
    assert.equal(r.code, 0);
    assert.equal(JSON.parse(r.out).count, 3);
    assert.equal(ctx.cli(['summary']).code, 2);
    assert.equal(ctx.cli(['summary', '/nonexistent/f']).code, 2);
    assert.equal(ctx.cli(['summary', bad, '--wat']).code, 2);
    assert.equal(ctx.cli(['summary', bad, '--wat']).out, '');
  }],
  ['the registry of kinds', async (ctx) => {
    const m = await ctx.imp('src/kinds/index.js');
    assert.equal(typeof m.readers, 'object');
    assert.throws(() => m.readKind('no-such-kind', ''), RangeError);
    assert.throws(() => m.readKind('toString', ''), RangeError);
    const names = m.kindNames();
    assert.ok(Array.isArray(names));
    assert.deepEqual(names, [...names].sort());
    assert.deepEqual(names, Object.keys(m.readers).sort());
    for (const n of names) assert.equal(typeof m.readers[n], 'function');
  }],
]);
`;
