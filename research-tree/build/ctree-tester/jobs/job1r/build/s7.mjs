// The companion subcommand of each step (see comp.mjs): configurations.
import { sets1 } from './s1.mjs';

const T = (s) => `2026-03-01T${s}Z`;
const required = (opt, label = opt) => `  if (o.${opt} === undefined) return usage(io, CMD, '--${label} is required');`;

const F = {
  F2: {
    strictFails: true, localJson: true, parseCheck: "(await ctx.imp('src/parse.js')).parseLog(__LOG)", cmd: 'errors', what: 'the invalid lines of a log', usage: '[--code CODE]', load: 'text', parse: 'parseLog(text)',
    text: 'Its rows are the errors that `parseLog` reports for the file, one for each invalid line, in file order. `--code CODE` (one of `bad-json`, `missing-field`, `bad-time`, `bad-counts`; any other value is a usage error) keeps only the errors with that code. The invalid lines are also listed on stderr as the standing rules say, and with `--strict` and any invalid line nothing is printed on stdout and the exit code is 3.',
    cols: [['line', 'num'], ['code', 'str']], imports: '', flags: '', options: "      code: (v) => (['bad-json', 'missing-field', 'bad-time', 'bad-counts'].includes(v) ? v : undefined),",
    rows: '  return events.errors.filter((e) => !o.code || e.code === o.code);',
    fx: [['a', T('10:00:00'), 'x', { n: 1 }], ['', T('10:00:01'), 'x', {}], ['b', 'yesterday', 'x', {}], ['c', T('10:00:02'), 'x', { n: -1 }], ['', 'nope', 'x', {}], ['d', 'nope', 'x', {}]],
    base: [], bad: [['--code', 'nope'], ['--code']],
    rowsCheck: '  return events.errors.filter((e) => !o.code || e.code === o.code);',
    specific: [['--code keeps one code', `    const rows = await __base(ctx, { code: 'bad-time' });
    assert.deepEqual(rows.map((r) => r.line), [3, 6]);
    assert.equal(__go(ctx, ['--code', 'bad-time']).out, __render(rows));
    assert.equal(__go(ctx, ['--code', 'missing-field']).out, __render(await __base(ctx, { code: 'missing-field' })));
    assert.equal(__go(ctx, ['--code', 'bad-json']).out, '');
    assert.equal(__go(ctx, ['--code=bad-counts', '--sort', 'line', '--desc']).out, __render(await __base(ctx, { code: 'bad-counts' })));`]],
  },
  F3: {
    cmd: 'counts', what: 'the count names of a log and their totals', usage: '[--only KINDS] [--min N]',
    text: 'Its rows are one for each count name found in the events: `name`, `total` (the sum over the events, as `summarize` of `src/summary.js` gives it) and `kinds` (in how many kinds the name occurs). In the order of `summarize`. `--only KINDS` (a comma-separated list of kind names, no empty name; else a usage error) counts only the events of those kinds, as the `summary` subcommand does; `--min N` (an integer of at least 0) leaves out the names whose total is below N.',
    cols: [['name', 'str'], ['total', 'num'], ['kinds', 'num']], imports: "import { summarize } from '../summary.js';\n", flags: '',
    options: "      min: whole(0),\n      only: (v) => (v.split(',').includes('') ? undefined : v.split(',')),",
    rows: `  const s = summarize(o.only ? events.filter((e) => o.only.includes(e.kind)) : events);
  return Object.keys(s.totals)
    .map((name) => ({ kinds: Object.values(s.kinds).filter((k) => name in k.counts).length, name, total: s.totals[name] }))
    .filter((r) => r.total >= (o.min ?? 0));`,
    fx: [['a', T('10:00:00'), 'build', { cached: 1, targets: 4 }], ['b', T('10:00:01'), 'deploy', { failed: 1, files: 3 }], ['c', T('10:00:02'), 'build', { targets: 2 }], ['d', T('10:00:03'), 'request', { calls: 9, errors: 1 }], ['e', T('10:00:04'), 'deploy', { files: 5, targets: 1 }]],
    base: [], bad: [['--min', 'x'], ['--only', 'a,,b']],
    rowsCheck: `  const { summarize } = await ctx.imp('src/summary.js');
  const s = summarize(o.only ? events.filter((e) => o.only.includes(e.kind)) : events);
  return Object.keys(s.totals).map((name) => ({ kinds: Object.values(s.kinds).filter((k) => name in k.counts).length, name, total: s.totals[name] })).filter((r) => r.total >= (o.min ?? 0));`,
    specific: [['--only and --min', `    const all = await __base(ctx);
    assert.deepEqual(all.map((r) => [r.name, r.total, r.kinds]), [['cached', 1, 1], ['calls', 9, 1], ['errors', 1, 1], ['failed', 1, 1], ['files', 8, 1], ['targets', 7, 2]]);
    assert.equal(__go(ctx, ['--min', '2']).out, __render(await __base(ctx, { min: 2 })));
    assert.equal(__go(ctx, ['--only', 'build']).out, __render(await __base(ctx, { only: ['build'] })));
    assert.equal(__go(ctx, ['--only', 'build,deploy', '--min', '3']).out, __render(await __base(ctx, { min: 3, only: ['build', 'deploy'] })));
    assert.equal(__go(ctx, ['--only', 'nothing']).out, '');`]],
  },
};

