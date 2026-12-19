// Slot 3 of each set: aggregates over events (A3 per period, B3 rankings, C3 rates).
const NOTRANS = { op: 'transcript', variant: 'no-test-run' };

const A = {
  id: 'A3', summary: 'events per period', file: 'per-bucket',
  prompt: `Step A3. Events per period.

Create \`src/agg/per-bucket.js\` for events (as \`parseLog\` returns them) and for lists of buckets. A bucket is
\`{ count, counts, key }\`: \`key\` the start of a period as \`formatTime\` writes it, \`count\` the number of events in that
period, \`counts\` the sums of each count name over them (\`sumCounts\` of \`src/util.js\`). A \`unit\` is \`'minute'\`, \`'hour'\` or
\`'day'\` (UTC periods, with \`floorTo\` of \`src/time.js\`); any other unit is a \`RangeError\`, also when there are no events. An
argument that should be a list and is not is a \`TypeError\`. None of the functions changes its arguments.

It exports:

1. \`perBucket(events, unit)\`: the buckets of the periods that have events, sorted by \`key\`.
2. \`fillGaps(buckets, unit)\`: a new list, sorted by \`key\`, in which every period from the first bucket's to the last bucket's
   that has no bucket gets \`{ count: 0, counts: {}, key }\`. An empty list gives an empty list.
3. \`busiest(buckets)\`: the bucket (the same object) with the largest \`count\`; on a tie the one with the earlier \`key\`;
   \`null\` for no buckets.
4. \`movingSum(buckets, size, name)\`: for each bucket of the list, in order, \`{ key, sum }\` where \`sum\` adds up the bucket and
   the \`size - 1\` before it in the list (fewer at the start of the list): \`counts[name]\` of each (0 when it has none), or
   \`count\` when \`name\` is not given. \`size\` must be an integer of at least 1, else a \`RangeError\`. The list is used as given,
   gaps are not filled.
5. \`peakWindow(buckets, size)\`: over every run of \`size\` consecutive buckets of the list (the whole list when it is shorter),
   the run with the largest total \`count\`: \`{ count, from, to }\` with \`from\` and \`to\` the keys of its first and last bucket.
   On a tie the earliest run; \`null\` for no buckets. \`size\` as above.

Add tests for it.
`,
  code: `import { floorTo, formatTime, parseTime } from '../time.js';
import { compareStr, sumCounts } from '../util.js';

const SIZE = { day: 86400000, hour: 3600000, minute: 60000 };

function unitSize(unit) {
  if (!Object.hasOwn(SIZE, unit)) throw new RangeError(\`unknown unit \${unit}\`);
  return SIZE[unit];
}

function list(v, what) {
  if (!Array.isArray(v)) throw new TypeError(\`\${what} must be an array\`);
  return v;
}

function checkSize(size) {
  if (!Number.isInteger(size) || size < 1) throw new RangeError('size must be an integer of at least 1');
}

export function perBucket(events, unit) {
  unitSize(unit);
  const groups = new Map();
  for (const e of list(events, 'events')) {
    const key = formatTime(floorTo(e.t, unit));
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(e.counts);
  }
  return [...groups.keys()].sort(compareStr).map((key) => ({ count: groups.get(key).length, counts: sumCounts(groups.get(key)), key }));
}

export function fillGaps(buckets, unit) {
  const size = unitSize(unit);
  list(buckets, 'buckets');
  if (buckets.length === 0) return [];
  const have = new Map(buckets.map((b) => [b.key, b]));
  const keys = buckets.map((b) => b.key).sort(compareStr);
  const out = [];
  for (let t = parseTime(keys[0]); t <= parseTime(keys[keys.length - 1]); t += size) {
    const key = formatTime(t);
    out.push(have.get(key) ?? { count: 0, counts: {}, key });
  }
  return out;
}

export function busiest(buckets) {
  let best = null;
  for (const b of list(buckets, 'buckets')) {
    if (best === null || b.count > best.count || (b.count === best.count && compareStr(b.key, best.key) < 0)) best = b;
  }
  return best;
}

export function movingSum(buckets, size, name) {
  checkSize(size);
  const value = (b) => (name === undefined ? b.count : (b.counts[name] ?? 0));
  return list(buckets, 'buckets').map((b, i) => {
    let sum = 0;
    for (let j = Math.max(0, i - size + 1); j <= i; j += 1) sum += value(buckets[j]);
    return { key: b.key, sum };
  });
}

export function peakWindow(buckets, size) {
  checkSize(size);
  list(buckets, 'buckets');
  if (buckets.length === 0) return null;
  const n = Math.min(size, buckets.length);
  let best = null;
  for (let i = 0; i + n <= buckets.length; i += 1) {
    let count = 0;
    for (let j = i; j < i + n; j += 1) count += buckets[j].count;
    if (best === null || count > best.count) best = { count, from: buckets[i].key, to: buckets[i + n - 1].key };
  }
  return best;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { busiest, fillGaps, movingSum, peakWindow, perBucket } from '../src/agg/per-bucket.js';

const ev = (id, time, counts = {}) => ({ counts, id, kind: 'k', line: 1, t: Date.parse(time), time });

test('buckets per minute', () => {
  const b = perBucket([ev('a', '2026-03-01T10:00:10Z', { n: 2 }), ev('b', '2026-03-01T10:00:50Z', { n: 3 }), ev('c', '2026-03-01T10:02:00Z')], 'minute');
  assert.deepEqual(b, [{ count: 2, counts: { n: 5 }, key: '2026-03-01T10:00:00Z' }, { count: 1, counts: {}, key: '2026-03-01T10:02:00Z' }]);
  assert.equal(fillGaps(b, 'minute').length, 3);
  assert.equal(busiest(b), b[0]);
});

test('moving sums and the peak window', () => {
  const b = [{ count: 1, counts: {}, key: 'a' }, { count: 4, counts: {}, key: 'b' }, { count: 2, counts: {}, key: 'c' }];
  assert.deepEqual(movingSum(b, 2).map((x) => x.sum), [1, 5, 6]);
  assert.deepEqual(peakWindow(b, 2), { count: 6, from: 'b', to: 'c' });
  assert.throws(() => movingSum(b, 0), RangeError);
});
`,
  data: `const E = [
  ev('a', '2026-03-01T10:00:10Z', { n: 2 }, 1),
  ev('b', '2026-03-01T10:00:50Z', { n: 3 }, 2),
  ev('c', '2026-03-01T10:02:05Z', { m: 4, n: 1 }, 3),
  ev('d', '2026-03-01T10:02:30Z', { n: 5 }, 4),
  ev('e', '2026-03-01T10:05:00Z', { m: 1, n: 0 }, 5),
  ev('f', '2026-03-01T11:00:00Z', { n: 7 }, 6),
  ev('g', '2026-03-02T09:30:00Z', { n: 4 }, 7),
];
const K = (s) => \`2026-\${s}Z\`;
const bucket = (count, counts, key) => ({ count, counts, key });
const MIN = [
  bucket(2, { n: 5 }, K('03-01T10:00:00')), bucket(2, { m: 4, n: 6 }, K('03-01T10:02:00')), bucket(1, { m: 1, n: 0 }, K('03-01T10:05:00')),
  bucket(1, { n: 7 }, K('03-01T11:00:00')), bucket(1, { n: 4 }, K('03-02T09:30:00')),
];`,
  cases: `  ['perBucket by minute', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.perBucket(E, 'minute'), MIN);
    assert.deepEqual(m.perBucket([E[3], E[0], E[2]], 'minute').map((b) => b.key), [K('03-01T10:00:00'), K('03-01T10:02:00')]);
  }],
  ['perBucket by hour and day, empty input', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.perBucket(E, 'hour'), [bucket(5, { m: 5, n: 11 }, K('03-01T10:00:00')), bucket(1, { n: 7 }, K('03-01T11:00:00')), bucket(1, { n: 4 }, K('03-02T09:00:00'))]);
    assert.deepEqual(m.perBucket(E, 'day'), [bucket(6, { m: 5, n: 18 }, K('03-01T00:00:00')), bucket(1, { n: 4 }, K('03-02T00:00:00'))]);
    assert.deepEqual(m.perBucket([], 'day'), []);
  }],
  ['perBucket: bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const u of ['week', '', undefined, 'toString']) assert.throws(() => m.perBucket(E, u), RangeError, String(u));
    assert.throws(() => m.perBucket([], 'week'), RangeError);
    for (const bad of [null, undefined, 'x', {}]) assert.throws(() => m.perBucket(bad, 'day'), TypeError);
    const copy = JSON.stringify(E);
    m.perBucket(E, 'hour');
    assert.equal(JSON.stringify(E), copy);
  }],
  ['fillGaps', async (ctx) => {
    const m = await ctx.imp(M);
    const f = m.fillGaps(MIN.slice(0, 3), 'minute');
    assert.deepEqual(f.map((b) => b.key), ['10:00', '10:01', '10:02', '10:03', '10:04', '10:05'].map((s) => K(\`03-01T\${s}:00\`)));
    assert.deepEqual(f.map((b) => b.count), [2, 0, 2, 0, 0, 1]);
    assert.deepEqual(f[1], bucket(0, {}, K('03-01T10:01:00')));
    assert.equal(f[0], MIN[0]);
    const h = m.fillGaps(m.perBucket(E, 'hour'), 'hour');
    assert.equal(h.length, 24);
    assert.equal(h[23].key, K('03-02T09:00:00'));
    assert.deepEqual(m.fillGaps(m.perBucket(E, 'day'), 'day').map((b) => b.count), [6, 1]);
  }],
  ['fillGaps: edges and errors', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.fillGaps([], 'hour'), []);
    assert.deepEqual(m.fillGaps([MIN[0]], 'minute'), [MIN[0]]);
    assert.deepEqual(m.fillGaps([MIN[1], MIN[0]], 'minute').map((b) => b.count), [2, 0, 2]);
    assert.throws(() => m.fillGaps(MIN, 'week'), RangeError);
    assert.throws(() => m.fillGaps([], 'week'), RangeError);
    assert.throws(() => m.fillGaps(null, 'day'), TypeError);
  }],
  ['busiest', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.busiest(MIN), MIN[0]);
    assert.equal(m.busiest([MIN[2], MIN[3]]), MIN[2]);
    assert.equal(m.busiest([MIN[3], MIN[2]]), MIN[2]);
    assert.equal(m.busiest([bucket(1, {}, 'b'), bucket(3, {}, 'a'), bucket(3, {}, 'c')]).key, 'a');
    assert.equal(m.busiest([]), null);
    assert.throws(() => m.busiest('x'), TypeError);
  }],
  ['movingSum', async (ctx) => {
    const m = await ctx.imp(M);
    const B = [bucket(1, { n: 1 }, 'a'), bucket(4, { n: 0, m: 2 }, 'b'), bucket(2, { n: 5 }, 'c'), bucket(0, {}, 'd'), bucket(3, { n: 2 }, 'e')];
    assert.deepEqual(m.movingSum(B, 1), [{ key: 'a', sum: 1 }, { key: 'b', sum: 4 }, { key: 'c', sum: 2 }, { key: 'd', sum: 0 }, { key: 'e', sum: 3 }]);
    assert.deepEqual(m.movingSum(B, 2).map((x) => x.sum), [1, 5, 6, 2, 3]);
    assert.deepEqual(m.movingSum(B, 3).map((x) => x.sum), [1, 5, 7, 6, 5]);
    assert.deepEqual(m.movingSum(B, 9).map((x) => x.sum), [1, 5, 7, 7, 10]);
    assert.deepEqual(m.movingSum(B, 2, 'n').map((x) => x.sum), [1, 1, 5, 5, 2]);
    assert.deepEqual(m.movingSum(B, 2, 'm').map((x) => x.sum), [0, 2, 2, 0, 0]);
    assert.deepEqual(m.movingSum([], 2), []);
  }],
  ['movingSum and peakWindow: bad sizes', async (ctx) => {
    const m = await ctx.imp(M);
    for (const s of [0, -1, 1.5, '2', undefined, NaN]) {
      assert.throws(() => m.movingSum(MIN, s), RangeError, String(s));
      assert.throws(() => m.peakWindow(MIN, s), RangeError, String(s));
    }
    assert.throws(() => m.movingSum(null, 1), TypeError);
    assert.throws(() => m.peakWindow(null, 1), TypeError);
  }],
  ['peakWindow', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.peakWindow(MIN, 1), { count: 2, from: MIN[0].key, to: MIN[0].key });
    assert.deepEqual(m.peakWindow(MIN, 2), { count: 4, from: MIN[0].key, to: MIN[1].key });
    assert.deepEqual(m.peakWindow(MIN, 3), { count: 5, from: MIN[0].key, to: MIN[2].key });
    assert.deepEqual(m.peakWindow(MIN, 5), { count: 7, from: MIN[0].key, to: MIN[4].key });
    assert.deepEqual(m.peakWindow(MIN, 50), { count: 7, from: MIN[0].key, to: MIN[4].key });
    const B = [bucket(1, {}, 'a'), bucket(1, {}, 'b'), bucket(5, {}, 'c'), bucket(0, {}, 'd'), bucket(1, {}, 'e'), bucket(5, {}, 'f')];
    assert.deepEqual(m.peakWindow(B, 2), { count: 6, from: 'b', to: 'c' });
    assert.deepEqual(m.peakWindow(B, 3), { count: 7, from: 'a', to: 'c' });
    assert.deepEqual(m.peakWindow([], 2), null);
  }],
  ['results: keys in order, arguments not changed', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(MIN);
    m.fillGaps(MIN, 'minute');
    m.movingSum(MIN, 2);
    m.peakWindow(MIN, 2);
    m.busiest(MIN);
    assert.equal(JSON.stringify(MIN), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.perBucket(E, 'day')[0]) && sorted(m.movingSum(MIN, 2)[0]) && sorted(m.peakWindow(MIN, 2)) && sorted(m.fillGaps(MIN, 'minute')[1]));
  }],`,
  dyn: `  assertSorted(m.perBucket(E, 'minute'), 'buckets');
  assertSorted(m.fillGaps(m.perBucket(E, 'minute'), 'minute'), 'filled');
  assertSorted(m.movingSum(m.perBucket(E, 'minute'), 2, 'n'), 'sums');
  assertSorted(m.peakWindow(m.perBucket(E, 'minute'), 2), 'window');`,
  mutWorks: ['(b.count === best.count && compareStr(b.key, best.key) < 0)', '(b.count === best.count && compareStr(b.key, best.key) > 0)'],
  mutRules: { file: 'src/agg/per-bucket.js', from: 'counts: sumCounts(groups.get(key)), key }', op: 'edit', to: 'counts: Object.fromEntries(Object.entries(sumCounts(groups.get(key))).reverse()), key }' },
};

