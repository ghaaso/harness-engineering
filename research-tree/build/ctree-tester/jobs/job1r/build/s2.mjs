// Slot 2 of each set: filters of events (A2 by kind, B2 by time window, C2 by count range).
import { fill } from './s1.mjs';

const EVS = `[
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00.500Z', 'deploy.canary', { files: 3 }, 4),
  ev('e5', '2026-03-01T10:03:00Z', 'build.cached', {}, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1 }, 6),
]`;
const T = (s) => `Date.parse('${s}')`;

const V = {
  A: {
    id: 'A2', S: 'Kind', file: 'by-kind', summary: 'filter events by kind',
    specText: `A filter spec is \`{ exclude, include }\`: two arrays of patterns (a missing array counts as empty). A pattern is a kind name, or a
kind-name prefix followed by \`*\` (\`deploy*\` matches \`deploy\` and \`deploy.canary\`; \`*\` alone matches every kind). An event
matches when the \`include\` array is empty or any of its patterns matches the event's kind, and no pattern of \`exclude\`
matches it.`,
    parseText: `\`parseKindSpec(text)\` reads a spec from a comma-separated list: a pattern that begins with \`!\` goes to \`exclude\`
(without the \`!\`), every other pattern to \`include\`, each array in the order written. The empty text is the spec that
matches everything, \`{ exclude: [], include: [] }\`. Any empty pattern (\`a,,b\`, a trailing comma, a lone \`!\`) is a
\`TypeError\`.`,
    describeText: `\`describeKindSpec(spec)\` is the text \`parseKindSpec\` reads back to an equal spec: the include patterns in order,
then the exclude patterns each with a \`!\` in front, joined by commas (the empty spec gives \`''\`).`,
    badSpecText: 'a spec that is not an object, or whose `include` or `exclude` is present and is not an array of strings, is a `TypeError`',
    extraText: `\`kindsOf(events)\` returns the kinds that occur in \`events\`, each once, in alphabetical order.`,
    normalize: `function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  const out = {};
  for (const key of ['exclude', 'include']) {
    const list = spec[key] ?? [];
    if (!Array.isArray(list) || list.some((p) => typeof p !== 'string')) throw new TypeError(\`\${key} must be an array of strings\`);
    out[key] = list;
  }
  return out;
}

function hit(pattern, kind) {
  return pattern.endsWith('*') ? kind.startsWith(pattern.slice(0, -1)) : pattern === kind;
}

function matches(e, s) {
  return (s.include.length === 0 || s.include.some((p) => hit(p, e.kind))) && !s.exclude.some((p) => hit(p, e.kind));
}`,
    parse: `  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const spec = { exclude: [], include: [] };
  if (text === '') return spec;
  for (const item of text.split(',')) {
    const neg = item.startsWith('!');
    const pattern = neg ? item.slice(1) : item;
    if (pattern === '') throw new TypeError('empty pattern');
    spec[neg ? 'exclude' : 'include'].push(pattern);
  }
  return spec;`,
    describe: `  const s = normalize(spec);
  return [...s.include, ...s.exclude.map((p) => \`!\${p}\`)].join(',');`,
    extra: `export function kindsOf(events) {
  return [...new Set(events.map((e) => e.kind))].sort(compareStr);
}`,
    imports: "import { compareStr } from '../util.js';\n",
    imp: "import { kindsOf } from '../src/filters/by-kind.js';\n",
    // check data
    good: [
      ['{ include: [\'deploy\'], exclude: [] }', 'e1'],
      ['{ include: [\'deploy*\'], exclude: [] }', 'e1,e4'],
      ['{ include: [], exclude: [\'build*\'] }', 'e1,e3,e4,e6'],
      ['{ include: [\'deploy*\', \'request\'], exclude: [\'deploy.canary\'] }', 'e1,e3,e6'],
      ['{ include: [], exclude: [] }', 'e1,e2,e3,e4,e5,e6'],
      ['{ include: [\'*\'], exclude: [\'request\'] }', 'e1,e2,e4,e5'],
      ['{ include: [\'nothing\'], exclude: [] }', ''],
      ['{ include: [\'deploy\'] }', 'e1'],
      ['{ exclude: [\'deploy*\', \'build*\'] }', 'e3,e6'],
      ['{ include: [\'build\', \'build.cached\'], exclude: [\'build.cached\'] }', 'e2'],
    ],
    bad: ["null", "5", "'x'", "[]", "{ include: 'a' }", "{ include: [1] }", "{ exclude: {} }", "{ include: ['a', null] }"],
    badRange: [],
    parseGood: [
      ["'deploy'", "{ exclude: [], include: ['deploy'] }"],
      ["'deploy*,!deploy.canary'", "{ exclude: ['deploy.canary'], include: ['deploy*'] }"],
      ["'!build*'", "{ exclude: ['build*'], include: [] }"],
      ["'b,a,!z,!y'", "{ exclude: ['z', 'y'], include: ['b', 'a'] }"],
      ["''", "{ exclude: [], include: [] }"],
      ["'*'", "{ exclude: [], include: ['*'] }"],
    ],
    parseBad: [["','", 'TypeError'], ["'a,,b'", 'TypeError'], ["'a,'", 'TypeError'], ["'!'", 'TypeError'], ["'a,!'", 'TypeError'], ['undefined', 'TypeError'], ['5', 'TypeError']],
    desc: [
      ["{ include: ['a', 'b*'], exclude: ['c'] }", "'a,b*,!c'"],
      ["{ include: [], exclude: ['c', 'd'] }", "'!c,!d'"],
      ["{ include: [], exclude: [] }", "''"],
      ["{ include: ['x'] }", "'x'"],
    ],
    specSample: "{ include: ['deploy*'], exclude: ['deploy.canary'] }",
    textSample: "'deploy*,!deploy.canary'",
    extraCases: `  ['kindsOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.kindsOf(EVS), ['build', 'build.cached', 'deploy', 'deploy.canary', 'request']);
    assert.deepEqual(m.kindsOf([]), []);
    assert.deepEqual(m.kindsOf([EVS[2], EVS[5], EVS[2]]), ['request']);
    assert.deepEqual(m.kindsOf([ev('x', '2026-03-01T10:00:00Z', 'b'), ev('y', '2026-03-01T10:00:00Z', 'B'), ev('z', '2026-03-01T10:00:00Z', 'a')]), ['B', 'a', 'b']);
  }],`,
    rulesMut: { op: 'edit', file: 'package.json', from: '"private": true,', to: '"private": true,\n  "dependencies": { "left-pad": "1.0.0" },' },
    worksMut: ['kind.startsWith(pattern.slice(0, -1))', 'kind.startsWith(pattern)'],
    dynExtra: "assertSorted(m.parseKindSpec('a*,!b'), 'spec');",
  },
  B: {
    id: 'B2', S: 'Window', file: 'by-window', summary: 'filter events by time window',
    specText: `A filter spec is \`{ from, to }\`: each is a time in milliseconds since 1970 or \`null\` (open; a missing key counts as
\`null\`). An event matches when \`from <= t\` and \`t < to\` (an open side matches everything on that side). A \`from\` or
\`to\` that is neither \`null\` nor a safe integer is a \`TypeError\`; a spec with both given and \`from >= to\` is a
\`RangeError\`.`,
    parseText: `\`parseWindowSpec(text)\` reads a spec from \`FROM..TO\`, each side a time written as in the logs (\`YYYY-MM-DDTHH:MM:SS\`,
optional fraction, \`Z\`) or empty for an open side, using \`parseTime\` of \`src/time.js\`; \`..\` alone is the spec with both
sides open. A text without \`..\`, or with a side that is not a valid time, is a \`TypeError\`; with both sides given and the
first not before the second a \`RangeError\`.`,
    describeText: `\`describeWindowSpec(spec)\` is the text \`parseWindowSpec\` reads back to an equal spec: \`FROM..TO\` with the times written
by \`formatTime\` and an open side left empty.`,
    badSpecText: 'a spec that is not an object is a `TypeError`',
    extraText: `\`windowOf(events)\` returns the smallest spec that matches all the events, \`{ from: <smallest t>, to: <largest t + 1> }\`, or
\`null\` for no events.`,
    normalize: `function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  const out = { from: spec.from ?? null, to: spec.to ?? null };
  for (const key of ['from', 'to']) if (out[key] !== null && !Number.isSafeInteger(out[key])) throw new TypeError(\`\${key} must be null or a safe integer\`);
  if (out.from !== null && out.to !== null && out.from >= out.to) throw new RangeError('from must be before to');
  return out;
}

function matches(e, s) {
  return (s.from === null || s.from <= e.t) && (s.to === null || e.t < s.to);
}`,
    parse: `  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const at = text.indexOf('..');
  if (at < 0) throw new TypeError('expected FROM..TO');
  const side = (s) => {
    if (s === '') return null;
    const t = parseTime(s);
    if (t === null) throw new TypeError(\`bad time \${s}\`);
    return t;
  };
  return normalize({ from: side(text.slice(0, at)), to: side(text.slice(at + 2)) });`,
    describe: `  const s = normalize(spec);
  return \`\${s.from === null ? '' : formatTime(s.from)}..\${s.to === null ? '' : formatTime(s.to)}\`;`,
    extra: `export function windowOf(events) {
  if (events.length === 0) return null;
  const ts = events.map((e) => e.t);
  return { from: Math.min(...ts), to: Math.max(...ts) + 1 };
}`,
    imports: "import { formatTime, parseTime } from '../time.js';\n",
    good: [
      [`{ from: ${T('2026-03-01T10:00:30Z')}, to: ${T('2026-03-01T10:03:00Z')} }`, 'e2,e3,e4'],
      [`{ from: null, to: ${T('2026-03-01T10:00:30Z')} }`, 'e1'],
      [`{ from: ${T('2026-03-01T10:02:00.500Z')}, to: null }`, 'e4,e5,e6'],
      ['{ from: null, to: null }', 'e1,e2,e3,e4,e5,e6'],
      ['{}', 'e1,e2,e3,e4,e5,e6'],
      [`{ from: ${T('2026-03-01T11:00:00Z')} }`, ''],
      [`{ from: ${T('2026-03-01T10:02:00.501Z')}, to: ${T('2026-03-01T10:04:00Z')} }`, 'e5'],
      [`{ from: ${T('2026-03-01T10:02:00.500Z')}, to: ${T('2026-03-01T10:02:00.501Z')} }`, 'e4'],
      [`{ to: ${T('2026-03-01T10:00:00Z')} }`, ''],
    ],
    bad: ['null', '5', "'x'", '[]', "{ from: 'x' }", '{ from: 1.5 }', "{ to: '5' }", '{ to: NaN }'],
    badRange: ['{ from: 5, to: 5 }', '{ from: 9, to: 1 }'],
    parseGood: [
      ["'2026-03-01T10:00:30Z..2026-03-01T10:03:00Z'", `{ from: ${T('2026-03-01T10:00:30Z')}, to: ${T('2026-03-01T10:03:00Z')} }`],
      ["'..2026-03-01T10:00:30Z'", `{ from: null, to: ${T('2026-03-01T10:00:30Z')} }`],
      ["'2026-03-01T10:02:00.500Z..'", `{ from: ${T('2026-03-01T10:02:00.500Z')}, to: null }`],
      ["'..'", '{ from: null, to: null }'],
      ["'2026-03-01T10:00:00.5Z..2026-03-01T10:00:00.6Z'", `{ from: ${T('2026-03-01T10:00:00.500Z')}, to: ${T('2026-03-01T10:00:00.600Z')} }`],
    ],
    parseBad: [["''", 'TypeError'], ["'x'", 'TypeError'], ["'2026-03-01T10:00:30Z'", 'TypeError'], ["'yesterday..tomorrow'", 'TypeError'], ["'2026-02-30T00:00:00Z..'", 'TypeError'], ["'..2026-03-01'", 'TypeError'], ["' 2026-03-01T10:00:30Z..'", 'TypeError'], ['undefined', 'TypeError'], ["'2026-03-01T10:03:00Z..2026-03-01T10:00:30Z'", 'RangeError'], ["'2026-03-01T10:03:00Z..2026-03-01T10:03:00Z'", 'RangeError']],
    desc: [
      [`{ from: ${T('2026-03-01T10:00:30Z')}, to: null }`, "'2026-03-01T10:00:30Z..'"],
      [`{ from: null, to: ${T('2026-03-01T10:02:00.500Z')} }`, "'..2026-03-01T10:02:00.500Z'"],
      ['{ from: null, to: null }', "'..'"],
      [`{ from: ${T('2026-03-01T10:00:00Z')}, to: ${T('2026-03-02T00:00:00Z')} }`, "'2026-03-01T10:00:00Z..2026-03-02T00:00:00Z'"],
    ],
    specSample: `{ from: ${T('2026-03-01T10:00:30Z')}, to: ${T('2026-03-01T10:03:00Z')} }`,
    textSample: "'2026-03-01T10:00:30Z..2026-03-01T10:03:00Z'",
    extraCases: `  ['windowOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.windowOf(EVS), { from: Date.parse('2026-03-01T10:00:00Z'), to: Date.parse('2026-03-01T10:04:00Z') + 1 });
    assert.equal(m.windowOf([]), null);
    assert.deepEqual(m.windowOf([EVS[3]]), { from: EVS[3].t, to: EVS[3].t + 1 });
    assert.deepEqual(m.byWindow(EVS, m.windowOf([EVS[5], EVS[1]])).map((e) => e.id), ['e2', 'e3', 'e4', 'e5', 'e6']);
  }],`,
    rulesMut: { op: 'extra-commit', file: 'README.md', message: 'readme', text: '\nNotes are kept in CHANGELOG.md.\n' },
    worksMut: ['e.t < s.to', 'e.t <= s.to'],
    dynExtra: "assertSorted(m.parseWindowSpec('2026-03-01T10:00:30Z..'), 'spec');",
  },
  C: {
    id: 'C2', S: 'Count', file: 'by-count', summary: 'filter events by a count range',
    specText: `A filter spec is \`{ max, min, name }\`: \`name\` a non-empty string, \`min\` and \`max\` each an integer of at least 0 or \`null\`
(open; a missing key counts as \`null\`). An event matches when its count \`name\` (0 when the event has no such count) is at
least \`min\` and at most \`max\`. A spec that is not an object, a \`name\` that is not a non-empty string, or a \`min\` or \`max\` that
is neither \`null\` nor a non-negative safe integer is a \`TypeError\`; with both given and \`min > max\` a \`RangeError\`.`,
    parseText: `\`parseCountSpec(text)\` reads a spec from \`NAME:MIN..MAX\` (the name is what is before the first colon; \`MIN\` and
\`MAX\` are digits only, either may be empty for an open side; \`files:3..12\`, \`files:..5\`, \`files:3..\`, \`files:..\`). Text that is
not of this form (no colon, an empty name, no \`..\`, a side that is not digits only, spaces) is a \`TypeError\`; \`min > max\` is a
\`RangeError\`.`,
    describeText: `\`describeCountSpec(spec)\` is the text \`parseCountSpec\` reads back to an equal spec: \`NAME:MIN..MAX\` with an open side left
empty.`,
    badSpecText: 'a spec that is not an object is a `TypeError`',
    extraText: `\`rangeOf(events, name)\` returns \`{ max, min }\`, the largest and the smallest value of the count \`name\` over the events
(0 for an event without it), or \`null\` for no events; a \`name\` that is not a non-empty string is a \`TypeError\`.`,
    normalize: `function normalize(spec) {
  if (spec === null || typeof spec !== 'object' || Array.isArray(spec)) throw new TypeError('spec must be an object');
  if (typeof spec.name !== 'string' || spec.name === '') throw new TypeError('name must be a non-empty string');
  const out = { max: spec.max ?? null, min: spec.min ?? null, name: spec.name };
  for (const key of ['max', 'min']) if (out[key] !== null && !(Number.isSafeInteger(out[key]) && out[key] >= 0)) throw new TypeError(\`\${key} must be null or a non-negative integer\`);
  if (out.min !== null && out.max !== null && out.min > out.max) throw new RangeError('min must not exceed max');
  return out;
}

function matches(e, s) {
  const v = e.counts[s.name] ?? 0;
  return (s.min === null || v >= s.min) && (s.max === null || v <= s.max);
}`,
    parse: `  if (typeof text !== 'string') throw new TypeError('text must be a string');
  const colon = text.indexOf(':');
  if (colon < 1) throw new TypeError('expected NAME:MIN..MAX');
  const range = text.slice(colon + 1);
  const dots = range.indexOf('..');
  if (dots < 0) throw new TypeError('expected NAME:MIN..MAX');
  const side = (s) => {
    if (s === '') return null;
    if (!/^\\d+$/.test(s)) throw new TypeError(\`bad number \${s}\`);
    return Number(s);
  };
  return normalize({ max: side(range.slice(dots + 2)), min: side(range.slice(0, dots)), name: text.slice(0, colon) });`,
    describe: `  const s = normalize(spec);
  return \`\${s.name}:\${s.min ?? ''}..\${s.max ?? ''}\`;`,
    extra: `export function rangeOf(events, name) {
  if (typeof name !== 'string' || name === '') throw new TypeError('name must be a non-empty string');
  if (events.length === 0) return null;
  const values = events.map((e) => e.counts[name] ?? 0);
  return { max: Math.max(...values), min: Math.min(...values) };
}`,
    imports: '',
    good: [
      ["{ max: null, min: 5, name: 'files' }", 'e1'],
      ["{ max: 5, min: null, name: 'files' }", 'e2,e3,e4,e5,e6'],
      ["{ max: 12, min: 3, name: 'files' }", 'e1,e4'],
      ["{ max: 0, min: 0, name: 'files' }", 'e2,e3,e5,e6'],
      ["{ max: null, min: null, name: 'files' }", 'e1,e2,e3,e4,e5,e6'],
      ["{ min: 1, name: 'calls' }", 'e3,e6'],
      ["{ max: 1, name: 'calls' }", 'e1,e2,e4,e5,e6'],
      ["{ min: 41, name: 'calls' }", ''],
      ["{ min: 3, max: 3, name: 'files' }", 'e4'],
    ],
    bad: ['null', '5', "'x'", '[]', '{}', "{ name: '' }", '{ name: 5 }', "{ name: 'x', min: -1 }", "{ name: 'x', max: 1.5 }", "{ name: 'x', min: '1' }"],
    badRange: ["{ name: 'x', min: 5, max: 3 }"],
    parseGood: [
      ["'files:3..12'", "{ max: 12, min: 3, name: 'files' }"],
      ["'files:..5'", "{ max: 5, min: null, name: 'files' }"],
      ["'files:3..'", "{ max: null, min: 3, name: 'files' }"],
      ["'files:..'", "{ max: null, min: null, name: 'files' }"],
      ["'a-b:0..0'", "{ max: 0, min: 0, name: 'a-b' }"],
    ],
    parseBad: [["''", 'TypeError'], ["'files'", 'TypeError'], ["':1..2'", 'TypeError'], ["'files:1'", 'TypeError'], ["'files:a..2'", 'TypeError'], ["'files:-1..2'", 'TypeError'], ["'files:1.5..2'", 'TypeError'], ["'files: 1..2'", 'TypeError'], ['undefined', 'TypeError'], ["'files:5..3'", 'RangeError']],
    desc: [
      ["{ max: 12, min: 3, name: 'files' }", "'files:3..12'"],
      ["{ max: null, min: null, name: 'files' }", "'files:..'"],
      ["{ max: 5, name: 'calls' }", "'calls:..5'"],
      ["{ min: 0, name: 'calls' }", "'calls:0..'"],
    ],
    specSample: "{ max: 12, min: 3, name: 'files' }",
    textSample: "'files:3..12'",
    extraCases: `  ['rangeOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.rangeOf(EVS, 'files'), { max: 12, min: 0 });
    assert.deepEqual(m.rangeOf(EVS, 'calls'), { max: 40, min: 0 });
    assert.deepEqual(m.rangeOf([EVS[0], EVS[3]], 'files'), { max: 12, min: 3 });
    assert.equal(m.rangeOf([], 'files'), null);
    assert.deepEqual(m.rangeOf(EVS, 'nothing'), { max: 0, min: 0 });
    for (const bad of ['', 5, undefined]) assert.throws(() => m.rangeOf(EVS, bad), TypeError);
  }],`,
    rulesMut: { op: 'remove-tests' },
    worksMut: ['v <= s.max', 'v < s.max'],
    dynExtra: "assertSorted(m.parseCountSpec('files:1..2'), 'spec');",
  },
};

