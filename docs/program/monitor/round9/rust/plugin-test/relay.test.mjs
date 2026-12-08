// The plug-in's relay mod (plugin/hooks/relay.mjs) driven by a stand-in for `$` and for the program's two relay routes
// (the reply shapes are the ones crates/server/tests/relay.rs asserts on the Rust server).
// Run: node --test docs/program/monitor/round9/rust/plugin-test/relay.test.mjs
import { test } from 'node:test'
import assert from 'node:assert/strict'

const SESSION = '9c62e3ac-b773-4608-8e32-efcfe82f67b0'
let loads = 0

async function freshMod() {
  loads += 1
  // A query string gives a fresh module instance, so module state does not leak between tests.
  return import(new URL('../plugin/hooks/relay.mjs?load=' + loads, import.meta.url).href)
}

const settle = () => new Promise((r) => setTimeout(r, 5))

function stand(queue = [], opts = {}) {
  const calls = { fetches: [], reports: [], submits: [], aborts: [], timers: [] }
  const submitResults = opts.submitResults ?? []
  // Only the calls the mod may make (owner: r57-0086, C-047 a), and $.session.id: no $.clock.now, no $.ui.
  const $ = {
    session: { id: async () => SESSION },
    clock: {
      every: (ms, fn) => {
        const t = { ms, fn, cancelled: false, cancel() { this.cancelled = true } }
        calls.timers.push(t)
        return t
      },
    },
    http: {
      fetch: async (url, init) => {
        calls.fetches.push({ url, method: init?.method ?? 'GET' })
        if (opts.down) throw new Error('connect ECONNREFUSED 127.0.0.1:7419')
        const u = new URL(url)
        if (opts.port && u.port !== String(opts.port)) {
          // another program holds 7419; nobody listens on the ports between it and the program's
          if (u.port === '7419') return { status: 200, ok: true, headers: {}, text: '<html>another program</html>' }
          throw new Error('connect ECONNREFUSED 127.0.0.1:' + u.port)
        }
        if (u.pathname === '/relay') {
          const items = queue.splice(0)
          return { status: 200, ok: true, headers: {}, text: JSON.stringify({ ok: true, items }) }
        }
        if (u.pathname === '/relay/report') {
          calls.reports.push(JSON.parse(init.body))
          return { status: 200, ok: true, headers: {}, text: '{"ok":true}' }
        }
        return { status: 404, ok: false, headers: {}, text: '{"ok":false}' }
      },
    },
    prompt: {
      submit: async (arg) => {
        calls.submits.push(arg)
        return submitResults.length ? submitResults.shift() : { text: arg.text, origin: { kind: 'plugin', asUser: true } }
      },
    },
    turn: {
      abort: async (arg) => {
        calls.aborts.push(arg)
        if (!arg || typeof arg.turnId !== 'string') throw new Error('$.turn.abort takes { turnId }')
        return undefined
      },
    },
  }
  return { $, calls }
}

async function loaded(queue, opts) {
  const mod = await freshMod()
  const hooks = {}
  mod.register((event, a, b) => {
    hooks[event] = b || a
  })
  const s = stand(queue, opts)
  const next = (e) => e
  await hooks['session.start'](s.$, {}, next)
  await settle()
  const fire = async (event, e) => {
    await hooks[event](s.$, e, next)
    await settle()
  }
  const tick = async () => {
    await s.calls.timers.at(-1).fn()
    await settle()
  }
  return { ...s, fire, tick }
}

const steps = (reports) => reports.map((r) => r.step)

test('it asks the program on 127.0.0.1:7419 for this session every 2 s', async () => {
  const { calls, tick } = await loaded()
  assert.equal(calls.timers.length, 1)
  assert.equal(calls.timers[0].ms, 2000)
  await tick()
  assert.deepEqual(calls.fetches, [{ url: 'http://127.0.0.1:7419/relay?session=' + SESSION, method: 'GET' }])
})

test('an answer becomes the owner message once, and is reported', async () => {
  const { calls, tick } = await loaded([{ id: 'r1', kind: 'answer', text: 'Go on' }])
  await tick()
  await tick()
  assert.deepEqual(calls.submits, [{ text: 'Go on', asUser: true }])
  assert.deepEqual(steps(calls.reports), ['submit-called', 'submit-resolved'])
  assert.ok(calls.reports.every((r) => r.session === SESSION && r.item === 'r1'))
})

