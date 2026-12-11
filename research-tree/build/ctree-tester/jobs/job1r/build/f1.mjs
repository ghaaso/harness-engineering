// Step F1 of job1r: the parser, the time helpers and the small utilities.
export const summary = 'parse log lines, time helpers and utilities';
export const prompt = `Step F1. The reader of event logs, the time helpers and the utilities.

Create four modules.

1. \`src/parse.js\` exporting \`parseLog(text)\`, which takes the whole text of a log and returns \`{ errors, events }\`.

An event line is a JSON object with \`id\`, \`time\` and \`kind\` (all non-empty strings) and optionally \`counts\`, an object
whose values are integers of at least 0. \`time\` must be a calendar-valid UTC time written \`YYYY-MM-DDTHH:MM:SS\` with
optional one to three fraction digits, followed by \`Z\`. Blank lines (empty or only spaces) are skipped; lines may end
in \`\\r\\n\`. Line numbers count physical lines from 1.

For each good line, \`events\` gets \`{ counts, id, kind, line, t, time }\`: \`counts\` defaults to \`{}\` and has its keys in
alphabetical order, \`t\` is the time in milliseconds since 1970, \`line\` is the line number; fields other than these are
dropped. Events are in file order.

For each bad line, \`errors\` gets \`{ code, line }\`. The code is the first of these that applies: \`bad-json\` (the line is
not JSON, or not a JSON object), \`missing-field\` (id, time or kind missing, not a string or empty), \`bad-time\`,
\`bad-counts\` (counts present but not an object of non-negative integers). The text may be anything; \`parseLog\` never
throws on its input (a value that is not a string is read as its string form).

2. \`src/time.js\` exporting:

- \`parseTime(text)\`: the milliseconds since 1970 of a time written as above, or \`null\` when it is not a calendar-valid time
  of that form (so \`2026-02-30T00:00:00Z\` and \`2026-03-01T24:00:00Z\` give \`null\`). \`parseLog\` uses it.
- \`formatTime(ms)\`: the time as text in that form: seconds only when \`ms\` is a whole second (\`2026-03-01T10:00:00Z\`),
  otherwise with exactly three fraction digits (\`2026-03-01T10:00:00.500Z\`). \`ms\` that is not a safe integer is a
  \`TypeError\`; a time outside the years 0000 to 9999 is a \`RangeError\`.
- \`floorTo(ms, unit)\`: \`ms\` rounded down to the start of its \`minute\`, \`hour\` or \`day\` (UTC). Any other unit is a
  \`RangeError\`.
- \`parseDuration(text)\`: a length of time in milliseconds from a text of one to five parts written in this order, each
  an integer followed by its unit: \`d\`, \`h\`, \`m\`, \`s\`, \`ms\` (for example \`90s\`, \`1h30m\`, \`2d\`, \`250ms\`, \`1m30s250ms\`);
  parts may be left out but at least one must be given; \`null\` for anything else (empty text, a unit twice or out of
  order, spaces, signs, decimals).

3. \`src/util.js\` exporting:

- \`compareStr(a, b)\`: -1, 0 or 1 by plain string comparison (no locale).
- \`sortedObject(o)\`: a new object with the keys of \`o\` in alphabetical order (plain string comparison), same values.
- \`round(x, digits)\`: \`x\` rounded to \`digits\` decimal places as \`Math.round(x * 10 ** digits) / 10 ** digits\`; \`x\` that is
  not a finite number is a \`TypeError\`, \`digits\` that is not an integer from 0 to 9 a \`RangeError\`.
- \`sumCounts(list)\`: the sums by name over a list of count objects, as an object with its keys in alphabetical order
  (\`[]\` gives \`{}\`).
- \`groupBy(items, keyFn)\`: an object whose keys are \`String(keyFn(item))\` in alphabetical order; each value is the array of
  the items with that key, in their original order.

4. \`src/stats.js\` exporting functions on an array of numbers \`values\`. An argument that is not an array, or an element that is not a finite number, is a \`TypeError\`; the functions do not change \`values\`. An empty array gives \`null\` unless said otherwise.

- \`sum(values)\`: the sum (\`0\` for an empty array).
- \`mean(values)\`: the sum over the count.
- \`median(values)\`: the middle value of the sorted values; for an even count the mean of the two middle ones.
- \`percentile(values, p)\`: by the nearest-rank method: the value at rank \`ceil(p / 100 * n)\` of the sorted values (rank 1 for \`p\` = 0). \`p\` must be an integer from 0 to 100, else a \`RangeError\` (also for an empty array).
- \`variance(values)\`: the population variance (the mean of the squared differences from the mean); \`stddev(values)\`: its square root.
- \`minMax(values)\`: \`{ max, min }\`.
- \`describe(values)\`: \`{ count, max, mean, median, min }\` of the values; with no values \`count\` is 0 and the rest \`null\`.

Add tests for all four modules.
`;