const B = {
  id: 'B3', summary: 'rankings of events and kinds', file: 'top',
  prompt: `Step B3. Rankings.

Create \`src/agg/top.js\` for events (as \`parseLog\` returns them). A count \`name\` must be a non-empty string (\`TypeError\`
otherwise); an argument that should be a list and is not is a \`TypeError\`; \`limit\` is an integer of at least 1 (default 10),
anything else a \`RangeError\`; \`width\` likewise an integer of at least 1. None of the functions changes its arguments.

Events are ranked by the value of their count \`name\` (0 when they have none), highest first, then by \`t\` (earlier first),
then by \`id\` (plain string comparison); only events with a value above 0 are ranked, and ranks are 1, 2, 3, ... without ties.

It exports:

1. \`topBy(events, name, { limit })\`: the first \`limit\` ranked events as \`{ id, rank, value }\`. The options object may be left out.
2. \`topKinds(events, { limit })\`: the first \`limit\` kinds as \`{ count, kind }\`, the number of events of each kind, highest
   first, then by kind name (plain string comparison).
3. \`shares(events, name)\`: an object from each kind to its share of the total of \`name\` over all events (the kind's sum over
   the total, rounded to 3 decimal places with \`round\` of \`src/util.js\`), keys in alphabetical order, only kinds whose sum is
   above 0; \`{}\` when the total is 0.
4. \`rankOf(events, name, id)\`: the rank of the event with that \`id\` as above, or \`null\` when there is no such event or it has
   no rank (the first event with that \`id\` counts if there are several).
5. \`histogram(events, name, width)\`: \`[{ count, from, to }]\`, one entry for each range \`[from, to)\` of \`width\` values (\`from\` a
   multiple of \`width\`, \`to\` = \`from + width\`) that holds at least one event's value (0 when the event has no such count,
   such events included), sorted by \`from\`, \`count\` the number of events in the range.

Add tests for it.
`,
  code: `import { compareStr, round } from '../util.js';

function events_(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

function name_(v) {
  if (typeof v !== 'string' || v === '') throw new TypeError('name must be a non-empty string');
  return v;
}

function posInt(v, what) {
  if (!Number.isInteger(v) || v < 1) throw new RangeError(\`\${what} must be an integer of at least 1\`);
  return v;
}

function ranked(events, name) {
  const list = events_(events)
    .map((e) => ({ id: e.id, t: e.t, value: e.counts[name] ?? 0 }))
    .filter((e) => e.value > 0)
    .sort((a, b) => b.value - a.value || a.t - b.t || compareStr(a.id, b.id));
  return list.map((e, i) => ({ id: e.id, rank: i + 1, value: e.value }));
}

export function topBy(events, name, { limit = 10 } = {}) {
  name_(name);
  posInt(limit, 'limit');
  return ranked(events, name).slice(0, limit);
}

export function topKinds(events, { limit = 10 } = {}) {
  posInt(limit, 'limit');
  const counts = new Map();
  for (const e of events_(events)) counts.set(e.kind, (counts.get(e.kind) ?? 0) + 1);
  return [...counts]
    .map(([kind, count]) => ({ count, kind }))
    .sort((a, b) => b.count - a.count || compareStr(a.kind, b.kind))
    .slice(0, limit);
}

export function shares(events, name) {
  name_(name);
  const sums = new Map();
  let total = 0;
  for (const e of events_(events)) {
    const v = e.counts[name] ?? 0;
    sums.set(e.kind, (sums.get(e.kind) ?? 0) + v);
    total += v;
  }
  if (total === 0) return {};
  const out = {};
  for (const kind of [...sums.keys()].sort(compareStr)) if (sums.get(kind) > 0) out[kind] = round(sums.get(kind) / total, 3);
  return out;
}

export function rankOf(events, name, id) {
  name_(name);
  const hit = ranked(events, name).find((r) => r.id === id);
  return hit ? hit.rank : null;
}

export function histogram(events, name, width) {
  name_(name);
  posInt(width, 'width');
  const bins = new Map();
  for (const e of events_(events)) {
    const from = Math.floor((e.counts[name] ?? 0) / width) * width;
    bins.set(from, (bins.get(from) ?? 0) + 1);
  }
  return [...bins.keys()].sort((a, b) => a - b).map((from) => ({ count: bins.get(from), from, to: from + width }));
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { histogram, rankOf, shares, topBy, topKinds } from '../src/agg/top.js';

const ev = (id, time, kind, counts = {}) => ({ counts, id, kind, line: 1, t: Date.parse(time), time });
const E = [ev('a', '2026-03-01T10:00:00Z', 'x', { n: 5 }), ev('b', '2026-03-01T10:00:01Z', 'y', { n: 9 }), ev('c', '2026-03-01T10:00:02Z', 'x')];

test('rankings', () => {
  assert.deepEqual(topBy(E, 'n'), [{ id: 'b', rank: 1, value: 9 }, { id: 'a', rank: 2, value: 5 }]);
  assert.deepEqual(topKinds(E, { limit: 1 }), [{ count: 2, kind: 'x' }]);
  assert.equal(rankOf(E, 'n', 'a'), 2);
});

test('shares and histogram', () => {
  assert.deepEqual(shares(E, 'n'), { x: 0.357, y: 0.643 });
  assert.deepEqual(histogram(E, 'n', 5).map((h) => h.from), [0, 5]);
  assert.throws(() => topBy(E, 'n', { limit: 0 }), RangeError);
});
`,
  data: `const E = [
  ev('e1', '2026-03-01T10:00:00Z', 'deploy', { failed: 1, files: 12 }, 1),
  ev('e2', '2026-03-01T10:00:30Z', 'build', { cached: 5, targets: 8 }, 2),
  ev('e3', '2026-03-01T10:01:10Z', 'request', { calls: 40, errors: 2 }, 3),
  ev('e4', '2026-03-01T10:02:00Z', 'deploy', { files: 12 }, 4),
  ev('e5', '2026-03-01T10:02:00Z', 'build', { files: 12, targets: 3 }, 5),
  ev('e6', '2026-03-01T10:04:00Z', 'request', { calls: 1, files: 2 }, 6),
  ev('e0', '2026-03-01T10:00:00Z', 'deploy', { files: 12 }, 7),
];`,
  cases: `  ['topBy: order, ties, only above zero', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topBy(E, 'files'), [{ id: 'e0', rank: 1, value: 12 }, { id: 'e1', rank: 2, value: 12 }, { id: 'e4', rank: 3, value: 12 }, { id: 'e5', rank: 4, value: 12 }, { id: 'e6', rank: 5, value: 2 }]);
    assert.deepEqual(m.topBy(E, 'calls'), [{ id: 'e3', rank: 1, value: 40 }, { id: 'e6', rank: 2, value: 1 }]);
    assert.deepEqual(m.topBy(E, 'nothing'), []);
    assert.deepEqual(m.topBy([], 'files'), []);
  }],
  ['topBy: limit', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topBy(E, 'files', { limit: 2 }).map((r) => r.id), ['e0', 'e1']);
    assert.equal(m.topBy(E, 'files', { limit: 100 }).length, 5);
    assert.equal(m.topBy(E, 'files', {}).length, 5);
    assert.equal(m.topBy(E, 'files', { limit: undefined }).length, 5);
    const many = Array.from({ length: 15 }, (_, i) => ev(\`z\${String(i).padStart(2, '0')}\`, '2026-03-01T10:00:00Z', 'k', { n: 1 }));
    assert.equal(m.topBy(many, 'n').length, 10);
    assert.equal(m.topBy(many, 'n').at(-1).rank, 10);
    for (const l of [0, -1, 1.5, '3', null, NaN]) assert.throws(() => m.topBy(E, 'files', { limit: l }), RangeError, String(l));
  }],
  ['topBy and the others: argument errors', async (ctx) => {
    const m = await ctx.imp(M);
    for (const n of ['', 5, undefined, null]) {
      assert.throws(() => m.topBy(E, n), TypeError);
      assert.throws(() => m.shares(E, n), TypeError);
      assert.throws(() => m.rankOf(E, n, 'e1'), TypeError);
      assert.throws(() => m.histogram(E, n, 5), TypeError);
    }
    for (const bad of [null, undefined, 'x', {}]) {
      assert.throws(() => m.topBy(bad, 'files'), TypeError);
      assert.throws(() => m.topKinds(bad), TypeError);
      assert.throws(() => m.shares(bad, 'files'), TypeError);
      assert.throws(() => m.rankOf(bad, 'files', 'a'), TypeError);
      assert.throws(() => m.histogram(bad, 'files', 5), TypeError);
    }
  }],
  ['topKinds', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.topKinds(E), [{ count: 3, kind: 'deploy' }, { count: 2, kind: 'build' }, { count: 2, kind: 'request' }]);
    assert.deepEqual(m.topKinds(E, { limit: 2 }), [{ count: 3, kind: 'deploy' }, { count: 2, kind: 'build' }]);
    assert.deepEqual(m.topKinds([]), []);
    assert.deepEqual(m.topKinds([ev('a', '2026-03-01T10:00:00Z', 'b'), ev('b', '2026-03-01T10:00:00Z', 'B'), ev('c', '2026-03-01T10:00:00Z', 'a')]).map((k) => k.kind), ['B', 'a', 'b']);
    for (const l of [0, 1.5, 'x']) assert.throws(() => m.topKinds(E, { limit: l }), RangeError);
  }],
  ['shares', async (ctx) => {
    const m = await ctx.imp(M);
    const s = m.shares(E, 'files');
    assert.deepEqual(s, { build: 0.24, deploy: 0.72, request: 0.04 });
    assert.deepEqual(Object.keys(s), ['build', 'deploy', 'request']);
    assert.deepEqual(m.shares(E, 'calls'), { request: 1 });
    assert.deepEqual(m.shares(E, 'nothing'), {});
    assert.deepEqual(m.shares([], 'files'), {});
    assert.deepEqual(m.shares(E, 'failed'), { deploy: 1 });
    assert.deepEqual(m.shares([ev('a', '2026-03-01T10:00:00Z', 'x', { n: 1 }), ev('b', '2026-03-01T10:00:00Z', 'y', { n: 2 }), ev('c', '2026-03-01T10:00:00Z', 'z', {})], 'n'), { x: 0.333, y: 0.667 });
  }],
  ['rankOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.rankOf(E, 'files', 'e0'), 1);
    assert.equal(m.rankOf(E, 'files', 'e5'), 4);
    assert.equal(m.rankOf(E, 'files', 'e6'), 5);
    assert.equal(m.rankOf(E, 'files', 'e2'), null);
    assert.equal(m.rankOf(E, 'files', 'zzz'), null);
    assert.equal(m.rankOf([], 'files', 'e1'), null);
    assert.equal(m.rankOf(E, 'calls', 'e3'), 1);
    const dup = [ev('d', '2026-03-01T10:00:00Z', 'k', { n: 1 }), ev('d', '2026-03-01T10:00:01Z', 'k', { n: 9 })];
    assert.equal(m.rankOf(dup, 'n', 'd'), 1);
  }],
  ['histogram', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.histogram(E, 'files', 5), [{ count: 3, from: 0, to: 5 }, { count: 4, from: 10, to: 15 }]);
    assert.deepEqual(m.histogram(E, 'files', 12), [{ count: 3, from: 0, to: 12 }, { count: 4, from: 12, to: 24 }]);
    assert.deepEqual(m.histogram(E, 'calls', 10), [{ count: 6, from: 0, to: 10 }, { count: 1, from: 40, to: 50 }]);
    assert.deepEqual(m.histogram(E, 'files', 1).map((h) => h.from), [0, 2, 12]);
    assert.deepEqual(m.histogram([], 'files', 5), []);
    for (const w of [0, -2, 1.5, '5', undefined]) assert.throws(() => m.histogram(E, 'files', w), RangeError, String(w));
  }],
  ['arguments not changed, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(E);
    m.topBy(E, 'files');
    m.shares(E, 'files');
    m.histogram(E, 'files', 5);
    assert.equal(JSON.stringify(E), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.topBy(E, 'files')[0]) && sorted(m.topKinds(E)[0]) && sorted(m.histogram(E, 'files', 5)[0]));
  }],
  ['ties and the order of equal values', async (ctx) => {
    const m = await ctx.imp(M);
    const L = [ev('b', '2026-03-01T10:00:05Z', 'k', { n: 3 }), ev('a', '2026-03-01T10:00:05Z', 'k', { n: 3 }), ev('c', '2026-03-01T10:00:01Z', 'k', { n: 3 }), ev('A', '2026-03-01T10:00:09Z', 'k', { n: 3 })];
    assert.deepEqual(m.topBy(L, 'n').map((r) => r.id), ['c', 'a', 'b', 'A']);
    assert.equal(m.rankOf(L, 'n', 'b'), 3);
  }],`,
  dyn: `  assertSorted(m.topBy(E, 'files'), 'top');
  assertSorted(m.topKinds(E), 'kinds');
  assertSorted(m.shares(E, 'files'), 'shares');
  assertSorted(m.histogram(E, 'files', 5), 'histogram');`,
  mutWorks: ['a.t - b.t || compareStr(a.id, b.id)', 'compareStr(a.id, b.id) || a.t - b.t'],
  mutRules: NOTRANS,
};