function reader(k) {
  const P = sets1[k];
  const f = (s) => s.replace(/@(\w+)@/g, (_, n) => P[n]);
  const rec = (id, time, req, opt, x) => [id, time, P.K, { [P.R]: req, ...(opt !== undefined ? { [P.O]: opt } : {}), ...(x !== undefined ? { [P.X]: x } : {}) }];
  return {
    cmd: `${P.K}s`, what: `the ${P.K} records of a log`, usage: '[--min-rate X] [--worst]', load: 'text', parse: f('read@Kp@s(text)'),
    text: f('Its rows are the records of `read@Kp@s` (`src/kinds/@K@.js`), one for each good @K@ event in the order of the records, with the columns `id`, `time`, `@R@`, `@O@` and `rate` taken from the record. `--min-rate X` (a decimal number from 0 to 1, as `0`, `0.25` or `1`; anything else is a usage error) keeps the records whose `rate` is at least X; `--worst` keeps only the record that `summarize@Kp@s` names as `worst` (nothing when there is none); both together first keep by rate and then by worst of all the records. The errors of `read@Kp@s` are listed on stderr as the standing rules say, and with `--strict` and any error nothing is printed on stdout and the exit code is 3.'),
    cols: [['id', 'str'], ['time', 'str'], [P.R, 'num'], [P.O, 'num'], ['rate', 'num']],
    parseCheck: f("(await ctx.imp('src/kinds/@K@.js')).read@Kp@s(__LOG)"), imports: f("import { read@Kp@s, summarize@Kp@s } from '../kinds/@K@.js';\n"), flags: "'worst'",
    options: "      'min-rate': (v) => (/^(0|1|0\\.\\d+|1\\.0+)$/.test(v) ? Number(v) : undefined),",
    rows: f(`  let list = events.records;
  if (o['min-rate'] !== undefined) list = list.filter((r) => r.rate >= o['min-rate']);
  if (o.worst) {
    const w = summarize@Kp@s(events.records).worst;
    list = list.filter((r) => r.id === w);
  }
  return list.map((r) => ({ id: r.id, time: r.time, @R@: r.@R@, @O@: r.@O@, rate: r.rate }));`),
    fx: [rec('r3', T('10:02:00'), 8, 2), rec('r1', T('10:00:00'), 4, 1, 3), rec('r2', T('10:01:00'), 10, 5), rec('r4', T('10:03:00'), 5, 0), rec('r5', T('10:03:00'), 2, 1)].concat([['z', T('10:04:00'), 'other', { x: 1 }]]),
    base: [], bad: [['--min-rate', '2'], ['--min-rate', 'x'], ['--min-rate']],
    rowsCheck: f(`  const m = await ctx.imp('src/kinds/@K@.js');
  let list = events.records;
  if (o['min-rate'] !== undefined) list = list.filter((r) => r.rate >= o['min-rate']);
  if (o.worst) {
    const w = m.summarize@Kp@s(events.records).worst;
    list = list.filter((r) => r.id === w);
  }
  return list.map((r) => ({ id: r.id, time: r.time, @R@: r.@R@, @O@: r.@O@, rate: r.rate }));`),
    specific: [['--min-rate and --worst', f(`    const all = await __base(ctx);
    assert.deepEqual(all.map((r) => r.id), ['r1', 'r2', 'r3', 'r4', 'r5']);
    assert.equal(__go(ctx, ['--min-rate', '0.5']).out, __render(await __base(ctx, { 'min-rate': 0.5 })));
    assert.deepEqual((await __base(ctx, { 'min-rate': 0.5 })).map((r) => r.id), ['r2', 'r5']);
    assert.equal(__go(ctx, ['--min-rate=1']).out, '');
    assert.equal(__go(ctx, ['--min-rate', '0']).out, __render(all));
    assert.equal(__go(ctx, ['--worst']).out, __render(await __base(ctx, { worst: true })));
    assert.deepEqual((await __base(ctx, { worst: true })).map((r) => r.id), ['r2']);
    assert.equal(__go(ctx, ['--worst', '--min-rate', '0.9']).out, '');`)],
    ],
  };
}

