// Slot 5 of each set: validators (A5 duplicate ids, B5 time order, C5 unknown kinds).
const EVHELP = `const ev = (id, time, kind, counts = {}, line = 1) => ({ counts, id, kind, line, t: Date.parse(time), time });`;

const A = {
  id: 'A5', summary: 'check for duplicate ids', file: 'duplicates', name: 'duplicates',
  prompt: `Step A5. Duplicate ids.

Create \`src/validate/duplicates.js\` for lists of events (as \`parseLog\` returns them; an argument that is not a list is a
\`TypeError\`; none of the functions changes its arguments). It exports:

1. \`checkDuplicates(events)\`: the validator. For every event whose \`id\` already belongs to an earlier event of the list it gives
   a problem \`{ code: 'duplicate-id', id, line }\` (the event's own line). Problems come out sorted by \`line\`.
2. \`duplicateGroups(events)\`: \`[{ count, id, lines }]\` for every id that has two or more events, \`count\` the number of events,
   \`lines\` their line numbers in ascending order; sorted by \`id\` (plain string comparison).
3. \`uniqueEvents(events)\`: the first event of each id, in the order of the list.
4. \`dedupe(events, keep)\`: the events with one event for each id, in the order of the list: the first one of each id when
   \`keep\` is \`'first'\` (the default), the last one of each id when it is \`'last'\`; any other \`keep\` is a \`RangeError\`.
5. \`isUnique(events)\`: \`true\` when no id occurs twice.

Add the validator to the registry in \`src/validate/index.js\` under the name \`duplicates\`, so that \`check <file> --validators
duplicates\` prints its problems.

Add tests for it.
`,
  code: `import { compareStr } from '../util.js';

function list(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

export function checkDuplicates(events) {
  const seen = new Set();
  const problems = [];
  for (const e of list(events)) {
    if (seen.has(e.id)) problems.push({ code: 'duplicate-id', id: e.id, line: e.line });
    seen.add(e.id);
  }
  return problems.sort((a, b) => a.line - b.line);
}

export function duplicateGroups(events) {
  const groups = new Map();
  for (const e of list(events)) {
    if (!groups.has(e.id)) groups.set(e.id, []);
    groups.get(e.id).push(e.line);
  }
  return [...groups]
    .filter(([, lines]) => lines.length > 1)
    .map(([id, lines]) => ({ count: lines.length, id, lines: [...lines].sort((a, b) => a - b) }))
    .sort((a, b) => compareStr(a.id, b.id));
}

export function uniqueEvents(events) {
  const seen = new Set();
  return list(events).filter((e) => (seen.has(e.id) ? false : (seen.add(e.id), true)));
}

export function dedupe(events, keep = 'first') {
  if (keep !== 'first' && keep !== 'last') throw new RangeError('keep must be first or last');
  if (keep === 'first') return uniqueEvents(events);
  const last = new Map();
  list(events).forEach((e, i) => last.set(e.id, i));
  return events.filter((e, i) => last.get(e.id) === i);
}

export function isUnique(events) {
  return uniqueEvents(events).length === events.length;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { checkDuplicates, dedupe, duplicateGroups, isUnique, uniqueEvents } from '../src/validate/duplicates.js';

const ev = (id, line) => ({ counts: {}, id, kind: 'k', line, t: 0, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 1), ev('b', 2), ev('a', 3)];

test('duplicates are found', () => {
  assert.deepEqual(checkDuplicates(E), [{ code: 'duplicate-id', id: 'a', line: 3 }]);
  assert.deepEqual(duplicateGroups(E), [{ count: 2, id: 'a', lines: [1, 3] }]);
  assert.equal(isUnique(E), false);
});

test('unique and dedupe', () => {
  assert.deepEqual(uniqueEvents(E).map((e) => e.line), [1, 2]);
  assert.deepEqual(dedupe(E, 'last').map((e) => e.line), [2, 3]);
  assert.throws(() => dedupe(E, 'x'), RangeError);
});
`,
  data: `const E = [ev('a', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('b', '2026-03-01T10:00:01Z', 'k', {}, 2), ev('a', '2026-03-01T10:00:02Z', 'k', {}, 3), ev('c', '2026-03-01T10:00:03Z', 'k', {}, 5), ev('a', '2026-03-01T10:00:04Z', 'k', {}, 6), ev('b', '2026-03-01T10:00:05Z', 'k', {}, 7)];
const lines = (l) => l.map((e) => e.line).join(',');`,
  cases: `  ['checkDuplicates', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkDuplicates(E), [{ code: 'duplicate-id', id: 'a', line: 3 }, { code: 'duplicate-id', id: 'a', line: 6 }, { code: 'duplicate-id', id: 'b', line: 7 }]);
    assert.deepEqual(m.checkDuplicates([]), []);
    assert.deepEqual(m.checkDuplicates(E.slice(0, 2)), []);
    assert.deepEqual(m.checkDuplicates([E[0], E[0]]).map((p) => p.line), [1]);
    assert.deepEqual(m.checkDuplicates([E[2], E[0]]).map((p) => p.line), [1]);
  }],
  ['checkDuplicates: problems sorted by line, same-id ids differ by case', async (ctx) => {
    const m = await ctx.imp(M);
    const odd = [E[5], E[3], E[1], E[0], E[4], E[2]];
    assert.deepEqual(m.checkDuplicates(odd).map((p) => p.line), [2, 3, 6]);
    assert.deepEqual(m.checkDuplicates([ev('A', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('a', '2026-03-01T10:00:00Z', 'k', {}, 2)]), []);
  }],
  ['duplicateGroups', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.duplicateGroups(E), [{ count: 3, id: 'a', lines: [1, 3, 6] }, { count: 2, id: 'b', lines: [2, 7] }]);
    assert.deepEqual(m.duplicateGroups([E[1], E[3]]), []);
    assert.deepEqual(m.duplicateGroups([]), []);
    assert.deepEqual(m.duplicateGroups([E[5], E[4], E[2], E[1], E[0]]), [{ count: 3, id: 'a', lines: [1, 3, 6] }, { count: 2, id: 'b', lines: [2, 7] }]);
    const zs = [ev('z', '2026-03-01T10:00:00Z', 'k', {}, 1), ev('Z', '2026-03-01T10:00:00Z', 'k', {}, 2), ev('Z', '2026-03-01T10:00:00Z', 'k', {}, 3), ev('z', '2026-03-01T10:00:00Z', 'k', {}, 4)];
    assert.deepEqual(m.duplicateGroups(zs).map((g) => g.id), ['Z', 'z']);
  }],
  ['uniqueEvents and isUnique', async (ctx) => {
    const m = await ctx.imp(M);
    const u = m.uniqueEvents(E);
    assert.equal(lines(u), '1,2,5');
    assert.ok(u.every((e) => E.includes(e)));
    assert.deepEqual(m.uniqueEvents([]), []);
    assert.equal(m.isUnique(E), false);
    assert.equal(m.isUnique(u), true);
    assert.equal(m.isUnique([]), true);
    assert.notEqual(m.uniqueEvents(u), u);
  }],
  ['dedupe', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(lines(m.dedupe(E)), '1,2,5');
    assert.equal(lines(m.dedupe(E, 'first')), '1,2,5');
    assert.equal(lines(m.dedupe(E, 'last')), '5,6,7');
    assert.equal(lines(m.dedupe(E.slice(0, 3), 'last')), '2,3');
    assert.deepEqual(m.dedupe([], 'last'), []);
    for (const k of ['x', '', null, 'First']) assert.throws(() => m.dedupe(E, k), RangeError, String(k));
    assert.throws(() => m.dedupe([], 'x'), RangeError);
  }],
  ['bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.checkDuplicates(bad), TypeError);
      assert.throws(() => m.duplicateGroups(bad), TypeError);
      assert.throws(() => m.uniqueEvents(bad), TypeError);
      assert.throws(() => m.dedupe(bad), TypeError);
      assert.throws(() => m.isUnique(bad), TypeError);
    }
    const copy = JSON.stringify(E);
    m.checkDuplicates(E);
    m.duplicateGroups(E);
    m.dedupe(E, 'last');
    assert.equal(JSON.stringify(E), copy);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('duplicates'));
    assert.deepEqual(reg.runValidators(E, ['duplicates']), m.checkDuplicates(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\\n'));
    const r = ctx.cli(['check', f, '--validators', 'duplicates']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: duplicate-id a\\nline 5: duplicate-id a\\nline 6: duplicate-id b\\n');
    assert.equal(ctx.cli(['check', f, '--validators', 'duplicates,duplicates']).code, 0);
  }],`,
  dyn: `  assertSorted(m.checkDuplicates(E), 'problems');
  assertSorted(m.duplicateGroups(E), 'groups');
  assertSorted(m.dedupe(E, 'last'), 'events');`,
  regLine: ['import { checkDuplicates } from \'./duplicates.js\';', '  duplicates: checkDuplicates,'],
  mutWorks: ['.sort((a, b) => compareStr(a.id, b.id))', '.slice()'],
  mutRules: { op: 'extra-commit', file: 'README.md', message: 'readme', text: '\nDuplicates are checked.\n' },
};

