// session-tool relay: carries the session tool's answers and stops into this session (step 1.3 of the Rust move, R-025).
//
// Every EVERY_MS it asks the session tool's program on 127.0.0.1 for what the owner queued for this session
// (GET /relay?session=<this session's id>; the program hands each item out once) and acts on it. The program listens
// on 7419 or, when another program holds 7419, on the first free port of PORTS (FM-33; the list is the program's own,
// `server::app::PORTS`). The mod keeps the port that last answered as the program does (an object with ok true and an
// items list); when a port fails or answers otherwise, the next tick asks the next port of the list. So it finds the
// port the program really bound on any machine, with no file read and no setting:
//   answer, prompt -> $.prompt.submit({ text, asUser: true })   the owner's own message (mods api.md, "Start a turn
//                     from a background job"); not awaited, it resolves once the session is idle
//   stop           -> $.turn.abort({ turnId })                  the running turn's id from its turn.start (the probe of
//                     2026-11-30: abort without it throws "$.turn.abort takes { turnId }"); with no turn running, nothing
// What each call gave goes back on POST /relay/report, where the program logs it with its own clock (the delays of R-025
// are read there); the mod sends no times of its own and calls only the timers, local HTTP, $.prompt.submit and
// $.turn.abort (owner: r57-0086), and $.session.id for its own session's items.
// When the program is not running the asks fail quietly and the next tick tries again.
//
// A prompt refused after a stop ("the session was stopped and nobody has sent input since") or dropped from the queue
// ("was removed from the queue before it ran") is kept and submitted again at the next turn.complete, as api.md,
// "Retry a refused or dropped call", says; nothing else is retried.
//
// Helpers that take $ are declared above register: validation refuses $ passed to a function declared in its body.

const HOST = 'http://127.0.0.1:'
const PORTS = [7419, 7420, 7421, 7422, 7423, 7424, 7425, 7426, 7427, 7428]
const EVERY_MS = 2000
const RETRY_MARKS = ['the session was stopped and nobody has sent input since', 'was removed from the queue before it ran']

let sessionId = ''
let at = 0 // the place in PORTS of the port asked now
let turnId = null // the main conversation's running turn, from turn.start; null when idle
let polling = false
let timer = null
let retry = [] // items whose submit was refused or dropped, for the next turn.complete

function text(value) {
  if (value === undefined) return 'undefined'
  try {
    return JSON.stringify(value)
  } catch {
    return String(value)
  }
}

function base() {
  return HOST + PORTS[at]
}

function errorText(error) {
  return String(error?.message ?? error)
}

function retryable(reason) {
  return RETRY_MARKS.some((m) => reason.includes(m))
}

async function report($, fields) {
  try {
    await $.http.fetch(base() + '/relay/report', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ session: sessionId, ...fields }),
    })
  } catch {
    // The program went away: the report is lost, the relay goes on.
  }
}

async function submit($, item) {
  report($, { item: item.id, kind: item.kind, step: 'submit-called' })
  // Not awaited by the caller: it resolves when the new turn starts (api.md).
  let fields
  try {
    const result = await $.prompt.submit({ text: item.text, asUser: true })
    const drop = typeof result?.drop === 'string' ? result.drop : ''
    fields = drop ? { step: 'submit-dropped', reason: drop } : { step: 'submit-resolved' }
  } catch (error) {
    fields = { step: 'submit-rejected', reason: errorText(error) }
  }
  if (fields.reason !== undefined && retryable(fields.reason)) {
    retry.push(item)
    fields.kept = true
  }
  return report($, { item: item.id, kind: item.kind, ...fields })
}

async function stop($, item) {
  let fields
  if (turnId === null) {
    fields = { step: 'stop-idle' }
  } else {
    try {
      const result = await $.turn.abort({ turnId })
      fields = { step: 'abort-returned', turnId, result: text(result) }
    } catch (error) {
      fields = { step: 'abort-threw', turnId, reason: errorText(error) }
    }
  }
  return report($, { item: item.id, kind: 'stop', ...fields })
}

async function act($, item) {
  if ((item.kind === 'answer' || item.kind === 'prompt') && typeof item.text === 'string' && item.text !== '') {
    submit($, item)
    return
  }
  if (item.kind === 'stop') {
    await stop($, item)
    return
  }
  await report($, { item: text(item?.id), kind: text(item?.kind), step: 'unknown-item' })
}

async function poll($) {
  if (polling || sessionId === '') return
  polling = true
  try {
    let items = null
    try {
      const res = await $.http.fetch(base() + '/relay?session=' + encodeURIComponent(sessionId))
      const body = res.ok ? JSON.parse(res.text) : null
      items = body?.ok === true && Array.isArray(body.items) ? body.items : null
    } catch {
      items = null
    }
    if (items === null) {
      // Nobody listens there, or another program does: the next tick asks the next port of the list.
      at = (at + 1) % PORTS.length
      return
    }
    for (const item of items) await act($, item)
  } finally {
    polling = false
  }
}

async function startRelay($) {
  try {
    const id = await $.session.id()
    sessionId = typeof id === 'string' ? id : ''
  } catch {
    sessionId = ''
  }
  if (sessionId === '') return
  // Timers stop when the module reloads (api.md, "Stop background work"): one per load.
  if (timer) timer.cancel()
  timer = $.clock.every(EVERY_MS, async () => poll($))
}

function resubmit($) {
  const items = retry
  retry = []
  for (const item of items) submit($, item)
}

export function register(on) {
  on('session.start', async ($, e, next) => {
    startRelay($)
    // Return without waiting, so the session starts at once (api.md example).
    return next(e)
  })

  on('turn.start', async ($, e, next) => {
    if (e.agentId === undefined) turnId = e.turnId
    return next(e)
  })

  on('turn.complete', async ($, e, next) => {
    if (e.agentId === undefined) {
      if (turnId === e.turnId) turnId = null
      if (retry.length > 0) resubmit($)
    }
    return next(e)
  })
}