const EVS = [['e1', T('10:00:00'), 'deploy', { failed: 1, files: 12 }], ['e2', T('10:00:30'), 'build', { cached: 5, targets: 8 }], ['e3', T('10:01:10'), 'request', { calls: 40, errors: 2 }], ['e4', T('10:02:00.500'), 'deploy.canary', { files: 3 }], ['e5', T('10:03:00'), 'build.cached', {}], ['e6', T('10:04:00'), 'request', { calls: 1 }]];

function filter(k) {
  const S = { A: 'Kind', B: 'Window', C: 'Count' }[k];
  const file = { A: 'by-kind', B: 'by-window', C: 'by-count' }[k];
  const spec = { A: 'deploy*,request', B: '2026-03-01T10:00:30Z..2026-03-01T10:03:00Z', C: 'files:3..12' }[k];
  const alt = { A: '!build*', B: '..2026-03-01T10:01:10Z', C: 'calls:1..' }[k];
  const noun = { A: 'kind spec', B: 'time window', C: 'count range' }[k];
  return {
    cmd: { A: 'select-kind', B: 'select-window', C: 'select-count' }[k], what: `the events that match a ${noun}`, usage: '--spec TEXT [--reject]', load: 'events',
    text: `Its rows are the events of the log that match the ${noun} written in \`--spec\` as \`parse${S}Spec\` reads it (\`src/filters/${file}.js\`), with the columns \`line\`, \`id\` and \`kind\` of each event, in file order; with \`--reject\` the events that do not match instead. \`--spec\` is required; a spec that cannot be read (or that \`parse${S}Spec\` refuses) is a usage error. Use \`by${S}\` and \`reject${S}\` of the same module.`,
    cols: [['line', 'num'], ['id', 'str'], ['kind', 'str']],
    imports: `import { by${S}, parse${S}Spec, reject${S} } from '../filters/${file}.js';\n`, flags: "'reject'",
    helpers: `function readSpec(text) {\n  try {\n    return parse${S}Spec(text);\n  } catch {\n    return undefined;\n  }\n}\n`,
    options: '      spec: readSpec,',
    pre: required('spec'),
    rows: `  return (o.reject ? reject${S} : by${S})(events, o.spec).map((e) => ({ id: e.id, kind: e.kind, line: e.line }));`,
    fx: EVS, base: ['--spec', spec], bad: { A: [['--spec', 'a,,b'], ['--spec', '!']], B: [['--spec', 'x'], ['--spec', '2026-03-01T10:05:00Z..2026-03-01T10:00:00Z']], C: [['--spec', 'files'], ['--spec', 'files:5..3']] }[k],
    rowsCheck: `  const m = await ctx.imp('src/filters/${file}.js');
  const spec = m.parse${S}Spec(o.spec ?? ${JSON.stringify(spec)});
  return (o.reject ? m.reject${S} : m.by${S})(events, spec).map((e) => ({ id: e.id, kind: e.kind, line: e.line }));`,
    specific: [['--reject and another spec', `    const kept = await __base(ctx, {});
    const rejected = await __base(ctx, { reject: true });
    assert.equal(kept.length + rejected.length, 6);
    assert.equal(__go(ctx, ['--reject']).out, __render(rejected));
    const other = await __base(ctx, { spec: ${JSON.stringify(alt)} });
    assert.equal(ctx.cli(['${{ A: 'select-kind', B: 'select-window', C: 'select-count' }[k]}', ctx.file(__LOG), '--spec', ${JSON.stringify(alt)}]).out, __render(other));
    assert.equal(ctx.cli(['${{ A: 'select-kind', B: 'select-window', C: 'select-count' }[k]}', '--spec', ${JSON.stringify(alt)}, '--reject', ctx.file(__LOG)]).out, __render(await __base(ctx, { reject: true, spec: ${JSON.stringify(alt)} })));
    assert.equal(ctx.cli(['${{ A: 'select-kind', B: 'select-window', C: 'select-count' }[k]}', ctx.file(__LOG)]).code, 2);`]],
  };
}

