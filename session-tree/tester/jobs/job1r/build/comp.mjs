// The "rows" subcommand that most steps add besides their module (a companion). One template, one configuration per step.
// A companion: { cmd, cols: [[name, 'num'|'str']], imports, flags, options (parseArgs option entries, code), pre (code, may return
// a usage message), rows (code of the body of rows(events, o)), load: 'events' | 'errors', fx (fixture tuples), base (argv after
// the file), rowsCheck (code of the body of async rows(ctx, events, o) in the check), specific: [[argv, rowsCheck code]], bad: [argv],
// text (the step-specific paragraphs of the prompt) }.

const q = (s) => JSON.stringify(s);

export function companion(C) {
  const colNames = C.cols.map((c) => c[0]);
  const prompt = `
Also add the subcommand \`${C.cmd}\` in \`src/cli/${C.cmd}.js\`, which shows ${C.what}. Its form is \`${C.cmd} <file> ${C.usage} [--sort KEY] [--desc] [--offset N] [--limit N] [--format text|json|csv] [--header] [--strict]\`; options may stand before or after the file and \`-\` as the file means standard input.

${C.text}

The command makes a list of rows, each with the columns ${colNames.map((c) => `\`${c}\``).join(', ')}, and then:

- \`--sort KEY\` orders the rows by the column KEY (any other KEY is a usage error): numbers by value, text by plain string comparison; rows that compare equal keep their earlier order. \`--desc\` (only together with \`--sort\`, else a usage error) reverses the comparison, rows that compare equal still keep their earlier order.
- \`--offset N\` (an integer of at least 0) drops the first N rows and then \`--limit N\` (an integer of at least 1) keeps at most N; other values are usage errors.
- \`--format text\` (the default) prints one line for each row: the values of the columns in the order given above, separated by tabs. \`--format csv\` the same with commas, a value that contains a comma, a double quote or a line break written in double quotes with the inner quotes doubled. \`--format json\` prints the list of rows as JSON objects with the column names as keys${C.localJson ? ' (keys in alphabetical order, indented by two spaces, ending in a newline)' : ', as \`formatJson\` (\`src/format/json.js\`) writes it'}. \`--header\` (text and csv only) prints first a line with the column names in the same form. No rows print nothing in text and csv (only the header line with \`--header\`) and \`[]\` in json; any other format is a usage error.
- \`--columns LIST\` (a comma-separated list of column names, each one of the columns, none twice, none empty; anything else is a usage error) prints only those columns, in the order of the list, in all three formats (the header and the json objects too); sorting may still use a column that is not printed.
- \`--count\` prints, instead of the rows, the number of rows left after \`--offset\` and \`--limit\` as one line \`<n>\` and a newline; \`--format json\` prints \`{ "count": n }\` in the form of the other json output (two-space indent, final newline); \`--header\` has no effect then.
`;
  const code = `${C.imports}${C.localJson ? '' : "import { formatJson } from '../format/json.js';\n"}
import { compareStr, sortedObject } from '../util.js';
import { parseArgs } from './args.js';
import { ${C.load === 'text' ? 'usage' : 'loadEvents, usage'} } from './common.js';
${C.load === 'text' && C.parse.includes('parseLog') ? "import { parseLog } from '../parse.js';\n" : ''}
const COLUMNS = ${JSON.stringify(colNames)};
const NUMERIC = ${JSON.stringify(C.cols.filter((c) => c[1] === 'num').map((c) => c[0]))};

${C.helpers ?? ''}
function rows(events, o) {
${C.rows}
}

const whole = (min) => (v) => (/^\\d+$/.test(v) && Number(v) >= min ? Number(v) : undefined);
const field = (v) => (/[",\\r\\n]/.test(v) ? \`"\${v.replaceAll('"', '""')}"\` : v);

export function run(args, io) {
  const p = parseArgs(args, {
    flags: ['count', 'desc', 'header', 'strict'${C.flags ? `, ${C.flags}` : ''}],
    options: {
      columns: (v) => (v.split(',').every((c, i, all) => COLUMNS.includes(c) && all.indexOf(c) === i) ? v.split(',') : undefined),
      format: (v) => (v === 'text' || v === 'json' || v === 'csv' ? v : undefined),
      limit: whole(1),
      offset: whole(0),
      sort: (v) => (COLUMNS.includes(v) ? v : undefined),
${C.options}
    },
  });
  if (p.error) return usage(io, '${C.cmd}', p.error);
  const o = p.opts;
  if (o.desc && !o.sort) return usage(io, '${C.cmd}', '--desc needs --sort');
${(C.pre ?? '').replaceAll('CMD', `'${C.cmd}'`)}
${C.load === 'text' ? `  let text;
  try {
    text = io.readText(p.files[0]);
  } catch {
    return usage(io, '${C.cmd}', \`cannot read \${p.files[0]}\`);
  }
  const parsed = ${C.parse};
  for (const e of parsed.errors) io.err(\`line \${e.line}: \${e.code}\\n\`);
  if (o.strict && parsed.errors.length > 0) return 3;
  const events = parsed;` : `  const r = loadEvents(io, p.files[0], o.strict);
  if (r.message) return usage(io, '${C.cmd}', r.message);
  if (r.code) return r.code;
  const events = r.events;`}
  let list = rows(events, o).map((row, i) => [row, i]);
  if (o.sort) {
    const sign = o.desc ? -1 : 1;
    const num = NUMERIC.includes(o.sort);
    list.sort((a, b) => sign * (num ? a[0][o.sort] - b[0][o.sort] : compareStr(String(a[0][o.sort]), String(b[0][o.sort]))) || a[1] - b[1]);
  }
  list = list.map(([row]) => row).slice(o.offset ?? 0);
  if (o.limit) list = list.slice(0, o.limit);
  const shown = o.columns ?? COLUMNS;
  const pick = (row) => Object.fromEntries(shown.map((c) => [c, row[c]]));
  if (o.count) {
    io.out(o.format === 'json' ? ${C.localJson ? '`${JSON.stringify({ count: list.length }, null, 2)}\\n`' : 'formatJson({ count: list.length })'} : \`\${list.length}\\n\`);
    return 0;
  }
  if (o.format === 'json') {
    io.out(${C.localJson ? '`${JSON.stringify(list.map((row) => sortedObject(pick(row))), null, 2)}\\n`' : 'formatJson(list.map((row) => sortedObject(pick(row))))'});
    return 0;
  }
  const sep = o.format === 'csv' ? ',' : '\\t';
  const cell = o.format === 'csv' ? (v) => field(String(v)) : (v) => String(v);
  if (o.header) io.out(\`\${shown.map(cell).join(sep)}\\n\`);
  for (const row of list) io.out(\`\${shown.map((c) => cell(row[c])).join(sep)}\\n\`);
  return 0;
}
`;
  const test = `import assert from 'node:assert/strict';
import test from 'node:test';
import { run } from '../src/cli/${C.cmd}.js';

const LOG = ${q(C.fx.map((r) => JSON.stringify({ counts: r[3], id: r[0], kind: r[2], time: r[1] })).join('\n') + '\n')};
const io = (out, err) => ({ err: (s) => err.push(s), out: (s) => out.push(s), readText: () => LOG });

test('the command lists rows', () => {
  const out = [];
  assert.equal(run(['f', ${C.base.map(q).join(', ')}${C.base.length ? ', ' : ''}'--format', 'json'], io(out, [])), 0);
  assert.ok(Array.isArray(JSON.parse(out.join(''))));
});

test('usage errors', () => {
  assert.equal(run(['f', ${C.base.map(q).join(', ')}${C.base.length ? ', ' : ''}'--desc'], io([], [])), 2);
  assert.equal(run(['f', ${C.base.map(q).join(', ')}${C.base.length ? ', ' : ''}'--limit', '0'], io([], [])), 2);
});
`;
  const base = JSON.stringify(C.base);
  const works = {
    head: `const __FX = ${JSON.stringify(C.fx)};
const __LOG = __FX.map(([id, time, kind, counts]) => __line(id, time, kind, counts)).join('\\n') + '\\n';
const __COLS = ${JSON.stringify(C.cols)};
const __BASE = ${base};
const __cell = (v, fmt) => (fmt === 'csv' && /[",\\r\\n]/.test(String(v)) ? \`"\${String(v).replaceAll('"', '""')}"\` : String(v));
const __render = (rows, fmt = 'text', header = false, cols = __COLS.map(([c]) => c)) => {
  if (fmt === 'json') return \`\${JSON.stringify(rows.map((r) => Object.fromEntries([...cols].sort().map((k) => [k, r[k]]))), null, 2)}\\n\`;
  const sep = fmt === 'csv' ? ',' : '\\t';
  const lines = rows.map((r) => cols.map((c) => __cell(r[c], fmt)).join(sep));
  if (header) lines.unshift(cols.map((c) => __cell(c, fmt)).join(sep));
  return lines.map((l) => \`\${l}\\n\`).join('');
};
const __sort = (rows, key, desc) => {
  const num = __COLS.find(([c]) => c === key)[1] === 'num';
  const sign = desc ? -1 : 1;
  return rows.map((r, i) => [r, i]).sort((a, b) => sign * (num ? a[0][key] - b[0][key] : a[0][key] < b[0][key] ? -1 : a[0][key] > b[0][key] ? 1 : 0) || a[1] - b[1]).map(([r]) => r);
};
const __rows = async (ctx, events, o) => {
${C.rowsCheck}
};
const __base = async (ctx, o = {}) => {
${C.load === 'text' ? `  return __rows(ctx, ${C.parseCheck}, o);` : `  const { parseLog } = await ctx.imp('src/parse.js');
  return __rows(ctx, parseLog(__LOG).events, o);`}
};
const __go = (ctx, extra, input) => ctx.cli(['${C.cmd}', ctx.file(__LOG), ...__BASE, ...extra], input);`,
    cases: `  ['${C.cmd}: the rows, one line each', async (ctx) => {
    const rows = await __base(ctx);
    assert.ok(rows.length >= 2);
    const r = __go(ctx, []);
    assert.equal(r.code, 0);
    assert.equal(r.out, __render(rows));
    assert.equal(__go(ctx, ['--format', 'text']).out, __render(rows));
  }],
  ['${C.cmd}: --sort and --desc', async (ctx) => {
    const rows = await __base(ctx);
    for (const [key] of __COLS) {
      assert.equal(__go(ctx, ['--sort', key]).out, __render(__sort(rows, key, false)), key);
      assert.equal(__go(ctx, ['--desc', '--sort', key]).out, __render(__sort(rows, key, true)), key);
    }
  }],
  ['${C.cmd}: --offset and --limit', async (ctx) => {
    const rows = await __base(ctx);
    const key = __COLS[__COLS.length - 1][0];
    assert.equal(__go(ctx, ['--limit', '2']).out, __render(rows.slice(0, 2)));
    assert.equal(__go(ctx, ['--offset', '1']).out, __render(rows.slice(1)));
    assert.equal(__go(ctx, ['--offset', '1', '--limit', '1']).out, __render(rows.slice(1, 2)));
    assert.equal(__go(ctx, ['--offset', '0']).out, __render(rows));
    assert.equal(__go(ctx, ['--offset', '999']).out, '');
    assert.equal(__go(ctx, ['--limit', '999']).out, __render(rows));
    assert.equal(__go(ctx, ['--sort', key, '--desc', '--offset', '1', '--limit', '2']).out, __render(__sort(rows, key, true).slice(1, 3)));
  }],
  ['${C.cmd}: --format csv and json, --header', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--format', 'csv']).out, __render(rows, 'csv'));
    assert.equal(__go(ctx, ['--format', 'csv', '--header']).out, __render(rows, 'csv', true));
    assert.equal(__go(ctx, ['--header']).out, __render(rows, 'text', true));
    assert.equal(__go(ctx, ['--format', 'json']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--header']).out, __render(rows, 'json'));
    assert.equal(__go(ctx, ['--format', 'json', '--limit', '1']).out, __render(rows.slice(0, 1), 'json'));
  }],
  ['${C.cmd}: --columns', async (ctx) => {
    const rows = await __base(ctx);
    const names = __COLS.map(([c]) => c);
    const last = names[names.length - 1];
    const first = names[0];
    assert.equal(__go(ctx, ['--columns', last]).out, __render(rows, 'text', false, [last]));
    assert.equal(__go(ctx, ['--columns', [last, first].join(',')]).out, __render(rows, 'text', false, [last, first]));
    assert.equal(__go(ctx, ['--columns', names.join(',')]).out, __render(rows));
    assert.equal(__go(ctx, ['--columns', first, '--format', 'csv', '--header']).out, __render(rows, 'csv', true, [first]));
    assert.equal(__go(ctx, ['--columns', [last, first].join(','), '--format', 'json']).out, __render(rows, 'json', false, [last, first]));
    assert.equal(__go(ctx, ['--columns', last, '--sort', first, '--desc', '--limit', '2']).out, __render(__sort(rows, first, true).slice(0, 2), 'text', false, [last]));
    for (const bad of [['--columns', 'nope'], ['--columns', ''], ['--columns', \`\${first},\${first}\`], ['--columns', \`\${first},,\${last}\`], ['--columns']]) {
      const r = __go(ctx, bad);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '');
    }
  }],
  ['${C.cmd}: --count', async (ctx) => {
    const rows = await __base(ctx);
    assert.equal(__go(ctx, ['--count']).out, \`\${rows.length}\\n\`);
    assert.equal(__go(ctx, ['--count', '--limit', '2']).out, \`\${Math.min(2, rows.length)}\\n\`);
    assert.equal(__go(ctx, ['--count', '--offset', '1']).out, \`\${rows.length - 1}\\n\`);
    assert.equal(__go(ctx, ['--count', '--offset', '1', '--limit', '1']).out, '1\\n');
    assert.equal(__go(ctx, ['--count', '--header', '--format', 'csv']).out, \`\${rows.length}\\n\`);
    assert.equal(__go(ctx, ['--count', '--format', 'json']).out, \`{\\n  "count": \${rows.length}\\n}\\n\`);
    assert.equal(__go(ctx, ['--count', '--offset', '999']).out, '0\\n');
    assert.equal(ctx.cli(['${C.cmd}', ctx.file(''), ...__BASE, '--count']).out, '0\\n');
  }],
  ['${C.cmd}: no rows', async (ctx) => {
    const f = ctx.file('');
    const argv = ['${C.cmd}', f, ...__BASE];
    assert.equal(ctx.cli(argv).out, '');
    assert.equal(ctx.cli(argv).code, 0);
    assert.equal(ctx.cli([...argv, '--format', 'json']).out, '[]\\n');
    assert.equal(ctx.cli([...argv, '--header']).out, __render([], 'text', true));
    assert.equal(ctx.cli([...argv, '--header', '--format', 'csv']).out, __render([], 'csv', true));
  }],
  ['${C.cmd}: usage errors write nothing to stdout', async (ctx) => {
    const f = ctx.file(__LOG);
    const bads = [['--sort', 'nope'], ['--sort'], ['--desc'], ['--limit', '0'], ['--limit', 'x'], ['--limit', '1.5'], ['--offset', '-1'], ['--offset', 'x'], ['--format', 'xml'], ['--bogus'], ${(C.bad ?? []).map((b) => JSON.stringify(b)).join(', ')}];
    for (const bad of bads) {
      const r = ctx.cli(['${C.cmd}', f, ...__BASE, ...bad]);
      assert.equal(r.code, 2, bad.join(' '));
      assert.equal(r.out, '', bad.join(' '));
      assert.ok(r.err.length > 0);
    }
    assert.equal(ctx.cli(['${C.cmd}']).code, 2);
    assert.equal(ctx.cli(['${C.cmd}', '/nonexistent/f', ...__BASE]).code, 2);
    assert.equal(ctx.cli(['${C.cmd}', f, f, ...__BASE]).code, 2);
  }],
  ['${C.cmd}: options either side, standard input, invalid lines, --strict', async (ctx) => {
    const rows = await __base(ctx);
    const want = __render(rows.slice(0, 2));
    assert.equal(ctx.cli(['${C.cmd}', ...__BASE, '--limit', '2', ctx.file(__LOG)]).out, want);
    assert.equal(ctx.cli(['${C.cmd}', '--limit=2', ctx.file(__LOG), ...__BASE]).out, want);
    assert.equal(ctx.cli(['${C.cmd}', '-', ...__BASE, '--limit', '2'], __LOG).out, want);
    const g = ctx.file(\`\${__LOG}not json\\n\`);
    const r = ctx.cli(['${C.cmd}', g, ...__BASE, '--limit', '2']);
    assert.equal(r.code, 0);
    assert.match(r.err, new RegExp(\`^line \${__FX.length + 1}: bad-json$\`, 'm'));
    const s = ctx.cli(['${C.cmd}', g, ...__BASE, '--strict']);
    assert.equal(s.code, 3);
    assert.equal(s.out, '');
    assert.equal(ctx.cli(['${C.cmd}', ctx.file(__LOG), ...__BASE, '--strict', '--limit', '2']).code, ${C.strictFails ? 3 : 0});
  }],
${(C.specific ?? []).map(([name, body]) => `  ['${C.cmd}: ${name}', async (ctx) => {
${body}
  }],`).join('\n')}`,
  };
  const dyn = `cliRules(ctx, '${C.cmd}', { base: ${JSON.stringify(C.base)}, bad: [${[...(C.bad ?? []).slice(0, 2), ['--sort', 'nope'], ['--limit', '0']].map((b) => JSON.stringify(b)).join(', ')}] });`;
  return { prompt, files: { [`src/cli/${C.cmd}.js`]: code, [`test/${C.cmd}-cli.test.js`]: test }, works, dyn };
}

// merges a companion into a step built by one of the s*.mjs files
export function merge(step, C) {
  const c = C.prompt !== undefined && C.works !== undefined ? C : companion(C);
  step.prompt = step.prompt.replace(/\nAdd tests for (it|all of it)\.\n$/, `${c.prompt}\nAdd tests for all of it.\n`);
  Object.assign(step.files, c.files);
  const i = step.works.indexOf('await runCases(');
  const head = step.works.slice(0, i);
  const rest = step.works.slice(i);
  const j = rest.lastIndexOf(']);');
  step.works = `${head.replace(/^(import [^\n]*\n)+/, (m) => `${m}import { line as __line } from '../lib/h.mjs';\n`)}${c.works.head}\n${rest.slice(0, j)}${c.works.cases}\n${rest.slice(j)}`;
  if (step.dyn) {
    const k = step.dyn.lastIndexOf('}');
    step.dyn = `${step.dyn.slice(0, k)}  ${c.dyn}\n}`;
  } else {
    step.dyn = `async (ctx) => {\n  ${c.dyn}\n}`;
  }
  return step;
}