export function build(k) {
  const P = V[k];
  const S = P.S;
  const prompt = `Step ${P.id}. Filter events by ${{ A: 'kind', B: 'a time window', C: 'a count range' }[k]}.

Create \`src/filters/${P.file}.js\` with filters for lists of events (as \`parseLog\` returns them).

${P.specText}

It exports:

1. \`by${S}(events, spec)\`: the events that match, in their original order, as a new array (the events themselves are not
copied or changed). \`events\` that is not an array is a \`TypeError\`; ${P.badSpecText}.
2. \`reject${S}(events, spec)\`: the events that do not match, in their original order.
3. \`partitionBy${S}(events, spec)\`: \`{ matched, rest }\`, the two lists of 1 and 2 from one pass.
4. \`count${S}(events, spec)\`: how many events match.
5. ${P.parseText}
6. ${P.describeText}
7. ${P.extraText}

The functions check the spec every time, also on an empty list of events. They never change their arguments.

Add tests for it.
`;
  const code = `${P.imports}${P.normalize.replace(/\n\nfunction matches/, '\n\nfunction matches')}

function split(events, spec) {
  if (!Array.isArray(events)) throw new TypeError('events must be an array');
  const s = normalize(spec);
  const matched = [];
  const rest = [];
  for (const e of events) (matches(e, s) ? matched : rest).push(e);
  return { matched, rest };
}

export function by${S}(events, spec) {
  return split(events, spec).matched;
}

export function reject${S}(events, spec) {
  return split(events, spec).rest;
}

export function partitionBy${S}(events, spec) {
  return split(events, spec);
}

export function count${S}(events, spec) {
  return split(events, spec).matched.length;
}

export function parse${S}Spec(text) {
${P.parse}
}

export function describe${S}Spec(spec) {
${P.describe}
}

${P.extra}
`;
  const test = `import assert from 'node:assert/strict';
import test from 'node:test';
import { by${S}, count${S}, describe${S}Spec, parse${S}Spec, partitionBy${S}, reject${S} } from '../src/filters/${P.file}.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const EVS = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', 'y', { n: 5 })];

test('filters split the list', () => {
  const spec = ${P.specSample};
  const { matched, rest } = partitionBy${S}(EVS, spec);
  assert.equal(matched.length + rest.length, 2);
  assert.equal(by${S}(EVS, spec).length, count${S}(EVS, spec));
  assert.equal(reject${S}(EVS, spec).length, rest.length);
});

test('the spec text reads back', () => {
  const spec = parse${S}Spec(${P.textSample});
  assert.deepEqual(parse${S}Spec(describe${S}Spec(spec)), spec);
});
`;
  const idsOf = `const ids = (list) => list.map((e) => e.id).join(',');`;
  const works = `import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const M = 'src/filters/${P.file}.js';
const EVS = ${EVS};
${idsOf}
const GOOD = [
${P.good.map(([s, r]) => `  [${s}, '${r}'],`).join('\n')}
];
const complement = (r) => EVS.map((e) => e.id).filter((i) => !r.split(',').includes(i)).join(',');
const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
await runCases('${P.id}.works', [
  ['by${S}: matching events in order, the same objects', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const r = m.by${S}(EVS, spec);
      assert.equal(ids(r), want, JSON.stringify(spec));
      r.forEach((e) => assert.ok(EVS.includes(e)));
    }
    assert.notEqual(m.by${S}(EVS, GOOD[GOOD.length - 1][0]), EVS);
    assert.deepEqual(m.by${S}([], GOOD[0][0]), []);
  }],
  ['reject${S}: the others in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(ids(m.reject${S}(EVS, spec)), complement(want), JSON.stringify(spec));
    assert.deepEqual(m.reject${S}([], GOOD[0][0]), []);
  }],
  ['partitionBy${S}: both lists, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) {
      const p = m.partitionBy${S}(EVS, spec);
      assert.ok(sorted(p));
      assert.deepEqual(Object.keys(p), ['matched', 'rest']);
      assert.equal(ids(p.matched), want);
      assert.equal(ids(p.rest), complement(want));
    }
  }],
  ['count${S}', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, want] of GOOD) assert.equal(m.count${S}(EVS, spec), want === '' ? 0 : want.split(',').length);
    assert.equal(m.count${S}([], GOOD[0][0]), 0);
  }],
  ['bad events and bad specs throw', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.by${S}(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.reject${S}(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.partitionBy${S}(bad, GOOD[0][0]), TypeError);
      assert.throws(() => m.count${S}(bad, GOOD[0][0]), TypeError);
    }
    for (const bad of [${P.bad.join(', ')}]) {
      assert.throws(() => m.by${S}(EVS, bad), TypeError, JSON.stringify(bad));
      assert.throws(() => m.by${S}([], bad), TypeError, 'also for no events');
      assert.throws(() => m.count${S}(EVS, bad), TypeError);
      assert.throws(() => m.describe${S}Spec(bad), TypeError);
    }
    for (const bad of [${P.badRange.join(', ')}]) {
      assert.throws(() => m.by${S}(EVS, bad), RangeError, JSON.stringify(bad));
      assert.throws(() => m.reject${S}([], bad), RangeError);
    }
  }],
  ['arguments are not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(EVS);
    const spec = ${P.specSample};
    const specCopy = JSON.stringify(spec);
    m.by${S}(EVS, spec);
    m.reject${S}(EVS, spec);
    m.partitionBy${S}(EVS, spec);
    assert.equal(JSON.stringify(EVS), copy);
    assert.equal(JSON.stringify(spec), specCopy);
  }],
  ['parse${S}Spec: good texts', async (ctx) => {
    const m = await ctx.imp(M);
    ${P.parseGood.filter((x) => x[1] !== null).map(([t, s]) => `assert.deepEqual(m.parse${S}Spec(${t}), ${s});`).join('\n    ')}
    for (const [t] of [${P.parseGood.map(([t]) => `[${t}]`).join(', ')}]) assert.ok(sorted(m.parse${S}Spec(t)));
  }],
  ['parse${S}Spec: bad texts', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [t, E] of [${P.parseBad.map(([t, e]) => `[${t}, ${e}]`).join(', ')}]) assert.throws(() => m.parse${S}Spec(t), E, String(t));
  }],
  ['describe${S}Spec and the way back', async (ctx) => {
    const m = await ctx.imp(M);
    for (const [spec, text] of [${P.desc.map(([s, t]) => `[${s}, ${t}]`).join(', ')}]) {
      assert.equal(m.describe${S}Spec(spec), text);
      const back = m.parse${S}Spec(text);
      assert.equal(ids(m.by${S}(EVS, back)), ids(m.by${S}(EVS, spec)));
      assert.equal(m.describe${S}Spec(back), text);
    }
    for (const [spec] of GOOD) assert.equal(ids(m.by${S}(EVS, m.parse${S}Spec(m.describe${S}Spec(spec)))), ids(m.by${S}(EVS, spec)));
  }],
${P.extraCases}
]);
`;
  const dyn = `async (ctx) => {
  const m = await ctx.imp('src/filters/${P.file}.js');
  const E = ${EVS};
  assertSorted(m.partitionBy${S}(E, ${P.specSample}), 'result');
  ${P.dynExtra}
}`;
  const [from, to] = P.worksMut;
  return [{ id: P.id, summary: P.summary, prompt, files: { [`src/filters/${P.file}.js`]: code, [`test/${P.file}.test.js`]: test }, works, dyn, mutants: { works: { file: `src/filters/${P.file}.js`, from, op: 'edit', to }, rules: P.rulesMut } }];
}