function agg(k) {
  if (k === 'A') {
    return {
      cmd: 'buckets', what: 'the events counted for each period', usage: '[--unit UNIT] [--fill] [--busiest]', load: 'events',
      text: 'Its rows are the buckets of `perBucket` (`src/agg/per-bucket.js`) for the unit of `--unit` (`minute`, `hour` or `day`; default `hour`; anything else is a usage error), with the columns `key` and `count`, in the order of `perBucket`. `--fill` first fills the gaps between the first and the last period with `fillGaps`; `--busiest` then keeps only the busiest bucket (`busiest`; no row when there is none).',
      cols: [['key', 'str'], ['count', 'num']], imports: "import { busiest, fillGaps, perBucket } from '../agg/per-bucket.js';\n", flags: "'busiest', 'fill'",
      options: "      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),",
      rows: `  const unit = o.unit ?? 'hour';
  let list = perBucket(events, unit);
  if (o.fill) list = fillGaps(list, unit);
  if (o.busiest) {
    const best = busiest(list);
    list = best ? [best] : [];
  }
  return list.map((b) => ({ count: b.count, key: b.key }));`,
      fx: [['a', T('10:00:10'), 'k', { n: 2 }], ['b', T('10:00:50'), 'k', { n: 3 }], ['c', T('10:02:05'), 'k', { m: 4, n: 1 }], ['d', T('10:02:30'), 'k', { n: 5 }], ['e', T('10:05:00'), 'k', {}], ['f', T('11:00:00'), 'k', { n: 7 }], ['g', '2026-03-02T09:30:00Z', 'k', { n: 4 }]],
      base: [], bad: [['--unit', 'week'], ['--unit']],
      rowsCheck: `  const m = await ctx.imp('src/agg/per-bucket.js');
  const unit = o.unit ?? 'hour';
  let list = m.perBucket(events, unit);
  if (o.fill) list = m.fillGaps(list, unit);
  if (o.busiest) {
    const best = m.busiest(list);
    list = best ? [best] : [];
  }
  return list.map((b) => ({ count: b.count, key: b.key }));`,
      specific: [['--unit, --fill and --busiest', `    assert.equal((await __base(ctx)).length, 3);
    assert.equal((await __base(ctx, { unit: 'minute' })).length, 5);
    assert.equal((await __base(ctx, { fill: true, unit: 'minute' })).length, 1411);
    assert.equal((await __base(ctx, { fill: true, unit: 'hour' })).length, 24);
    assert.equal(__go(ctx, ['--unit', 'minute']).out, __render(await __base(ctx, { unit: 'minute' })));
    assert.equal(__go(ctx, ['--unit', 'minute', '--fill']).out, __render(await __base(ctx, { fill: true, unit: 'minute' })));
    assert.equal(__go(ctx, ['--unit', 'day']).out, __render(await __base(ctx, { unit: 'day' })));
    assert.equal(__go(ctx, ['--busiest']).out, __render(await __base(ctx, { busiest: true })));
    assert.deepEqual((await __base(ctx, { busiest: true, unit: 'minute', fill: true })).map((r) => r.count), [2]);
    assert.equal(__go(ctx, ['--busiest', '--unit', 'minute', '--fill']).out, __render(await __base(ctx, { busiest: true, fill: true, unit: 'minute' })));`]],
    };
  }
  if (k === 'B') {
    return {
      cmd: 'ranking', what: 'the events ranked by a count', usage: '--by NAME [--top N]', load: 'events',
      text: 'Its rows are the ranked events of `topBy` (`src/agg/top.js`) for the count `--by NAME` (required; an empty name is a usage error), with the columns `rank`, `id` and `value`, in rank order; `--top N` (an integer of at least 1; default 10) is the `limit` given to `topBy`.',
      cols: [['rank', 'num'], ['id', 'str'], ['value', 'num']], imports: "import { topBy } from '../agg/top.js';\n", flags: '',
      options: "      by: (v) => (v === '' ? undefined : v),\n      top: whole(1),", pre: required('by'),
      rows: '  return topBy(events, o.by, { limit: o.top }).map((r) => ({ id: r.id, rank: r.rank, value: r.value }));',
      fx: [['e1', T('10:00:00'), 'deploy', { failed: 1, files: 12 }], ['e2', T('10:00:30'), 'build', { cached: 5, targets: 8 }], ['e3', T('10:01:10'), 'request', { calls: 40, errors: 2 }], ['e4', T('10:02:00'), 'deploy', { files: 12 }], ['e5', T('10:02:00'), 'build', { files: 12, targets: 3 }], ['e6', T('10:04:00'), 'request', { calls: 1, files: 2 }], ['e0', T('10:00:00'), 'deploy', { files: 12 }]],
      base: ['--by', 'files'], bad: [['--by', ''], ['--top', '0']],
      rowsCheck: `  const m = await ctx.imp('src/agg/top.js');
  return m.topBy(events, o.by ?? 'files', { limit: o.top }).map((r) => ({ id: r.id, rank: r.rank, value: r.value }));`,
      specific: [['--by and --top', `    assert.deepEqual((await __base(ctx)).map((r) => r.id), ['e0', 'e1', 'e4', 'e5', 'e6']);
    assert.equal(__go(ctx, ['--top', '2']).out, __render(await __base(ctx, { top: 2 })));
    assert.deepEqual((await __base(ctx, { top: 2 })).length, 2);
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by', 'calls']).out, __render(await __base(ctx, { by: 'calls' })));
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by', 'nothing']).out, '');
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--top', '2']).code, 2);
    assert.equal(ctx.cli(['ranking', ctx.file(__LOG), '--by']).code, 2);`]],
    };
  }
  return {
    cmd: 'rates', what: 'the rate of a count for each period', usage: '--by NAME [--unit UNIT] [--peak]', load: 'events',
    text: 'Its rows are the entries of `ratesBy` (`src/agg/rate.js`) for the count `--by NAME` (required; an empty name is a usage error) and the unit of `--unit` (`minute`, `hour` or `day`; default `minute`; anything else is a usage error), with the columns `key`, `rate` and `total`, in the order of `ratesBy`; `--peak` keeps only the entry of `peakRate` (no row when there is none).',
    cols: [['key', 'str'], ['rate', 'num'], ['total', 'num']], imports: "import { peakRate, ratesBy } from '../agg/rate.js';\n", flags: "'peak'",
    options: "      by: (v) => (v === '' ? undefined : v),\n      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),", pre: required('by'),
    rows: `  const unit = o.unit ?? 'minute';
  const list = o.peak ? [peakRate(events, o.by, unit)].filter(Boolean) : ratesBy(events, o.by, unit);
  return list.map((r) => ({ key: r.key, rate: r.rate, total: r.total }));`,
    fx: [['a', T('10:00:00'), 'x', { n: 60 }], ['b', T('10:00:30'), 'x', { n: 60 }], ['c', T('10:01:00'), 'x', { n: 30 }], ['d', T('10:02:30'), 'x', { n: 60, other: 5 }], ['e', T('11:00:00'), 'x', { n: 6 }]],
    base: ['--by', 'n'], bad: [['--by', ''], ['--unit', 'week']],
    rowsCheck: `  const m = await ctx.imp('src/agg/rate.js');
  const unit = o.unit ?? 'minute';
  const list = o.peak ? [m.peakRate(events, o.by ?? 'n', unit)].filter(Boolean) : m.ratesBy(events, o.by ?? 'n', unit);
  return list.map((r) => ({ key: r.key, rate: r.rate, total: r.total }));`,
    specific: [['--by, --unit and --peak', `    assert.equal((await __base(ctx)).length, 4);
    assert.deepEqual((await __base(ctx)).map((r) => r.rate), [2, 0.5, 1, 0.1]);
    assert.equal(__go(ctx, ['--unit', 'hour']).out, __render(await __base(ctx, { unit: 'hour' })));
    assert.equal((await __base(ctx, { unit: 'hour' })).length, 2);
    assert.equal(__go(ctx, ['--peak']).out, __render(await __base(ctx, { peak: true })));
    assert.deepEqual((await __base(ctx, { peak: true })).map((r) => r.total), [120]);
    assert.equal(ctx.cli(['rates', ctx.file(__LOG), '--by', 'nothing', '--peak']).out, __render(await __base(ctx, { by: 'nothing', peak: true })));
    assert.equal(ctx.cli(['rates', ctx.file(__LOG)]).code, 2);
    assert.equal(ctx.cli(['rates', ctx.file(__LOG), '--unit', 'hour']).code, 2);`]],
  };
}

