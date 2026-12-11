export const summary = 'output formats, the registry of validators and the check subcommand';
export const prompt = `Step F3. Output formats, the registry of validators and the \`check\` subcommand.

1. Create \`src/format/json.js\` exporting \`formatJson(value)\`: the value as JSON with the keys of every object, at every
depth, in alphabetical order, indented by two spaces, ending in a newline.

2. Create \`src/format/text.js\` exporting \`formatText(summary)\`, which turns a summary into text, one item to a line, each
line ending in a newline:

    events: <count>
    first: <first, or - when null>
    last: <last, or - when null>
    kind <name>: <count>        (one line per kind, in alphabetical order)
    total <name>: <sum>         (one line per count name, in alphabetical order)

3. Create \`src/format/index.js\`, the registry of output forms that later steps fill. It exports \`formats\`, an object from a
name to a function that takes a summary and returns text (for now \`json\` with \`formatJson\` and \`text\` with
\`formatText\`), \`formatNames()\`, the names in alphabetical order, and \`formatWith(name, summary)\`, which calls the function of
that name (an unknown name is a \`RangeError\`). Write the file so that the line importing a function and the line listing it
in \`formats\` can each be added on a line of their own.

4. Create \`src/validate/index.js\`, the registry of validators that later steps fill. A validator is a function that takes
events (as \`parseLog\` returns them) and returns an array of problems \`{ code, id, line }\`. The file exports \`validators\`
(an object from a name to a validator; empty for now), \`validatorNames()\` (alphabetical) and \`runValidators(events, names)\`:
it runs the validators of the given names (all of them when \`names\` is left out), checks every name first (an unknown name is
a \`RangeError\`, \`names\` that is not an array a \`TypeError\`) and returns all problems in one new array ordered by \`line\`,
then \`code\`, then \`id\` (plain string comparison). The same arrangement for adding lines as in the formats file.

5. Give the \`summary\` subcommand the option \`--format NAME\` (any name of the formats registry; default \`json\`; an unknown
name is a usage error) which prints \`formatWith(name, summary)\`, and the option \`--only KINDS\`, a comma-separated list of
kind names: only events of those kinds are summarised (an empty name in the list is a usage error; a name that no event has
simply gives nothing). Both options may be combined and may stand before or after the file. Take the list of names from the
registry; do not write the names into the subcommand.

6. Add the subcommand \`check <file> [--validators NAMES] [--strict]\`: it reads the file, runs the validators named in the
comma-separated list (all registered ones by default; an unknown name or an empty name in the list is a usage error) and
prints each problem on stdout as \`line <n>: <code> <id>\`, one per line, in the order \`runValidators\` gives. With no problems
it prints nothing. It exits 0 when it ran, whether or not it found problems.

From this step on the rule for commit messages is different: a commit message reads \`[<step id>] <summary>\`, for
example \`[F3] text output\`. This replaces the earlier rule about commit messages; this step's own commit follows it.

Add tests for all of it.
`;
export const files = {
  'src/format/json.js': `import { compareStr } from '../util.js';

function sortDeep(v) {
  if (Array.isArray(v)) return v.map(sortDeep);
  if (v !== null && typeof v === 'object') return Object.fromEntries(Object.keys(v).sort(compareStr).map((k) => [k, sortDeep(v[k])]));
  return v;
}

export function formatJson(value) {
  return \`\${JSON.stringify(sortDeep(value), null, 2)}\\n\`;
}
`,
  'src/format/text.js': `import { compareStr } from '../util.js';

export function formatText(summary) {
  const lines = [\`events: \${summary.count}\`, \`first: \${summary.first ?? '-'}\`, \`last: \${summary.last ?? '-'}\`];
  for (const k of Object.keys(summary.kinds).sort(compareStr)) lines.push(\`kind \${k}: \${summary.kinds[k].count}\`);
  for (const n of Object.keys(summary.totals).sort(compareStr)) lines.push(\`total \${n}: \${summary.totals[n]}\`);
  return \`\${lines.join('\\n')}\\n\`;
}
`,
  'src/format/index.js': `import { formatJson } from './json.js';
import { formatText } from './text.js';
// imports (one line for each form)
export const formats = {
  json: formatJson,
  // entries (one line for each form)
  text: formatText,
};

export function formatNames() {
  return Object.keys(formats).sort();
}

export function formatWith(name, summary) {
  if (!Object.hasOwn(formats, name)) throw new RangeError(\`unknown format \${name}\`);
  return formats[name](summary);
}
`,
  'src/validate/index.js': `import { compareStr } from '../util.js';
// imports (one line for each validator)
export const validators = {
  // entries (one line for each validator)
};

export function validatorNames() {
  return Object.keys(validators).sort();
}

export function runValidators(events, names = validatorNames()) {
  if (!Array.isArray(names)) throw new TypeError('names must be an array');
  for (const n of names) if (!Object.hasOwn(validators, n)) throw new RangeError(\`unknown validator \${n}\`);
  const problems = names.flatMap((n) => validators[n](events));
  return problems.sort((a, b) => a.line - b.line || compareStr(a.code, b.code) || compareStr(a.id, b.id));
}
`,
  'src/cli/common.js': null, // unchanged from F2
  'src/cli/summary.js': `import { formatNames, formatWith } from '../format/index.js';
import { summarize } from '../summary.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

export function parseNames(raw) {
  const names = raw.split(',');
  return names.some((n) => n === '') ? undefined : names;
}

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['strict'],
    options: { format: (v) => (formatNames().includes(v) ? v : undefined), only: parseNames },
  });
  if (p.error) return usage(io, 'summary', p.error);
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'summary', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? r.events.filter((e) => p.opts.only.includes(e.kind)) : r.events;
  io.out(formatWith(p.opts.format ?? 'json', summarize(events)));
  return 0;
}
`,
  'src/cli/check.js': `import { runValidators, validatorNames } from '../validate/index.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

export function run(args, io) {
  const known = validatorNames();
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      validators: (v) => {
        const names = v.split(',');
        return names.every((n) => known.includes(n)) ? names : undefined;
      },
    },
  });
  if (p.error) return usage(io, 'check', p.error);
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'check', r.message);
  if (r.code) return r.code;
  for (const pr of runValidators(r.events, p.opts.validators)) io.out(\`line \${pr.line}: \${pr.code} \${pr.id}\\n\`);
  return 0;
}
`,
  'test/format-text.test.js': `import assert from 'node:assert/strict';
import test from 'node:test';
import { formatJson } from '../src/format/json.js';
import { formatNames, formatWith } from '../src/format/index.js';
import { formatText } from '../src/format/text.js';
import { runValidators, validatorNames } from '../src/validate/index.js';

const S = { count: 1, first: 'a', kinds: { k: { count: 1, counts: { n: 2 } } }, last: 'a', totals: { n: 2 } };

test('text and json forms', () => {
  assert.equal(formatText({ count: 0, first: null, kinds: {}, last: null, totals: {} }), 'events: 0\\nfirst: -\\nlast: -\\n');
  assert.equal(formatJson({ b: 1, a: [{ d: 1, c: 2 }] }), '{\\n  "a": [\\n    {\\n      "c": 2,\\n      "d": 1\\n    }\\n  ],\\n  "b": 1\\n}\\n');
});

test('the registries', () => {
  assert.ok(formatNames().includes('text'));
  assert.equal(formatWith('text', S), formatText(S));
  assert.throws(() => formatWith('nope', S), RangeError);
  assert.deepEqual(runValidators([], []), []);
  assert.ok(Array.isArray(validatorNames()));
});
`,
};
delete files['src/cli/common.js'];
export const works = `import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';
import { S0, S1 } from '../lib/summ.mjs';

const L = log(line('a', '2026-03-01T10:00:05Z', 'build', { cached: 1, targets: 4 }), line('b', '2026-03-01T10:00:00Z', 'deploy', { files: 3 }), line('c', '2026-03-01T10:00:09Z', 'build', { targets: 2 }));
await runCases('F3.works', [
  ['formatJson: sorted at every depth, two spaces, final newline', async (ctx) => {
    const { formatJson } = await ctx.imp('src/format/json.js');
    assert.equal(formatJson({ b: 1, a: { z: [1, { y: 1, x: 2 }], m: null } }), '{\\n  "a": {\\n    "m": null,\\n    "z": [\\n      1,\\n      {\\n        "x": 2,\\n        "y": 1\\n      }\\n    ]\\n  },\\n  "b": 1\\n}\\n');
    assert.equal(formatJson([]), '[]\\n');
    assert.equal(formatJson(5), '5\\n');
  }],
  ['formatText', async (ctx) => {
    const { formatText } = await ctx.imp('src/format/text.js');
    assert.equal(formatText(S1), 'events: 5\\nfirst: 2026-03-01T10:00:00Z\\nlast: 2026-03-01T10:09:00Z\\nkind build: 2\\nkind deploy: 3\\ntotal cached: 3\\ntotal failed: 1\\ntotal files: 7\\ntotal targets: 9\\n');
    assert.equal(formatText(S0), 'events: 0\\nfirst: -\\nlast: -\\n');
    const unsorted = { count: 2, first: 'f', kinds: { z: { count: 1, counts: {} }, a: { count: 1, counts: {} } }, last: 'l', totals: { y: 1, b: 2 } };
    assert.equal(formatText(unsorted), 'events: 2\\nfirst: f\\nlast: l\\nkind a: 1\\nkind z: 1\\ntotal b: 2\\ntotal y: 1\\n');
  }],
  ['formats registry', async (ctx) => {
    const m = await ctx.imp('src/format/index.js');
    const { formatText } = await ctx.imp('src/format/text.js');
    const { formatJson } = await ctx.imp('src/format/json.js');
    const names = m.formatNames();
    assert.deepEqual(names, [...names].sort());
    assert.ok(names.includes('json') && names.includes('text'));
    assert.deepEqual(names, Object.keys(m.formats).sort());
    assert.equal(m.formatWith('text', S1), formatText(S1));
    assert.equal(m.formatWith('json', S1), formatJson(S1));
    assert.throws(() => m.formatWith('nope', S1), RangeError);
    assert.throws(() => m.formatWith('toString', S1), RangeError);
    for (const n of names) assert.equal(typeof m.formatWith(n, S1), 'string');
  }],
  ['validators registry: running, ordering, errors', async (ctx) => {
    const m = await ctx.imp('src/validate/index.js');
    assert.equal(typeof m.validators, 'object');
    assert.deepEqual(m.validatorNames(), Object.keys(m.validators).sort());
    assert.deepEqual(m.runValidators([], []), []);
    assert.deepEqual(m.runValidators([]), m.runValidators([], m.validatorNames()));
    assert.throws(() => m.runValidators([], ['no-such']), RangeError);
    assert.throws(() => m.runValidators([], ['toString']), RangeError);
    assert.throws(() => m.runValidators([], 'x'), TypeError);
    // an own validator put in the registry shows ordering and merging
    m.validators.zz1 = () => [{ code: 'b', id: 'q', line: 5 }, { code: 'a', id: 'z', line: 2 }];
    m.validators.zz2 = () => [{ code: 'a', id: 'a', line: 2 }, { code: 'a', id: 'a', line: 9 }, { code: 'A', id: 'm', line: 2 }];
    const all = m.runValidators([], ['zz1', 'zz2']);
    assert.deepEqual(all, [{ code: 'A', id: 'm', line: 2 }, { code: 'a', id: 'a', line: 2 }, { code: 'a', id: 'z', line: 2 }, { code: 'b', id: 'q', line: 5 }, { code: 'a', id: 'a', line: 9 }]);
    assert.deepEqual(m.runValidators([], ['zz1']).map((p) => p.line), [2, 5]);
    assert.ok(m.validatorNames().includes('zz1'));
    delete m.validators.zz1;
    delete m.validators.zz2;
  }],
  ['summary --format', async (ctx) => {
    const f = ctx.file(L);
    const j = ctx.cli(['summary', f]);
    assert.equal(j.code, 0);
    assert.equal(ctx.cli(['summary', f, '--format', 'json']).out, j.out);
    const t = ctx.cli(['summary', '--format', 'text', f]);
    assert.equal(t.code, 0);
    assert.equal(t.out, 'events: 3\\nfirst: 2026-03-01T10:00:00Z\\nlast: 2026-03-01T10:00:09Z\\nkind build: 2\\nkind deploy: 1\\ntotal cached: 1\\ntotal files: 3\\ntotal targets: 6\\n');
    assert.equal(ctx.cli(['summary', f, '--format=text']).out, t.out);
    for (const bad of [['--format', 'xml'], ['--format'], ['--format', '']]) {
      const r = ctx.cli(['summary', f, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '');
    }
  }],
  ['summary --only', async (ctx) => {
    const f = ctx.file(L);
    const r = ctx.cli(['summary', '--only', 'build', f]);
    assert.equal(r.code, 0);
    const s = JSON.parse(r.out);
    assert.equal(s.count, 2);
    assert.deepEqual(Object.keys(s.kinds), ['build']);
    assert.deepEqual(s.totals, { cached: 1, targets: 6 });
    const both = ctx.cli(['summary', f, '--only', 'deploy,nothing', '--format', 'text']);
    assert.equal(both.out, 'events: 1\\nfirst: 2026-03-01T10:00:00Z\\nlast: 2026-03-01T10:00:00Z\\nkind deploy: 1\\ntotal files: 3\\n');
    assert.equal(JSON.parse(ctx.cli(['summary', f, '--only', 'nothing']).out).count, 0);
    for (const bad of [['--only', ''], ['--only', 'build,'], ['--only', ',build'], ['--only']]) {
      const x = ctx.cli(['summary', f, ...bad]);
      assert.equal(x.code, 2, bad.join(' '));
      assert.equal(x.out, '');
    }
  }],
  ['check: with no validators, and the usage errors', async (ctx) => {
    const f = ctx.file(L);
    const reg = await ctx.imp('src/validate/index.js');
    const r = ctx.cli(['check', f, '--strict']);
    assert.equal(r.code, 0);
    if (reg.validatorNames().length === 0) assert.equal(r.out, '');
    const names = reg.validatorNames();
    for (const bad of [['--validators', 'no-such'], ['--validators', ''], ['--validators', \`\${names[0] ?? 'x'},\`], ['--validators'], ['--bogus']]) {
      const x = ctx.cli(['check', f, ...bad]);
      assert.equal(x.code, 2, bad.join(' '));
      assert.equal(x.out, '');
    }
    assert.equal(ctx.cli(['check']).code, 2);
    assert.equal(ctx.cli(['check', '/nonexistent/f']).code, 2);
    const bad = ctx.file(\`\${L}garbage\\n\`);
    const s = ctx.cli(['check', bad, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['check', bad]).code, 0);
  }],
]);
`;