test('a stop aborts the running turn by the id its turn.start carried', async () => {
  const { calls, fire, tick } = await loaded([{ id: 'r2', kind: 'stop' }])
  await fire('turn.start', { turnId: 'turn-1' })
  await fire('turn.start', { turnId: 'sub-1', agentId: 'helper' })
  await tick()
  assert.deepEqual(calls.aborts, [{ turnId: 'turn-1' }])
  assert.deepEqual(steps(calls.reports), ['abort-returned'])
})

test('a stop with no turn running aborts nothing and says so', async () => {
  const { calls, fire, tick } = await loaded([{ id: 'r3', kind: 'stop' }])
  await fire('turn.start', { turnId: 'turn-1' })
  await fire('turn.complete', { turnId: 'turn-1', isAborted: false })
  await tick()
  assert.deepEqual(calls.aborts, [])
  assert.deepEqual(steps(calls.reports), ['stop-idle'])
})

test('a submit refused after a stop is kept and sent again at the next turn.complete', async () => {
  const drop = { drop: 'the session was stopped and nobody has sent input since' }
  const { calls, fire, tick } = await loaded([{ id: 'r4', kind: 'answer', text: 'Hold on' }], { submitResults: [drop] })
  await tick()
  assert.deepEqual(steps(calls.reports), ['submit-called', 'submit-dropped'])
  assert.equal(calls.reports[1].kept, true)
  await fire('turn.complete', { turnId: 'sub-9', agentId: 'helper' })
  assert.equal(calls.submits.length, 1)
  await fire('turn.complete', { turnId: 'turn-2', isAborted: false })
  assert.equal(calls.submits.length, 2)
  await fire('turn.complete', { turnId: 'turn-3', isAborted: false })
  assert.equal(calls.submits.length, 2)
})

test('a drop for another reason is not retried', async () => {
  const { calls, fire, tick } = await loaded([{ id: 'r5', kind: 'prompt', text: 'Show me first' }], {
    submitResults: [{ drop: 'the run reached its --max-turns limit' }],
  })
  await tick()
  await fire('turn.complete', { turnId: 'turn-2', isAborted: false })
  assert.equal(calls.submits.length, 1)
  assert.equal(calls.reports[1].kept, undefined)
})

test('with the program not running a tick does nothing and does not throw', async () => {
  const { calls, tick } = await loaded([], { down: true })
  await tick()
  await tick()
  assert.equal(calls.fetches.length, 2)
  assert.deepEqual(calls.submits, [])
})

test('an item of an unknown kind is reported, not acted on', async () => {
  const { calls, tick } = await loaded([{ id: 'r6', kind: 'undo-stop' }, { id: 'r7', kind: 'answer', text: '' }])
  await tick()
  assert.deepEqual(calls.submits, [])
  assert.deepEqual(calls.aborts, [])
  assert.deepEqual(steps(calls.reports), ['unknown-item', 'unknown-item'])
})

test('the reports carry no times of the mod: the program stamps each line with its own clock', async () => {
  const { calls, fire, tick } = await loaded([{ id: 'r8', kind: 'answer', text: 'Go on' }, { id: 'r9', kind: 'stop' }])
  await fire('turn.start', { turnId: 'turn-1' })
  await tick()
  assert.deepEqual(steps(calls.reports).sort(), ['abort-returned', 'submit-called', 'submit-resolved'])
  for (const r of calls.reports) {
    assert.equal(r.at, undefined)
    assert.equal(r.ms, undefined)
  }
})

test('with 7419 held by another program it finds the program on the port it bound, and reports there', async () => {
  const { calls, tick } = await loaded([{ id: 'r10', kind: 'answer', text: 'Go on' }], { port: 7421 })
  await tick()
  await tick()
  await tick()
  const ports = calls.fetches.map((f) => new URL(f.url).port)
  assert.deepEqual(ports.slice(0, 3), ['7419', '7420', '7421'])
  assert.deepEqual(calls.submits, [{ text: 'Go on', asUser: true }])
  assert.ok(calls.fetches.filter((f) => f.method === 'POST').every((f) => new URL(f.url).port === '7421'))
  await tick()
  assert.equal(new URL(calls.fetches.at(-1).url).port, '7421')
})