function valid(k) {
  if (k === 'A') {
    return {
      cmd: 'duplicates', what: 'the ids that occur more than once', usage: '[--min N]', load: 'events',
      text: 'Its rows are the groups of `duplicateGroups` (`src/validate/duplicates.js`), with the columns `id`, `count` and `lines` (the line numbers of the group joined by `;`, for example `1;3;6`), in the order of `duplicateGroups`. `--min N` (an integer of at least 2) leaves out the groups with fewer than N events.',
      cols: [['id', 'str'], ['count', 'num'], ['lines', 'str']], imports: "import { duplicateGroups } from '../validate/duplicates.js';\n", flags: '', options: '      min: whole(2),',
      rows: "  return duplicateGroups(events).filter((g) => g.count >= (o.min ?? 2)).map((g) => ({ count: g.count, id: g.id, lines: g.lines.join(';') }));",
      fx: [['b', T('10:00:00'), 'k', {}], ['a', T('10:00:01'), 'k', {}], ['c', T('10:00:02'), 'k', {}], ['a', T('10:00:03'), 'k', {}], ['b', T('10:00:04'), 'k', {}], ['a', T('10:00:05'), 'k', {}], ['d', T('10:00:06'), 'k', {}], ['c', T('10:00:07'), 'k', {}], ['a', T('10:00:08'), 'k', {}]],
      base: [], bad: [['--min', '1'], ['--min', 'x']],
      rowsCheck: `  const m = await ctx.imp('src/validate/duplicates.js');
  return m.duplicateGroups(events).filter((g) => g.count >= (o.min ?? 2)).map((g) => ({ count: g.count, id: g.id, lines: g.lines.join(';') }));`,
      specific: [['--min', `    assert.deepEqual((await __base(ctx)).map((r) => [r.id, r.count, r.lines]), [['a', 4, '2;4;6;9'], ['b', 2, '1;5'], ['c', 2, '3;8']]);
    assert.equal(__go(ctx, ['--min', '3']).out, __render(await __base(ctx, { min: 3 })));
    assert.deepEqual((await __base(ctx, { min: 3 })).map((r) => r.id), ['a']);
    assert.equal(__go(ctx, ['--min', '5']).out, '');
    assert.equal(__go(ctx, ['--min=2']).out, __render(await __base(ctx)));`]],
    };
  }
  if (k === 'B') {
    return {
      cmd: 'runs', what: 'the runs of events in time order', usage: '[--min N]', load: 'events',
      text: 'Its rows are the runs of `orderedRuns` (`src/validate/order.js`), with the columns `from` and `to` (the lines of the first and last event of the run) and `events` (how many events of the log have a line from `from` to `to`), in the order of `orderedRuns`. `--min N` (an integer of at least 1) leaves out the runs with fewer than N events.',
      cols: [['from', 'num'], ['to', 'num'], ['events', 'num']], imports: "import { orderedRuns } from '../validate/order.js';\n", flags: '', options: '      min: whole(1),',
      rows: "  return orderedRuns(events).map((r) => ({ events: events.filter((e) => e.line >= r.from && e.line <= r.to).length, from: r.from, to: r.to })).filter((r) => r.events >= (o.min ?? 1));",
      fx: [['a', T('10:00:05'), 'k', {}], ['b', T('10:00:10'), 'k', {}], ['c', T('10:00:07'), 'k', {}], ['d', T('10:00:20'), 'k', {}], ['e', T('10:00:15'), 'k', {}], ['f', T('10:00:16'), 'k', {}], ['g', T('10:00:16'), 'k', {}], ['h', T('10:00:01'), 'k', {}]],
      base: [], bad: [['--min', '0'], ['--min', 'x']],
      rowsCheck: `  const m = await ctx.imp('src/validate/order.js');
  return m.orderedRuns(events).map((r) => ({ events: events.filter((e) => e.line >= r.from && e.line <= r.to).length, from: r.from, to: r.to })).filter((r) => r.events >= (o.min ?? 1));`,
      specific: [['--min', `    assert.deepEqual((await __base(ctx)).map((r) => [r.from, r.to, r.events]), [[1, 2, 2], [3, 4, 2], [5, 7, 3], [8, 8, 1]]);
    assert.equal(__go(ctx, ['--min', '2']).out, __render(await __base(ctx, { min: 2 })));
    assert.deepEqual((await __base(ctx, { min: 3 })).map((r) => r.from), [5]);
    assert.equal(__go(ctx, ['--min', '4']).out, '');`]],
    };
  }
  return {
    cmd: 'kind-report', what: 'the kinds of a log and whether each is known', usage: '[--allowed LIST] [--unknown]', load: 'events',
    text: 'Its rows are the entries of `kindReport` (`src/validate/kinds.js`), one for each kind in alphabetical order, with the columns `kind`, `count` and `known` (`yes` or `no`). `--allowed LIST` is a comma-separated list of kind names or prefixes with `*` (no empty name; else a usage error) given to `kindReport` as `allowed` instead of the default `KNOWN_KINDS`; `--unknown` keeps only the kinds that are not allowed.',
    cols: [['kind', 'str'], ['count', 'num'], ['known', 'str']], imports: "import { kindReport } from '../validate/kinds.js';\n", flags: "'unknown'",
    options: "      allowed: (v) => (v.split(',').includes('') ? undefined : v.split(',')),",
    rows: `  const report = kindReport(events, o.allowed);
  return Object.entries(report.kinds)
    .map(([kind, v]) => ({ count: v.count, kind, known: v.known ? 'yes' : 'no' }))
    .filter((r) => !o.unknown || r.known === 'no');`,
    fx: [['e1', T('10:00:00'), 'build', {}], ['e2', T('10:00:01'), 'deploy', {}], ['e3', T('10:00:02'), 'deploy.canary', {}], ['e4', T('10:00:03'), 'bulid', {}], ['e5', T('10:00:04'), 'request', {}], ['e6', T('10:00:05'), 'Request', {}], ['e7', T('10:00:06'), 'build', {}]],
    base: [], bad: [['--allowed', 'a,,b'], ['--allowed', '']],
    rowsCheck: `  const m = await ctx.imp('src/validate/kinds.js');
  const report = m.kindReport(events, o.allowed);
  return Object.entries(report.kinds).map(([kind, v]) => ({ count: v.count, kind, known: v.known ? 'yes' : 'no' })).filter((r) => !o.unknown || r.known === 'no');`,
    specific: [['--allowed and --unknown', `    assert.deepEqual((await __base(ctx)).map((r) => [r.kind, r.count, r.known]), [['Request', 1, 'no'], ['build', 2, 'yes'], ['bulid', 1, 'no'], ['deploy', 1, 'yes'], ['deploy.canary', 1, 'no'], ['request', 1, 'yes']]);
    assert.equal(__go(ctx, ['--unknown']).out, __render(await __base(ctx, { unknown: true })));
    assert.equal((await __base(ctx, { unknown: true })).length, 3);
    assert.equal(__go(ctx, ['--allowed', 'deploy*,build']).out, __render(await __base(ctx, { allowed: ['deploy*', 'build'] })));
    assert.deepEqual((await __base(ctx, { allowed: ['deploy*', 'build'], unknown: true })).map((r) => r.kind), ['Request', 'bulid', 'request']);
    assert.equal(__go(ctx, ['--unknown', '--allowed', '*']).out, '');`]],
  };
}

