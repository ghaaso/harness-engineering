import assert from 'node:assert/strict';
import { runCases, line, log } from '../lib/h.mjs';

const P = (ctx) => ctx.imp('src/parse.js');
await runCases('F1.works', [
  ['a good line', async (ctx) => {
    const { parseLog } = await P(ctx);
    const r = parseLog(log(line('a', '2026-03-01T10:00:00Z', 'x', { n: 2, a: 1 })));
    assert.deepEqual(r.errors, []);
    assert.deepEqual(r.events, [{ counts: { a: 1, n: 2 }, id: 'a', kind: 'x', line: 1, t: Date.parse('2026-03-01T10:00:00Z'), time: '2026-03-01T10:00:00Z' }]);
  }],
  ['counts default to an empty object, extra fields are dropped', async (ctx) => {
    const { parseLog } = await P(ctx);
    const r = parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","note":"hi"}');
    assert.deepEqual(r.events[0].counts, {});
    assert.equal('note' in r.events[0], false);
  }],
  ['milliseconds and crlf', async (ctx) => {
    const { parseLog } = await P(ctx);
    const r = parseLog('{"id":"a","time":"2026-03-01T10:00:00.5Z","kind":"x"}\r\n{"id":"b","time":"2026-03-01T10:00:00.250Z","kind":"x"}\r\n');
    assert.deepEqual(r.errors, []);
    assert.equal(r.events[0].t, Date.parse('2026-03-01T10:00:00Z') + 500);
    assert.equal(r.events[1].t, Date.parse('2026-03-01T10:00:00Z') + 250);
  }],
  ['blank lines are skipped, line numbers are physical', async (ctx) => {
    const { parseLog } = await P(ctx);
    const r = parseLog(`\n${line('a', '2026-03-01T10:00:00Z', 'x')}\n   \nbad\n${line('b', '2026-03-01T10:00:01Z', 'x')}`);
    assert.deepEqual(r.events.map((e) => e.line), [2, 5]);
    assert.deepEqual(r.errors, [{ code: 'bad-json', line: 4 }]);
  }],
  ['bad-json', async (ctx) => {
    const { parseLog } = await P(ctx);
    for (const s of ['{x', '[1]', 'null', '12', '"s"']) assert.deepEqual(parseLog(`${s}\n`).errors, [{ code: 'bad-json', line: 1 }], s);
  }],
  ['missing-field', async (ctx) => {
    const { parseLog } = await P(ctx);
    for (const s of ['{"time":"2026-03-01T10:00:00Z","kind":"x"}', '{"id":"a","kind":"x"}', '{"id":"a","time":"2026-03-01T10:00:00Z"}', '{"id":"a","time":"2026-03-01T10:00:00Z","kind":""}', '{"id":5,"time":"2026-03-01T10:00:00Z","kind":"x"}']) {
      assert.deepEqual(parseLog(s).errors, [{ code: 'missing-field', line: 1 }], s);
    }
  }],
  ['bad-time', async (ctx) => {
    const { parseLog } = await P(ctx);
    for (const t of ['2026-02-30T00:00:00Z', '2026-03-01 10:00:00Z', '2026-03-01T10:00:00+00:00', '2026-03-01T24:00:00Z', '2026-03-01T10:00:00', 'yesterday', '2026-13-01T10:00:00Z']) {
      assert.deepEqual(parseLog(`{"id":"a","time":"${t}","kind":"x"}`).errors, [{ code: 'bad-time', line: 1 }], t);
    }
  }],
  ['bad-counts', async (ctx) => {
    const { parseLog } = await P(ctx);
    for (const c of ['{"n":-1}', '{"n":1.5}', '{"n":"3"}', '[1]', 'null', '3', '{"n":null}']) {
      assert.deepEqual(parseLog(`{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":${c}}`).errors, [{ code: 'bad-counts', line: 1 }], c);
    }
    assert.equal(parseLog('{"id":"a","time":"2026-03-01T10:00:00Z","kind":"x","counts":{"n":0}}').errors.length, 0);
  }],
  ['the first failing code wins', async (ctx) => {
    const { parseLog } = await P(ctx);
    assert.deepEqual(parseLog('{"time":"nope","kind":"x","counts":-1}').errors, [{ code: 'missing-field', line: 1 }]);
    assert.deepEqual(parseLog('{"id":"a","time":"nope","kind":"x","counts":-1}').errors, [{ code: 'bad-time', line: 1 }]);
  }],
]);