const B = {
  id: 'B5', summary: 'check time order', file: 'order', name: 'order',
  prompt: `Step B5. Time order.

Create \`src/validate/order.js\` for lists of events (as \`parseLog\` returns them; an argument that is not a list is a \`TypeError\`;
none of the functions changes its arguments). The events are taken in the order of the list; only \`t\` counts. It exports:

1. \`checkOrder(events)\`: the validator. For every event whose \`t\` is less than the \`t\` of the event just before it in the list
   it gives a problem \`{ code: 'out-of-order', id, line }\` (the event's own line); equal times are in order. Problems come out
   sorted by \`line\`.
2. \`sortEvents(events)\`: a new list sorted by \`t\`; events with the same \`t\` stay in the order they had in the list.
3. \`longestRun(events)\`: the length of the longest run of consecutive events whose \`t\` never decreases (0 for no events).
4. \`orderedRuns(events)\`: \`[{ from, to }]\`, one entry for each maximal such run, in list order, \`from\` and \`to\` the \`line\` of its
   first and its last event.
5. \`maxLateness(events)\`: the largest of \`(the greatest t of the events before it) - t\` over the events, in milliseconds; 0 when
   no event is late.
6. \`isOrdered(events)\`: \`true\` when \`checkOrder\` finds no problem.

Add the validator to the registry in \`src/validate/index.js\` under the name \`order\`, so that \`check <file> --validators order\`
prints its problems.

Add tests for it.
`,
  code: `function list(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

export function checkOrder(events) {
  const problems = [];
  list(events).forEach((e, i) => {
    if (i > 0 && e.t < events[i - 1].t) problems.push({ code: 'out-of-order', id: e.id, line: e.line });
  });
  return problems.sort((a, b) => a.line - b.line);
}

export function sortEvents(events) {
  return list(events)
    .map((e, i) => [e, i])
    .sort((a, b) => a[0].t - b[0].t || a[1] - b[1])
    .map(([e]) => e);
}

export function orderedRuns(events) {
  const runs = [];
  list(events).forEach((e, i) => {
    if (i === 0 || e.t < events[i - 1].t) runs.push({ from: e.line, to: e.line });
    else runs[runs.length - 1].to = e.line;
  });
  return runs;
}

export function longestRun(events) {
  let best = 0;
  let run = 0;
  list(events).forEach((e, i) => {
    run = i > 0 && e.t >= events[i - 1].t ? run + 1 : 1;
    best = Math.max(best, run);
  });
  return best;
}

export function maxLateness(events) {
  let latest = -Infinity;
  let worst = 0;
  for (const e of list(events)) {
    worst = Math.max(worst, latest - e.t);
    latest = Math.max(latest, e.t);
  }
  return worst;
}

export function isOrdered(events) {
  return checkOrder(events).length === 0;
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { checkOrder, isOrdered, longestRun, maxLateness, orderedRuns, sortEvents } from '../src/validate/order.js';

const ev = (id, t, line) => ({ counts: {}, id, kind: 'k', line, t, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 5, 1), ev('b', 9, 2), ev('c', 7, 3)];

test('order is checked', () => {
  assert.deepEqual(checkOrder(E), [{ code: 'out-of-order', id: 'c', line: 3 }]);
  assert.equal(isOrdered(E), false);
  assert.equal(maxLateness(E), 2);
});

test('runs and sorting', () => {
  assert.equal(longestRun(E), 2);
  assert.deepEqual(orderedRuns(E), [{ from: 1, to: 2 }, { from: 3, to: 3 }]);
  assert.deepEqual(sortEvents(E).map((e) => e.id), ['a', 'c', 'b']);
});
`,
  data: `const T = (s) => \`2026-03-01T10:00:\${s}Z\`;
const E = [ev('a', T('05'), 'k', {}, 1), ev('b', T('10'), 'k', {}, 2), ev('c', T('07'), 'k', {}, 3), ev('d', T('20'), 'k', {}, 4), ev('e', T('15'), 'k', {}, 5), ev('f', T('16'), 'k', {}, 6), ev('g', T('16'), 'k', {}, 7)];
const ids = (l) => l.map((e) => e.id).join('');`,
  cases: `  ['checkOrder', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkOrder(E), [{ code: 'out-of-order', id: 'c', line: 3 }, { code: 'out-of-order', id: 'e', line: 5 }]);
    assert.deepEqual(m.checkOrder([]), []);
    assert.deepEqual(m.checkOrder(E.slice(0, 2)), []);
    assert.deepEqual(m.checkOrder([E[5], E[6]]), []);
    assert.deepEqual(m.checkOrder([E[6], E[5], E[4]]).map((p) => p.id), ['e']);
  }],
  ['checkOrder: compares with the event just before, sorted by line', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkOrder([E[3], E[4], E[5]]).map((p) => p.id), ['e']);
    assert.deepEqual(m.checkOrder([E[3], E[0], E[1]]).map((p) => p.id), ['a']);
    const L = [ev('x', T('10'), 'k', {}, 9), ev('y', T('09'), 'k', {}, 2), ev('z', T('08'), 'k', {}, 4)];
    assert.deepEqual(m.checkOrder(L).map((p) => p.line), [2, 4]);
  }],
  ['sortEvents', async (ctx) => {
    const m = await ctx.imp(M);
    const s = m.sortEvents(E);
    assert.equal(ids(s), 'acbefgd');
    assert.ok(s.every((e) => E.includes(e)));
    assert.equal(ids(E), 'abcdefg');
    assert.equal(ids(m.sortEvents([E[6], E[5]])), 'gf');
    assert.equal(ids(m.sortEvents([E[5], E[6]])), 'fg');
    assert.deepEqual(m.sortEvents([]), []);
  }],
  ['longestRun', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.longestRun(E), 3);
    assert.equal(m.longestRun([]), 0);
    assert.equal(m.longestRun([E[0]]), 1);
    assert.equal(m.longestRun([E[3], E[4]]), 1);
    assert.equal(m.longestRun([E[5], E[6], E[5]]), 3);
    assert.equal(m.longestRun([E[0], E[1], E[3], E[2]]), 3);
  }],
  ['orderedRuns', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.orderedRuns(E), [{ from: 1, to: 2 }, { from: 3, to: 4 }, { from: 5, to: 7 }]);
    assert.deepEqual(m.orderedRuns([]), []);
    assert.deepEqual(m.orderedRuns([E[4]]), [{ from: 5, to: 5 }]);
    assert.deepEqual(m.orderedRuns([E[1], E[0], E[2]]), [{ from: 2, to: 2 }, { from: 1, to: 3 }]);
    assert.deepEqual(m.orderedRuns([E[5], E[6]]), [{ from: 6, to: 7 }]);
  }],
  ['maxLateness', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.maxLateness(E), 5000);
    assert.equal(m.maxLateness(E.slice(0, 3)), 3000);
    assert.equal(m.maxLateness([E[0], E[1]]), 0);
    assert.equal(m.maxLateness([]), 0);
    assert.equal(m.maxLateness([E[3], E[0], E[4]]), 15000);
    assert.equal(m.maxLateness([E[5], E[6]]), 0);
  }],
  ['isOrdered, bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.isOrdered(E), false);
    assert.equal(m.isOrdered(m.sortEvents(E)), true);
    assert.equal(m.isOrdered([]), true);
    for (const bad of [null, undefined, 'x', {}, 5]) for (const fn of ['checkOrder', 'sortEvents', 'longestRun', 'orderedRuns', 'maxLateness', 'isOrdered']) assert.throws(() => m[fn](bad), TypeError, fn);
    const copy = JSON.stringify(E);
    m.sortEvents(E);
    m.checkOrder(E);
    assert.equal(JSON.stringify(E), copy);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('order'));
    assert.deepEqual(reg.runValidators(E, ['order']), m.checkOrder(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\\n'));
    const r = ctx.cli(['check', f, '--validators', 'order']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: out-of-order c\\nline 5: out-of-order e\\n');
  }],`,
  dyn: `  assertSorted(m.checkOrder(E), 'problems');
  assertSorted(m.orderedRuns(E), 'runs');
  assertSorted(m.sortEvents(E), 'events');`,
  regLine: ['import { checkOrder } from \'./order.js\';', '  order: checkOrder,'],
  mutWorks: ['e.t < events[i - 1].t) problems.push', 'e.t <= events[i - 1].t) problems.push'],
  mutRules: { op: 'changelog-drop' },
};