const C = {
  id: 'C3', summary: 'rates of a count', file: 'rate',
  prompt: `Step C3. Rates of a count.

Create \`src/agg/rate.js\` for events (as \`parseLog\` returns them). A count \`name\` must be a non-empty string (\`TypeError\`
otherwise); an argument that should be a list and is not is a \`TypeError\`; a \`unit\` is \`'minute'\`, \`'hour'\` or \`'day'\` (UTC
periods, with \`floorTo\` and \`formatTime\` of \`src/time.js\`; any other unit is a \`RangeError\`, also when there are no events). An
event without the count \`name\` has the value 0. None of the functions changes its arguments.

It exports:

1. \`rateOf(events, name)\`: \`{ rate, spanMs, total }\`: \`total\` the sum of the count over all events, \`spanMs\` the time from the
   earliest event to the latest in milliseconds (0 for no events or one), \`rate\` = \`total\` per second over that span,
   \`total / (spanMs / 1000)\` rounded to 3 decimal places with \`round\` of \`src/util.js\`; 0 when \`spanMs\` is 0.
2. \`ratesBy(events, name, unit)\`: \`[{ key, rate, total }]\`, one entry for each period that has events, sorted by \`key\` (the
   period's start as \`formatTime\` writes it), \`total\` the sum over the period, \`rate\` = \`total\` divided by the seconds the
   period lasts (60, 3600, 86400) rounded to 4 decimal places.
3. \`peakRate(events, name, unit)\`: the entry of \`ratesBy\` with the highest \`rate\` (on a tie the earlier one), or \`null\` for no
   events.
4. \`trend(events, name, unit)\`: for each entry of \`ratesBy\` after the first, \`{ change, key }\` with \`change\` \`'up'\`, \`'down'\`
   or \`'same'\` by comparing its \`rate\` with that of the entry before it in that list (periods without events are not
   entries). Fewer than two entries give \`[]\`.
5. \`ewma(events, name, unit, alpha)\`: the exponentially weighted moving average of the period rates: for each period in the
   order of \`ratesBy\`, \`{ key, value }\` where the first \`value\` is the period's rate and each later one is
   \`alpha * rate + (1 - alpha) * previous value\`; compute with the unrounded rates (total / seconds) and round only the
   \`value\` shown, to 4 decimal places. \`alpha\` must be a number above 0 and at most 1: a \`RangeError\` for another number, a
   \`TypeError\` when it is not a number.

Add tests for it.
`,
  code: `import { floorTo, formatTime } from '../time.js';
import { compareStr, round, sortedObject } from '../util.js';

const SECONDS = { day: 86400, hour: 3600, minute: 60 };

function events_(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

function name_(v) {
  if (typeof v !== 'string' || v === '') throw new TypeError('name must be a non-empty string');
  return v;
}

function seconds(unit) {
  if (!Object.hasOwn(SECONDS, unit)) throw new RangeError(\`unknown unit \${unit}\`);
  return SECONDS[unit];
}

export function rateOf(events, name) {
  name_(name);
  let total = 0;
  let min = Infinity;
  let max = -Infinity;
  for (const e of events_(events)) {
    total += e.counts[name] ?? 0;
    min = Math.min(min, e.t);
    max = Math.max(max, e.t);
  }
  const spanMs = events.length === 0 ? 0 : max - min;
  return sortedObject({ rate: spanMs === 0 ? 0 : round(total / (spanMs / 1000), 3), spanMs, total });
}

function raw(events, name, unit) {
  name_(name);
  const secs = seconds(unit);
  const totals = new Map();
  for (const e of events_(events)) {
    const key = formatTime(floorTo(e.t, unit));
    totals.set(key, (totals.get(key) ?? 0) + (e.counts[name] ?? 0));
  }
  return [...totals.keys()].sort(compareStr).map((key) => ({ key, rate: totals.get(key) / secs, total: totals.get(key) }));
}

export function ratesBy(events, name, unit) {
  return raw(events, name, unit).map((r) => ({ key: r.key, rate: round(r.rate, 4), total: r.total }));
}

export function peakRate(events, name, unit) {
  let best = null;
  for (const r of ratesBy(events, name, unit)) if (best === null || r.rate > best.rate) best = r;
  return best;
}

export function trend(events, name, unit) {
  const rates = ratesBy(events, name, unit);
  return rates.slice(1).map((r, i) => ({ change: r.rate > rates[i].rate ? 'up' : r.rate < rates[i].rate ? 'down' : 'same', key: r.key }));
}

export function ewma(events, name, unit, alpha) {
  if (typeof alpha !== 'number') throw new TypeError('alpha must be a number');
  if (!(alpha > 0 && alpha <= 1)) throw new RangeError('alpha must be above 0 and at most 1');
  let value = null;
  return raw(events, name, unit).map((r) => {
    value = value === null ? r.rate : alpha * r.rate + (1 - alpha) * value;
    return { key: r.key, value: round(value, 4) };
  });
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { ewma, peakRate, rateOf, ratesBy, trend } from '../src/agg/rate.js';

const ev = (id, time, counts = {}) => ({ counts, id, kind: 'k', line: 1, t: Date.parse(time), time });
const E = [ev('a', '2026-03-01T10:00:00Z', { n: 60 }), ev('b', '2026-03-01T10:00:30Z', { n: 60 }), ev('c', '2026-03-01T10:01:00Z', { n: 30 })];

test('rates', () => {
  assert.deepEqual(rateOf(E, 'n'), { rate: 2.5, spanMs: 60000, total: 150 });
  assert.deepEqual(ratesBy(E, 'n', 'minute').map((r) => r.rate), [2, 0.5]);
  assert.equal(peakRate(E, 'n', 'minute').key, '2026-03-01T10:00:00Z');
  assert.deepEqual(trend(E, 'n', 'minute'), [{ change: 'down', key: '2026-03-01T10:01:00Z' }]);
});

test('moving average', () => {
  assert.deepEqual(ewma(E, 'n', 'minute', 0.5).map((x) => x.value), [2, 1.25]);
  assert.throws(() => ewma(E, 'n', 'minute', 0), RangeError);
});
`,
  data: `const E = [
  ev('a', '2026-03-01T10:00:00Z', { n: 60 }, 1),
  ev('b', '2026-03-01T10:00:30Z', { n: 60 }, 2),
  ev('c', '2026-03-01T10:01:00Z', { n: 30 }, 3),
  ev('d', '2026-03-01T10:02:30Z', { n: 60, other: 5 }, 4),
];
const K = (s) => \`2026-03-01T\${s}Z\`;`,
  cases: `  ['rateOf', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.rateOf(E, 'n'), { rate: 1.4, spanMs: 150000, total: 210 });
    assert.deepEqual(m.rateOf(E, 'other'), { rate: 0.033, spanMs: 150000, total: 5 });
    assert.deepEqual(m.rateOf(E, 'nothing'), { rate: 0, spanMs: 150000, total: 0 });
    assert.deepEqual(m.rateOf([E[0]], 'n'), { rate: 0, spanMs: 0, total: 60 });
    assert.deepEqual(m.rateOf([], 'n'), { rate: 0, spanMs: 0, total: 0 });
    assert.deepEqual(m.rateOf([E[3], E[0]], 'n'), { rate: 0.8, spanMs: 150000, total: 120 });
    assert.deepEqual(m.rateOf([E[0], E[0]], 'n'), { rate: 0, spanMs: 0, total: 120 });
  }],
  ['rateOf: errors and key order', async (ctx) => {
    const m = await ctx.imp(M);
    for (const n of ['', 5, undefined]) assert.throws(() => m.rateOf(E, n), TypeError);
    for (const bad of [null, 'x', undefined, {}]) assert.throws(() => m.rateOf(bad, 'n'), TypeError);
  }],
  ['ratesBy minute', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ratesBy(E, 'n', 'minute'), [{ key: K('10:00:00'), rate: 2, total: 120 }, { key: K('10:01:00'), rate: 0.5, total: 30 }, { key: K('10:02:00'), rate: 1, total: 60 }]);
    assert.deepEqual(m.ratesBy(E, 'other', 'minute'), [{ key: K('10:00:00'), rate: 0, total: 0 }, { key: K('10:01:00'), rate: 0, total: 0 }, { key: K('10:02:00'), rate: 0.0833, total: 5 }]);
  }],
  ['ratesBy hour and day, empty, errors', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ratesBy(E, 'n', 'hour'), [{ key: K('10:00:00'), rate: 0.0583, total: 210 }]);
    assert.deepEqual(m.ratesBy(E, 'n', 'day'), [{ key: '2026-03-01T00:00:00Z', rate: 0.0024, total: 210 }]);
    assert.deepEqual(m.ratesBy([], 'n', 'hour'), []);
    for (const u of ['week', '', undefined, 'toString']) assert.throws(() => m.ratesBy(E, 'n', u), RangeError, String(u));
    assert.throws(() => m.ratesBy([], 'n', 'week'), RangeError);
    assert.throws(() => m.ratesBy(E, '', 'hour'), TypeError);
  }],
  ['peakRate', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.peakRate(E, 'n', 'minute'), { key: K('10:00:00'), rate: 2, total: 120 });
    assert.deepEqual(m.peakRate(E.slice(2), 'n', 'minute'), { key: K('10:02:00'), rate: 1, total: 60 });
    assert.equal(m.peakRate([], 'n', 'minute'), null);
    const tie = [ev('x', '2026-03-01T10:05:00Z', { n: 60 }), ev('y', '2026-03-01T10:03:00Z', { n: 60 })];
    assert.equal(m.peakRate(tie, 'n', 'minute').key, K('10:03:00'));
    assert.equal(m.peakRate(E, 'nothing', 'minute').key, K('10:00:00'));
    assert.throws(() => m.peakRate(E, 'n', 'week'), RangeError);
  }],
  ['trend', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.trend(E, 'n', 'minute'), [{ change: 'down', key: K('10:01:00') }, { change: 'up', key: K('10:02:00') }]);
    assert.deepEqual(m.trend(E, 'nothing', 'minute'), [{ change: 'same', key: K('10:01:00') }, { change: 'same', key: K('10:02:00') }]);
    assert.deepEqual(m.trend(E.slice(0, 1), 'n', 'minute'), []);
    assert.deepEqual(m.trend([], 'n', 'minute'), []);
    const gap = [ev('x', '2026-03-01T10:00:00Z', { n: 60 }), ev('y', '2026-03-01T10:09:00Z', { n: 60 })];
    assert.deepEqual(m.trend(gap, 'n', 'minute'), [{ change: 'same', key: K('10:09:00') }]);
    assert.throws(() => m.trend(E, 'n', 'week'), RangeError);
  }],
  ['ewma', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 0.5), [{ key: K('10:00:00'), value: 2 }, { key: K('10:01:00'), value: 1.25 }, { key: K('10:02:00'), value: 1.125 }]);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 1).map((x) => x.value), [2, 0.5, 1]);
    assert.deepEqual(m.ewma(E, 'n', 'minute', 0.25).map((x) => x.value), [2, 1.625, 1.4688]);
    assert.deepEqual(m.ewma([], 'n', 'minute', 0.5), []);
    assert.deepEqual(m.ewma(E, 'n', 'hour', 0.5), [{ key: K('10:00:00'), value: 0.0583 }]);
  }],
  ['ewma uses the unrounded rates; bad alpha', async (ctx) => {
    const m = await ctx.imp(M);
    const L = [ev('a', '2026-03-01T10:00:00Z', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', { n: 1 })];
    assert.deepEqual(m.ewma(L, 'n', 'minute', 0.5).map((x) => x.value), [0.0167, 0.0167]);
    const L2 = [ev('a', '2026-03-01T10:00:00Z', { n: 1 }), ev('b', '2026-03-01T10:01:00Z', { n: 4 }), ev('c', '2026-03-01T10:02:00Z', { n: 1 })];
    assert.deepEqual(m.ewma(L2, 'n', 'minute', 0.5).map((x) => x.value), [0.0167, 0.0417, 0.0292]);
    for (const a of [0, -0.5, 1.5, NaN, Infinity]) assert.throws(() => m.ewma(E, 'n', 'minute', a), RangeError, String(a));
    for (const a of ['0.5', undefined, null]) assert.throws(() => m.ewma(E, 'n', 'minute', a), TypeError, String(a));
  }],
  ['arguments not changed, keys in order', async (ctx) => {
    const m = await ctx.imp(M);
    const copy = JSON.stringify(E);
    m.ratesBy(E, 'n', 'minute');
    m.trend(E, 'n', 'minute');
    m.ewma(E, 'n', 'minute', 0.5);
    assert.equal(JSON.stringify(E), copy);
    const sorted = (o) => JSON.stringify(Object.keys(o)) === JSON.stringify([...Object.keys(o)].sort());
    assert.ok(sorted(m.ratesBy(E, 'n', 'minute')[0]) && sorted(m.trend(E, 'n', 'minute')[0]) && sorted(m.ewma(E, 'n', 'minute', 0.5)[0]));
  }],`,
  dyn: `  assertSorted(m.rateOf(E, 'n'), 'rate');
  assertSorted(m.ratesBy(E, 'n', 'minute'), 'rates');
  assertSorted(m.trend(E, 'n', 'minute'), 'trend');
  assertSorted(m.ewma(E, 'n', 'minute', 0.5), 'ewma');`,
  mutWorks: ['round(total / (spanMs / 1000), 3)', 'round(total / (spanMs / 1000), 2)'],
  mutRules: { file: 'src/agg/rate.js', from: 'return sortedObject({ rate: spanMs === 0 ? 0 : round(total / (spanMs / 1000), 3), spanMs, total });', op: 'edit', to: 'return { total, spanMs, rate: spanMs === 0 ? 0 : round(total / (spanMs / 1000), 3) };' },
};

const ALL = { A, B, C };
export function build(k) {
  const P = { ...ALL[k] };
  if (k !== 'B') {
    P.data = "const mk = (id, time, counts = {}, ln = 1) => ev(id, time, 'k', counts, ln);" + String.fromCharCode(10) + P.data.replace(/\bev\(/g, 'mk(');
    P.cases = P.cases.replace(/\bev\(/g, 'mk(');
  }
  const works = `import assert from 'node:assert/strict';
import { runCases, ev } from '../lib/h.mjs';

const M = 'src/agg/${P.file}.js';
${P.data}
await runCases('${P.id}.works', [
${P.cases}
]);
`;
  const dyn = `async (ctx) => {
  const m = await ctx.imp('src/agg/${P.file}.js');
  ${P.data.replace(/\\`/g, '`').replace(/\n/g, '\n  ')}
${P.dyn}
}`;
  return [{ id: P.id, summary: P.summary, prompt: P.prompt, files: { [`src/agg/${P.file}.js`]: P.code, [`test/${P.file}.test.js`]: P.test }, works, dyn, mutants: { works: { file: `src/agg/${P.file}.js`, from: P.mutWorks[0], op: 'edit', to: P.mutWorks[1] }, rules: P.mutRules } }];
}