export const files = {
  'src/util.js': `export function compareStr(a, b) {
  return a < b ? -1 : a > b ? 1 : 0;
}

export function sortedObject(o) {
  return Object.fromEntries(Object.keys(o).sort(compareStr).map((k) => [k, o[k]]));
}

export function round(x, digits) {
  if (typeof x !== 'number' || !Number.isFinite(x)) throw new TypeError('round needs a finite number');
  if (!Number.isInteger(digits) || digits < 0 || digits > 9) throw new RangeError('digits must be an integer from 0 to 9');
  const f = 10 ** digits;
  return Math.round(x * f) / f;
}

export function sumCounts(list) {
  const total = new Map();
  for (const counts of list) for (const [name, v] of Object.entries(counts)) total.set(name, (total.get(name) ?? 0) + v);
  return sortedObject(Object.fromEntries(total));
}

export function groupBy(items, keyFn) {
  const groups = new Map();
  for (const item of items) {
    const key = String(keyFn(item));
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(item);
  }
  return sortedObject(Object.fromEntries(groups));
}
`,
  'src/time.js': `const TIME_RE = /^(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})(?:\\.(\\d{1,3}))?Z$/;
const DURATION_RE = /^(?:(\\d+)d)?(?:(\\d+)h)?(?:(\\d+)m)?(?:(\\d+)s)?(?:(\\d+)ms)?$/;
const UNIT_MS = { day: 86400000, hour: 3600000, minute: 60000 };

export function parseTime(text) {
  if (typeof text !== 'string') return null;
  const m = TIME_RE.exec(text);
  if (!m) return null;
  const [y, mo, d, h, mi, s] = m.slice(1, 7).map(Number);
  const ms = m[7] ? Number(m[7].padEnd(3, '0')) : 0;
  if (h > 23 || mi > 59 || s > 59) return null;
  const t = Date.UTC(y, mo - 1, d, h, mi, s, ms);
  const back = new Date(t);
  if (back.getUTCFullYear() !== y || back.getUTCMonth() !== mo - 1 || back.getUTCDate() !== d) return null;
  return t;
}

export function formatTime(ms) {
  if (!Number.isSafeInteger(ms)) throw new TypeError('formatTime needs a safe integer');
  const d = new Date(ms);
  if (Number.isNaN(d.getTime()) || d.getUTCFullYear() < 0 || d.getUTCFullYear() > 9999) throw new RangeError('time out of range');
  const iso = d.toISOString();
  return ms % 1000 === 0 ? \`\${iso.slice(0, 19)}Z\` : \`\${iso.slice(0, 23)}Z\`;
}

export function floorTo(ms, unit) {
  const size = UNIT_MS[unit];
  if (size === undefined || !Object.hasOwn(UNIT_MS, unit)) throw new RangeError(\`unknown unit \${unit}\`);
  return Math.floor(ms / size) * size;
}

export function parseDuration(text) {
  if (typeof text !== 'string' || text === '') return null;
  const m = DURATION_RE.exec(text);
  if (!m) return null;
  const [d = 0, h = 0, mi = 0, s = 0, ms = 0] = m.slice(1).map((v) => (v === undefined ? 0 : Number(v)));
  return ((d * 24 + h) * 60 + mi) * 60000 + s * 1000 + ms;
}
`,
  'src/parse.js': `import { parseTime } from './time.js';
import { sortedObject } from './util.js';

function validCounts(c) {
  if (c === null || typeof c !== 'object' || Array.isArray(c)) return false;
  return Object.values(c).every((v) => Number.isSafeInteger(v) && v >= 0);
}

export function parseLog(text) {
  const events = [];
  const errors = [];
  String(text).split('\\n').forEach((raw, i) => {
    const line = i + 1;
    const s = raw.endsWith('\\r') ? raw.slice(0, -1) : raw;
    if (s.trim() === '') return;
    let v;
    try {
      v = JSON.parse(s);
    } catch {
      errors.push({ code: 'bad-json', line });
      return;
    }
    if (v === null || typeof v !== 'object' || Array.isArray(v)) {
      errors.push({ code: 'bad-json', line });
      return;
    }
    for (const f of ['id', 'time', 'kind']) {
      if (typeof v[f] !== 'string' || v[f] === '') {
        errors.push({ code: 'missing-field', line });
        return;
      }
    }
    const t = parseTime(v.time);
    if (t === null) {
      errors.push({ code: 'bad-time', line });
      return;
    }
    const counts = v.counts === undefined ? {} : v.counts;
    if (!validCounts(counts)) {
      errors.push({ code: 'bad-counts', line });
      return;
    }
    events.push({ counts: sortedObject(counts), id: v.id, kind: v.kind, line, t, time: v.time });
  });
  return { errors, events };
}
`,
  'src/stats.js': `function numbers(values) {
  if (!Array.isArray(values) || values.some((v) => typeof v !== 'number' || !Number.isFinite(v))) throw new TypeError('values must be an array of finite numbers');
  return values;
}

export function sum(values) {
  return numbers(values).reduce((a, b) => a + b, 0);
}

export function mean(values) {
  return numbers(values).length === 0 ? null : sum(values) / values.length;
}

function sorted(values) {
  return [...numbers(values)].sort((a, b) => a - b);
}

export function median(values) {
  const s = sorted(values);
  if (s.length === 0) return null;
  const mid = s.length >> 1;
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

export function percentile(values, p) {
  if (!Number.isInteger(p) || p < 0 || p > 100) throw new RangeError('p must be an integer from 0 to 100');
  const s = sorted(values);
  if (s.length === 0) return null;
  return s[Math.max(1, Math.ceil((p / 100) * s.length)) - 1];
}

export function variance(values) {
  const m = mean(values);
  return m === null ? null : values.reduce((a, v) => a + (v - m) ** 2, 0) / values.length;
}

export function stddev(values) {
  const v = variance(values);
  return v === null ? null : Math.sqrt(v);
}

export function minMax(values) {
  const s = sorted(values);
  return s.length === 0 ? null : { max: s[s.length - 1], min: s[0] };
}

export function describe(values) {
  const mm = minMax(values);
  return { count: values.length, max: mm ? mm.max : null, mean: mean(values), median: median(values), min: mm ? mm.min : null };
}
`,
  'test/parse.test.js': `import assert from 'node:assert/strict';
import test from 'node:test';
import { parseLog } from '../src/parse.js';
import { floorTo, formatTime, parseDuration, parseTime } from '../src/time.js';
import { mean, median, percentile } from '../src/stats.js';
import { compareStr, groupBy, round, sortedObject, sumCounts } from '../src/util.js';

test('a good line becomes an event', () => {
  const r = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"b":1,"a":2}}\\n');
  assert.deepEqual(r.errors, []);
  assert.deepEqual(r.events, [{ counts: { a: 2, b: 1 }, id: 'a', kind: 'x', line: 1, t: Date.UTC(2026, 2, 1, 10), time: '2026-03-01T10:00:00Z' }]);
});

test('bad lines give codes', () => {
  const r = parseLog('x\\n{"id":"a"}\\n{"id":"a","time":"nope","kind":"k"}\\n{"id":"a","time":"2026-03-01T10:00:00Z","kind":"k","counts":{"n":-1}}\\n');
  assert.deepEqual(r.errors.map((e) => e.code), ['bad-json', 'missing-field', 'bad-time', 'bad-counts']);
});

test('time helpers', () => {
  assert.equal(parseTime('2026-02-30T00:00:00Z'), null);
  assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 500)), '2026-03-01T10:00:00.500Z');
  assert.equal(floorTo(Date.UTC(2026, 2, 1, 10, 7, 9), 'hour'), Date.UTC(2026, 2, 1, 10));
  assert.equal(parseDuration('1h30m'), 5400000);
});

test('statistics', () => {
  assert.equal(mean([1, 2]), 1.5);
  assert.equal(median([3, 1, 2]), 2);
  assert.equal(percentile([1, 2, 3, 4], 50), 2);
});

test('utilities', () => {
  assert.equal(compareStr('a', 'b'), -1);
  assert.deepEqual(Object.keys(sortedObject({ b: 1, a: 2 })), ['a', 'b']);
  assert.equal(round(1.2345, 2), 1.23);
  assert.deepEqual(sumCounts([{ a: 1 }, { a: 2, b: 1 }]), { a: 3, b: 1 });
  assert.deepEqual(groupBy([1, 2, 3], (n) => n % 2), { 0: [2], 1: [1, 3] });
});
`,
};
export const works = `import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const E = (id, time, kind, counts, ln) => ({ counts, id, kind, line: ln, t: Date.parse(time), time });
const T = '2026-03-01T10:00:00Z';
await runCases('F1.works', [
  ['a good line becomes an event, counts sorted, fields dropped', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog(\`{"id":"a","time":"\${T}","kind":"x","counts":{"b":1,"a":2},"extra":9}\\n\`);
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.events, [E('a', T, 'x', { a: 2, b: 1 }, 1)]);
    assert.deepEqual(Object.keys(r.events[0].counts), ['a', 'b']);
    assert.deepEqual(parseLog(log(line('n', T, 'x'))).events[0].counts, {});
  }],
  ['blank lines, CRLF and physical line numbers', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog(\`\\n  \\n\${line('a', T, 'x', { n: 1 })}\\r\\n\\r\\n\${line('b', '2026-03-01T10:00:01.5Z', 'y', {})}\`);
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.events.map((e) => [e.id, e.line]), [['a', 3], ['b', 5]]);
    assert.equal(r.events[1].t, Date.parse('2026-03-01T10:00:01.500Z'));
  }],
  ['error codes in order of priority', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    const r = parseLog([
      'nope', '[1]', 'null', '{"id":"a","time":"' + T + '"}', '{"id":"","time":"' + T + '","kind":"k"}', '{"id":"a","time":5,"kind":"k"}',
      '{"id":"a","time":"2026-02-30T10:00:00Z","kind":"k"}', '{"id":"a","time":"2026-03-01 10:00:00","kind":"k"}',
      '{"id":"a","time":"' + T + '","kind":"k","counts":[1]}', '{"id":"a","time":"' + T + '","kind":"k","counts":{"n":1.5}}',
      '{"id":"a","time":"' + T + '","kind":"k","counts":{"n":"1"}}', '{"id":"a","time":"' + T + '","kind":"k","counts":null}',
    ].join('\\n'));
    assert.deepEqual(r.errors.map((e) => e.code), ['bad-json', 'bad-json', 'bad-json', 'missing-field', 'missing-field', 'missing-field', 'bad-time', 'bad-time', 'bad-counts', 'bad-counts', 'bad-counts', 'bad-counts']);
    assert.deepEqual(r.errors.map((e) => e.line), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    assert.deepEqual(r.events, []);
  }],
  ['parseLog never throws', async (ctx) => {
    const { parseLog } = await ctx.imp('src/parse.js');
    for (const v of [undefined, null, 5, {}, '', '\\u0000']) assert.doesNotThrow(() => parseLog(v));
    assert.deepEqual(parseLog(''), { errors: [], events: [] });
  }],
  ['parseTime', async (ctx) => {
    const { parseTime } = await ctx.imp('src/time.js');
    assert.equal(parseTime('2026-03-01T10:00:00Z'), Date.UTC(2026, 2, 1, 10));
    assert.equal(parseTime('2026-03-01T10:00:00.5Z'), Date.UTC(2026, 2, 1, 10, 0, 0, 500));
    assert.equal(parseTime('2026-03-01T10:00:00.12Z'), Date.UTC(2026, 2, 1, 10, 0, 0, 120));
    assert.equal(parseTime('2024-02-29T00:00:00Z'), Date.UTC(2024, 1, 29));
    for (const bad of ['2026-02-30T00:00:00Z', '2025-02-29T00:00:00Z', '2026-03-01T24:00:00Z', '2026-03-01T10:60:00Z', '2026-03-01T10:00:60Z', '2026-03-01T10:00:00', '2026-03-01T10:00:00+00:00', '2026-03-01T10:00:00.1234Z', '2026-3-1T10:00:00Z', '', 'yesterday', ' 2026-03-01T10:00:00Z']) assert.equal(parseTime(bad), null, bad);
    assert.equal(parseTime(undefined), null);
  }],
  ['formatTime', async (ctx) => {
    const { formatTime, parseTime } = await ctx.imp('src/time.js');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10)), '2026-03-01T10:00:00Z');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 500)), '2026-03-01T10:00:00.500Z');
    assert.equal(formatTime(Date.UTC(2026, 2, 1, 10, 0, 0, 5)), '2026-03-01T10:00:00.005Z');
    assert.equal(formatTime(0), '1970-01-01T00:00:00Z');
    assert.equal(parseTime(formatTime(1772359200123)), 1772359200123);
    assert.throws(() => formatTime(1.5), TypeError);
    assert.throws(() => formatTime('5'), TypeError);
    assert.throws(() => formatTime(NaN), TypeError);
    assert.throws(() => formatTime(Date.UTC(10000, 0, 1)), RangeError);
    assert.throws(() => formatTime(9e15), RangeError);
  }],
  ['floorTo', async (ctx) => {
    const { floorTo } = await ctx.imp('src/time.js');
    const t = Date.UTC(2026, 2, 1, 10, 7, 9, 321);
    assert.equal(floorTo(t, 'minute'), Date.UTC(2026, 2, 1, 10, 7));
    assert.equal(floorTo(t, 'hour'), Date.UTC(2026, 2, 1, 10));
    assert.equal(floorTo(t, 'day'), Date.UTC(2026, 2, 1));
    assert.equal(floorTo(Date.UTC(2026, 2, 1, 10), 'hour'), Date.UTC(2026, 2, 1, 10));
    for (const u of ['week', '', 'minutes', 'toString', undefined]) assert.throws(() => floorTo(t, u), RangeError, String(u));
  }],
  ['parseDuration', async (ctx) => {
    const { parseDuration } = await ctx.imp('src/time.js');
    assert.equal(parseDuration('90s'), 90000);
    assert.equal(parseDuration('1h30m'), 5400000);
    assert.equal(parseDuration('2d'), 172800000);
    assert.equal(parseDuration('250ms'), 250);
    assert.equal(parseDuration('1m30s250ms'), 90250);
    assert.equal(parseDuration('1d2h3m4s5ms'), 93784005);
    assert.equal(parseDuration('0s'), 0);
    for (const bad of ['', 'h', '5', '1h1h', '30m1h', '1 h', '-5s', '1.5h', '5x', '1s1d', 'ms', '5m ', undefined, 5]) assert.equal(parseDuration(bad), null, String(bad));
  }],
  ['compareStr and sortedObject', async (ctx) => {
    const { compareStr, sortedObject } = await ctx.imp('src/util.js');
    assert.equal(compareStr('a', 'b'), -1);
    assert.equal(compareStr('b', 'a'), 1);
    assert.equal(compareStr('a', 'a'), 0);
    assert.equal(compareStr('B', 'a'), -1);
    assert.equal(compareStr('a', 'ab'), -1);
    const o = sortedObject({ b: 1, B: 2, a: 3, ab: 4, a_: 5 });
    assert.deepEqual(Object.keys(o), ['B', 'a', 'a_', 'ab', 'b']);
    assert.equal(o.B, 2);
  }],
  ['round', async (ctx) => {
    const { round } = await ctx.imp('src/util.js');
    assert.equal(round(1.2345, 2), 1.23);
    assert.equal(round(2.5, 0), 3);
    assert.equal(round(0.3333333, 3), 0.333);
    assert.equal(round(5, 3), 5);
    assert.equal(round(0.6667, 3), 0.667);
    assert.throws(() => round(NaN, 2), TypeError);
    assert.throws(() => round(Infinity, 2), TypeError);
    assert.throws(() => round('1', 2), TypeError);
    for (const d of [-1, 10, 1.5, '2', undefined]) assert.throws(() => round(1, d), RangeError, String(d));
  }],
  ['stats: sum, mean, median', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    assert.equal(m.sum([]), 0);
    assert.equal(m.sum([1, 2, 3.5]), 6.5);
    assert.equal(m.mean([1, 2]), 1.5);
    assert.equal(m.mean([4]), 4);
    assert.equal(m.mean([]), null);
    assert.equal(m.median([3, 1, 2]), 2);
    assert.equal(m.median([4, 1, 3, 2]), 2.5);
    assert.equal(m.median([5]), 5);
    assert.equal(m.median([]), null);
    assert.equal(m.median([-1, -3]), -2);
    const v = [3, 1, 2];
    m.median(v);
    assert.deepEqual(v, [3, 1, 2]);
  }],
  ['stats: percentile', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    const v = [15, 20, 35, 40, 50];
    assert.equal(m.percentile(v, 0), 15);
    assert.equal(m.percentile(v, 5), 15);
    assert.equal(m.percentile(v, 30), 20);
    assert.equal(m.percentile(v, 40), 20);
    assert.equal(m.percentile(v, 50), 35);
    assert.equal(m.percentile(v, 100), 50);
    assert.equal(m.percentile([50, 15, 40, 20, 35], 75), 40);
    assert.equal(m.percentile([7], 99), 7);
    assert.equal(m.percentile([], 50), null);
    for (const p of [-1, 101, 1.5, '50', undefined, NaN]) {
      assert.throws(() => m.percentile(v, p), RangeError, String(p));
      assert.throws(() => m.percentile([], p), RangeError, String(p));
    }
  }],
  ['stats: variance, stddev, minMax', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    const v = [2, 4, 4, 4, 5, 5, 7, 9];
    assert.equal(m.variance(v), 4);
    assert.equal(m.stddev(v), 2);
    assert.equal(m.variance([5]), 0);
    assert.equal(m.variance([]), null);
    assert.equal(m.stddev([]), null);
    assert.equal(m.stddev([1, 3]), 1);
    assert.deepEqual(m.minMax([3, -1, 8, 2]), { max: 8, min: -1 });
    assert.deepEqual(m.minMax([4]), { max: 4, min: 4 });
    assert.equal(m.minMax([]), null);
  }],
  ['stats: describe and bad input', async (ctx) => {
    const m = await ctx.imp('src/stats.js');
    assert.deepEqual(m.describe([4, 1, 3, 2]), { count: 4, max: 4, mean: 2.5, median: 2.5, min: 1 });
    assert.deepEqual(m.describe([]), { count: 0, max: null, mean: null, median: null, min: null });
    assert.deepEqual(Object.keys(m.describe([1])), ['count', 'max', 'mean', 'median', 'min']);
    for (const bad of [null, undefined, 'abc', {}, 5, [1, '2'], [NaN], [Infinity], [null], [1, undefined]]) {
      for (const fn of ['sum', 'mean', 'median', 'variance', 'stddev', 'minMax']) assert.throws(() => m[fn](bad), TypeError, fn + ' ' + String(bad));
      assert.throws(() => m.percentile(bad, 50), TypeError);
    }
  }],
  ['sumCounts and groupBy', async (ctx) => {
    const { groupBy, sumCounts } = await ctx.imp('src/util.js');
    assert.deepEqual(sumCounts([]), {});
    const s = sumCounts([{ b: 1 }, { a: 2, b: 3 }, {}]);
    assert.deepEqual(s, { a: 2, b: 4 });
    assert.deepEqual(Object.keys(s), ['a', 'b']);
    const g = groupBy([{ k: 'b', n: 1 }, { k: 'a', n: 2 }, { k: 'b', n: 3 }, { k: 10, n: 4 }], (x) => x.k);
    assert.deepEqual(Object.keys(g), ['10', 'a', 'b']);
    assert.deepEqual(g.b.map((x) => x.n), [1, 3]);
    assert.deepEqual(groupBy([], (x) => x), {});
  }],
]);
`;