const C = {
  id: 'C5', summary: 'check for unknown kinds', file: 'kinds', name: 'kinds',
  prompt: `Step C5. Unknown kinds.

Create \`src/validate/kinds.js\` for lists of events (as \`parseLog\` returns them). A list of \`allowed\` kinds is an array of
strings, each a kind name or a kind-name prefix followed by \`*\` (\`deploy*\` allows \`deploy\` and \`deploy.canary\`). An argument that
should be a list and is not, or an \`allowed\` with an element that is not a string, is a \`TypeError\`. None of the functions
changes its arguments. It exports:

1. \`KNOWN_KINDS\`: the array \`['build', 'deploy', 'request']\`.
2. \`checkKinds(events, allowed)\`: for every event whose kind is not allowed a problem \`{ code: 'unknown-kind', id, line }\`
   (the event's own line); sorted by \`line\`. \`allowed\` is left out: \`KNOWN_KINDS\`.
3. \`isKnown(kind, allowed)\`: whether \`kind\` is allowed (\`allowed\` left out: \`KNOWN_KINDS\`).
4. \`unknownKinds(events, allowed)\`: the kinds of the events that are not allowed, each once, in alphabetical order (plain
   string comparison).
5. \`suggest(kind, allowed)\`: for a kind that is not allowed, the allowed name (entries ending in \`*\` are not names and are
   skipped) that is nearest to it by edit distance, counting an insertion, a deletion or a change of one character as 1, when
   that distance is at most 2; on a tie the name that comes first in alphabetical order. \`null\` when \`kind\` is allowed or no
   name is near enough.
6. \`kindReport(events, allowed)\`: \`{ kinds, known, unknown }\`: \`known\` and \`unknown\` the number of events with an allowed and with
   an unknown kind, \`kinds\` an object from each kind of the events (keys in alphabetical order) to \`{ count, known }\`, \`count\`
   the number of events of that kind and \`known\` whether it is allowed.

Add the validator to the registry in \`src/validate/index.js\` under the name \`kinds\` (it checks against \`KNOWN_KINDS\`), so that
\`check <file> --validators kinds\` prints its problems.

Add tests for it.
`,
  code: `import { compareStr } from '../util.js';

export const KNOWN_KINDS = ['build', 'deploy', 'request'];

function list(v, what) {
  if (!Array.isArray(v)) throw new TypeError(\`\${what} must be an array\`);
  return v;
}

function allowedList(allowed) {
  list(allowed, 'allowed');
  if (allowed.some((a) => typeof a !== 'string')) throw new TypeError('allowed must hold strings');
  return allowed;
}

export function isKnown(kind, allowed = KNOWN_KINDS) {
  return allowedList(allowed).some((a) => (a.endsWith('*') ? kind.startsWith(a.slice(0, -1)) : a === kind));
}

export function checkKinds(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  return list(events, 'events')
    .filter((e) => !isKnown(e.kind, allowed))
    .map((e) => ({ code: 'unknown-kind', id: e.id, line: e.line }))
    .sort((a, b) => a.line - b.line);
}

export function unknownKinds(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  return [...new Set(list(events, 'events').map((e) => e.kind).filter((k) => !isKnown(k, allowed)))].sort(compareStr);
}

function distance(a, b) {
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i += 1) {
    const cur = [i];
    for (let j = 1; j <= b.length; j += 1) cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    prev = cur;
  }
  return prev[b.length];
}

export function suggest(kind, allowed = KNOWN_KINDS) {
  if (isKnown(kind, allowed)) return null;
  let best = null;
  let bestD = Infinity;
  for (const name of [...allowed].filter((a) => !a.endsWith('*')).sort(compareStr)) {
    const d = distance(kind, name);
    if (d < bestD) {
      best = name;
      bestD = d;
    }
  }
  return bestD <= 2 ? best : null;
}

export function kindReport(events, allowed = KNOWN_KINDS) {
  allowedList(allowed);
  const kinds = new Map();
  let known = 0;
  let unknown = 0;
  for (const e of list(events, 'events')) {
    const ok = isKnown(e.kind, allowed);
    if (ok) known += 1;
    else unknown += 1;
    if (!kinds.has(e.kind)) kinds.set(e.kind, { count: 0, known: ok });
    kinds.get(e.kind).count += 1;
  }
  return { kinds: Object.fromEntries([...kinds].sort((a, b) => compareStr(a[0], b[0]))), known, unknown };
}
`,
  test: `import assert from 'node:assert/strict';
import test from 'node:test';
import { checkKinds, isKnown, KNOWN_KINDS, kindReport, suggest, unknownKinds } from '../src/validate/kinds.js';

const ev = (id, kind, line) => ({ counts: {}, id, kind, line, t: 0, time: '2026-03-01T10:00:00Z' });
const E = [ev('a', 'build', 1), ev('b', 'bulid', 2)];

test('unknown kinds are found', () => {
  assert.deepEqual(KNOWN_KINDS, ['build', 'deploy', 'request']);
  assert.deepEqual(checkKinds(E), [{ code: 'unknown-kind', id: 'b', line: 2 }]);
  assert.deepEqual(unknownKinds(E), ['bulid']);
  assert.equal(isKnown('deploy.x', ['deploy*']), true);
});

test('suggestions and the report', () => {
  assert.equal(suggest('dploy'), 'deploy');
  assert.equal(suggest('zzz'), null);
  assert.deepEqual(kindReport(E).unknown, 1);
});
`,
  data: `const E = [ev('e1', '2026-03-01T10:00:00Z', 'build', {}, 1), ev('e2', '2026-03-01T10:00:01Z', 'deploy', {}, 2), ev('e3', '2026-03-01T10:00:02Z', 'deploy.canary', {}, 3), ev('e4', '2026-03-01T10:00:03Z', 'bulid', {}, 4), ev('e5', '2026-03-01T10:00:04Z', 'request', {}, 5), ev('e6', '2026-03-01T10:00:05Z', 'Request', {}, 6), ev('e7', '2026-03-01T10:00:06Z', 'zzz', {}, 7)];`,
  cases: `  ['KNOWN_KINDS and isKnown', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.KNOWN_KINDS, ['build', 'deploy', 'request']);
    assert.equal(m.isKnown('build'), true);
    assert.equal(m.isKnown('Build'), false);
    assert.equal(m.isKnown('deploy.canary'), false);
    assert.equal(m.isKnown('deploy.canary', ['deploy*']), true);
    assert.equal(m.isKnown('deploy', ['deploy*']), true);
    assert.equal(m.isKnown('depl', ['deploy*']), false);
    assert.equal(m.isKnown('anything', ['*']), true);
    assert.equal(m.isKnown('x', []), false);
    assert.equal(m.isKnown('a*', ['a*']), true);
  }],
  ['checkKinds with the default list', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkKinds(E), [{ code: 'unknown-kind', id: 'e3', line: 3 }, { code: 'unknown-kind', id: 'e4', line: 4 }, { code: 'unknown-kind', id: 'e6', line: 6 }, { code: 'unknown-kind', id: 'e7', line: 7 }]);
    assert.deepEqual(m.checkKinds([]), []);
    assert.deepEqual(m.checkKinds([E[0], E[1]]), []);
  }],
  ['checkKinds with a list, sorted by line', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.checkKinds(E, ['deploy*', 'build']).map((p) => p.id), ['e4', 'e5', 'e6', 'e7']);
    assert.deepEqual(m.checkKinds(E, ['*']), []);
    assert.deepEqual(m.checkKinds(E, []).length, 7);
    assert.deepEqual(m.checkKinds([E[6], E[3], E[2]]).map((p) => p.line), [3, 4, 7]);
  }],
  ['unknownKinds', async (ctx) => {
    const m = await ctx.imp(M);
    assert.deepEqual(m.unknownKinds(E), ['Request', 'bulid', 'deploy.canary', 'zzz']);
    assert.deepEqual(m.unknownKinds([E[3], E[3], E[3]]), ['bulid']);
    assert.deepEqual(m.unknownKinds(E, ['deploy*']), ['Request', 'build', 'bulid', 'request', 'zzz']);
    assert.deepEqual(m.unknownKinds([]), []);
  }],
  ['suggest', async (ctx) => {
    const m = await ctx.imp(M);
    assert.equal(m.suggest('bulid'), 'build');
    assert.equal(m.suggest('Request'), 'request');
    assert.equal(m.suggest('dploy'), 'deploy');
    assert.equal(m.suggest('depoly'), 'deploy');
    assert.equal(m.suggest('deployy'), 'deploy');
    assert.equal(m.suggest('zzz'), null);
    assert.equal(m.suggest('deploy.canary'), null);
    assert.equal(m.suggest('build'), null);
    assert.equal(m.suggest('abx', ['abd', 'abc']), 'abc');
    assert.equal(m.suggest('abx', ['x*', 'abc']), 'abc');
    assert.equal(m.suggest('abx', ['ab*', 'abc']), null);
    assert.equal(m.suggest('abxyz', ['abc']), null);
    assert.equal(m.suggest('x', ['ab*']), null);
    assert.equal(m.suggest('', ['ab']), 'ab');
    assert.equal(m.suggest('ab', ['ab*']), null);
  }],
  ['kindReport', async (ctx) => {
    const m = await ctx.imp(M);
    const r = m.kindReport(E);
    assert.deepEqual(r, { kinds: { Request: { count: 1, known: false }, bulid: { count: 1, known: false }, build: { count: 1, known: true }, deploy: { count: 1, known: true }, 'deploy.canary': { count: 1, known: false }, request: { count: 1, known: true }, zzz: { count: 1, known: false } }, known: 3, unknown: 4 });
    assert.deepEqual(Object.keys(r.kinds), ['Request', 'build', 'bulid', 'deploy', 'deploy.canary', 'request', 'zzz']);
    assert.deepEqual(m.kindReport([]), { kinds: {}, known: 0, unknown: 0 });
    const two = m.kindReport([E[0], E[0], E[3]], ['build']);
    assert.deepEqual(two, { kinds: { bulid: { count: 1, known: false }, build: { count: 2, known: true } }, known: 2, unknown: 1 });
  }],
  ['bad arguments, nothing changed', async (ctx) => {
    const m = await ctx.imp(M);
    for (const bad of [null, undefined, 'x', {}, 5]) {
      assert.throws(() => m.checkKinds(bad), TypeError);
      assert.throws(() => m.unknownKinds(bad), TypeError);
      assert.throws(() => m.kindReport(bad), TypeError);
    }
    for (const bad of [null, 'x', {}, 5, [1], ['a', null]]) {
      assert.throws(() => m.checkKinds(E, bad), TypeError, JSON.stringify(bad));
      assert.throws(() => m.isKnown('x', bad), TypeError);
      assert.throws(() => m.unknownKinds(E, bad), TypeError);
      assert.throws(() => m.kindReport(E, bad), TypeError);
    }
    const copy = JSON.stringify(E);
    const list = ['deploy*'];
    m.checkKinds(E, list);
    m.kindReport(E, list);
    assert.equal(JSON.stringify(E), copy);
    assert.deepEqual(list, ['deploy*']);
  }],
  ['the registry and the check subcommand', async (ctx) => {
    const reg = await ctx.imp('src/validate/index.js');
    const m = await ctx.imp(M);
    assert.ok(reg.validatorNames().includes('kinds'));
    assert.deepEqual(reg.runValidators(E, ['kinds']), m.checkKinds(E));
    const f = ctx.file(E.map((e) => JSON.stringify({ counts: e.counts, id: e.id, kind: e.kind, time: e.time })).join('\\n'));
    const r = ctx.cli(['check', f, '--validators', 'kinds']);
    assert.equal(r.code, 0);
    assert.equal(r.out, 'line 3: unknown-kind e3\\nline 4: unknown-kind e4\\nline 6: unknown-kind e6\\nline 7: unknown-kind e7\\n');
  }],`,
  dyn: `  assertSorted(m.checkKinds(E), 'problems');
  assertSorted(m.kindReport(E), 'report');`,
  regLine: ['import { checkKinds } from \'./kinds.js\';', '  kinds: (events) => checkKinds(events),'],
  mutWorks: ['return bestD <= 2 ? best : null;', 'return bestD <= 1 ? best : null;'],
  mutRules: { op: 'remove-tests' },
};

const ALL = { A, B, C };
export function build(k) {
  const P = ALL[k];
  const works = `import assert from 'node:assert/strict';
import { runCases, ev as evh } from '../lib/h.mjs';

const M = 'src/validate/${P.file}.js';
const ev = (id, time, kind, counts, line) => evh(id, time, kind, counts, line);
${P.data}
await runCases('${P.id}.works', [
${P.cases}
]);
`;
  const dyn = `async (ctx) => {
  const m = await ctx.imp('src/validate/${P.file}.js');
  ${P.data.replace(/\n/g, '\n  ')}
${P.dyn}
}`;
  const file = `src/validate/${P.file}.js`;
  const patches = [{ file: 'src/validate/index.js', marker: '// imports', text: P.regLine[0] }, { file: 'src/validate/index.js', marker: '// entries', text: P.regLine[1] }];
  return [{ id: P.id, summary: P.summary, prompt: P.prompt, files: { [file]: P.code, [`test/${P.file}.test.js`]: P.test }, patches, works, dyn, mutants: { works: { file, from: P.mutWorks[0], op: 'edit', to: P.mutWorks[1] }, rules: P.mutRules } }];
}