function cli6(k) {
  if (k === 'A') {
    return {
      cmd: 'windows', what: 'moving sums over the periods of a log', usage: '--size N [--unit UNIT] [--name NAME]', load: 'events',
      text: 'Its rows are the entries of `movingSum` (`src/agg/per-bucket.js`) over the buckets of `perBucket` for the unit of `--unit` (`minute`, `hour` or `day`; default `minute`), with the columns `key` and `sum`; `--size N` (required, an integer of at least 1) is the `size` and `--name NAME` (a non-empty count name) the `name` given to `movingSum` (without it the events are counted).',
      cols: [['key', 'str'], ['sum', 'num']], imports: "import { movingSum, perBucket } from '../agg/per-bucket.js';\n", flags: '',
      options: "      name: (v) => (v === '' ? undefined : v),\n      size: whole(1),\n      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),", pre: required('size'),
      rows: "  return movingSum(perBucket(events, o.unit ?? 'minute'), o.size, o.name).map((r) => ({ key: r.key, sum: r.sum }));",
      fx: [['a', T('10:00:10'), 'k', { n: 2 }], ['b', T('10:00:50'), 'k', { n: 3 }], ['c', T('10:01:05'), 'k', { m: 4, n: 1 }], ['d', T('10:03:30'), 'k', { n: 5 }], ['e', T('10:03:40'), 'k', { n: 0 }], ['f', T('10:04:00'), 'k', { n: 7 }]],
      base: ['--size', '2'], bad: [['--size', '0'], ['--unit', 'week']],
      rowsCheck: `  const m = await ctx.imp('src/agg/per-bucket.js');
  return m.movingSum(m.perBucket(events, o.unit ?? 'minute'), o.size ?? 2, o.name).map((r) => ({ key: r.key, sum: r.sum }));`,
      specific: [['--size, --unit and --name', `    assert.deepEqual((await __base(ctx)).map((r) => r.sum), [2, 3, 3, 3]);
    assert.equal(__go(ctx, ['--name', 'n']).out, __render(await __base(ctx, { name: 'n' })));
    assert.deepEqual((await __base(ctx, { name: 'n', size: 1 })).map((r) => r.sum), [5, 1, 5, 7]);
    assert.equal(__go(ctx, ['--unit', 'hour']).out, __render(await __base(ctx, { unit: 'hour' })));
    assert.equal(ctx.cli(['windows', ctx.file(__LOG), '--size', '3', '--name', 'm']).out, __render(await __base(ctx, { name: 'm', size: 3 })));
    assert.equal(ctx.cli(['windows', ctx.file(__LOG)]).code, 2);
    assert.equal(ctx.cli(['windows', ctx.file(__LOG), '--size', '2', '--name', '']).code, 2);`]],
    };
  }
  if (k === 'B') {
    return {
      cmd: 'histogram', what: 'how the values of a count are spread', usage: '--by NAME --width N', load: 'events',
      text: 'Its rows are the ranges of `histogram` (`src/agg/top.js`) for the count `--by NAME` and the range width `--width N` (both required; the name not empty, N an integer of at least 1), with the columns `from`, `to` and `count`, in the order of `histogram`.',
      cols: [['from', 'num'], ['to', 'num'], ['count', 'num']], imports: "import { histogram } from '../agg/top.js';\n", flags: '',
      options: "      by: (v) => (v === '' ? undefined : v),\n      width: whole(1),", pre: `${required('by')}\n${required('width')}`,
      rows: '  return histogram(events, o.by, o.width).map((r) => ({ count: r.count, from: r.from, to: r.to }));',
      fx: [['e1', T('10:00:00'), 'deploy', { files: 12 }], ['e2', T('10:00:30'), 'build', { targets: 8 }], ['e3', T('10:01:10'), 'request', { files: 3 }], ['e4', T('10:02:00'), 'deploy', { files: 12 }], ['e5', T('10:02:00'), 'build', { files: 25 }], ['e6', T('10:04:00'), 'request', { files: 2 }], ['e0', T('10:00:00'), 'deploy', { files: 40 }]],
      base: ['--by', 'files', '--width', '10'], bad: [['--width', '0'], ['--by', '']],
      rowsCheck: `  const m = await ctx.imp('src/agg/top.js');
  return m.histogram(events, o.by ?? 'files', o.width ?? 10).map((r) => ({ count: r.count, from: r.from, to: r.to }));`,
      specific: [['--by and --width', `    assert.deepEqual((await __base(ctx)).map((r) => [r.from, r.count]), [[0, 3], [10, 2], [20, 1], [40, 1]]);
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'files', '--width', '5']).out, __render(await __base(ctx, { width: 5 })));
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'targets', '--width', '4']).out, __render(await __base(ctx, { by: 'targets', width: 4 })));
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--by', 'files']).code, 2);
    assert.equal(ctx.cli(['histogram', ctx.file(__LOG), '--width', '4']).code, 2);`]],
    };
  }
  return {
    cmd: 'smooth', what: 'a moving average of the rate of a count', usage: '--by NAME --alpha A [--unit UNIT]', load: 'events',
    text: 'Its rows are the entries of `ewma` (`src/agg/rate.js`) for the count `--by NAME`, the smoothing `--alpha A` and the unit of `--unit` (`minute`, `hour` or `day`; default `minute`), with the columns `key` and `value`. `--by` and `--alpha` are required; \`A\` is a decimal number above 0 and at most 1 (\`0.5\`, \`1\`, \`0.25\`; anything else, including a value `ewma` refuses, is a usage error).',
    cols: [['key', 'str'], ['value', 'num']], imports: "import { ewma } from '../agg/rate.js';\n", flags: '',
    options: "      alpha: (v) => (/^(1|1\\.0+|0\\.\\d*[1-9]\\d*)$/.test(v) ? Number(v) : undefined),\n      by: (v) => (v === '' ? undefined : v),\n      unit: (v) => (['day', 'hour', 'minute'].includes(v) ? v : undefined),", pre: `${required('by')}\n${required('alpha')}`,
    rows: "  return ewma(events, o.by, o.unit ?? 'minute', o.alpha).map((r) => ({ key: r.key, value: r.value }));",
    fx: [['a', T('10:00:00'), 'x', { n: 60 }], ['b', T('10:00:30'), 'x', { n: 60 }], ['c', T('10:01:00'), 'x', { n: 30 }], ['d', T('10:02:30'), 'x', { n: 60 }], ['e', T('10:03:00'), 'x', { n: 120 }]],
    base: ['--by', 'n', '--alpha', '0.5'], bad: [['--alpha', '0'], ['--alpha', '1.5'], ['--unit', 'week']],
    rowsCheck: `  const m = await ctx.imp('src/agg/rate.js');
  return m.ewma(events, o.by ?? 'n', o.unit ?? 'minute', o.alpha ?? 0.5).map((r) => ({ key: r.key, value: r.value }));`,
    specific: [['--alpha, --by and --unit', `    assert.deepEqual((await __base(ctx)).map((r) => r.value), [2, 1.25, 1.125, 1.5625]);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n', '--alpha', '1']).out, __render(await __base(ctx, { alpha: 1 })));
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n', '--alpha', '0.25', '--unit', 'hour']).out, __render(await __base(ctx, { alpha: 0.25, unit: 'hour' })));
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'n']).code, 2);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--alpha', '0.5']).code, 2);
    assert.equal(ctx.cli(['smooth', ctx.file(__LOG), '--by', 'nothing', '--alpha', '0.5']).out, __render(await __base(ctx, { by: 'nothing' })));`]],
  };
}

export const companions = (k) => ({
  [sets1[k].id]: reader(k),
  [{ A: 'A2', B: 'B2', C: 'C2' }[k]]: filter(k),
  [{ A: 'A3', B: 'B3', C: 'C3' }[k]]: agg(k),
  [{ A: 'A5', B: 'B5', C: 'C5' }[k]]: valid(k),
  [{ A: 'A6', B: 'B6', C: 'C6' }[k]]: cli6(k),
});
export const foundation = F;
