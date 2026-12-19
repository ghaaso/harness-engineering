# A render memo

Add `Mustache.renderMemo(template, view, partials, config)`: the same result as `Mustache.render`, remembered for the next
identical call.

**The memo.**

- Two calls are identical when their four arguments serialise to the same JSON text (`JSON.stringify` of the array of the
  four, the order of keys matters, `undefined` and `null` are the same). The config is part of that.
- If any argument contains a function (at any depth), the call is neither remembered nor served from memory.
- At most 200 results are kept (see `setLimit`); beyond that the oldest one is dropped. The oldest is the one stored first:
  a call that is served from memory does not renew an entry.
- A call whose render throws raises the error, stores nothing, and counts as a miss.
- `Mustache.renderMemo.stats()` returns `{ hits, misses, size }` (calls served from memory, calls rendered, results
  kept). `Mustache.renderMemo.clear()` forgets everything and sets all counts to zero, those below included; the settings
  below stay.

**Limit, time to live and clock.** Each setter raises the error `INVALID_OPTION` for a value that is not allowed, and keeps
its old setting. A number that is allowed is a whole number of at least 1, or `Infinity`.

- `Mustache.renderMemo.setLimit(n)`: the number of results kept (default 200). The message of the error is
  `mustache: memo limit must be a whole number of at least 1 or Infinity`. Lowering the limit drops the surplus, oldest first,
  at once.
- `Mustache.renderMemo.setTtl(ms)`: the time in milliseconds an entry stays fresh (default `Infinity`), counted from when it
  was stored. An entry is stale when `clock() - storedAt >= ttl`. A stale entry is not served: the call counts as a miss,
  renders again and stores the new result, which becomes the newest entry, and the stale one counts as expired. The
  message of the error is `mustache: memo ttl must be a whole number of at least 1 or Infinity`.
- `Mustache.renderMemo.setClock(fn)`: `fn()` returns the current time in milliseconds, `Date.now` by default; calling
  `setClock()` with no argument puts `Date.now` back. Anything else is the error with the message
  `mustache: memo clock must be a function`.

**Looking at it.**

- `Mustache.renderMemo.info()` returns `{ limit, ttl, evictions, expired }`: the settings, the results dropped to keep the limit
  (lowering the limit counts), and the stale entries that were met and replaced. `clear` sets the last two to zero.
- `Mustache.renderMemo.keyOf(template, view, partials, config)` returns the JSON text that identifies a call, or `null` when
  the call cannot be remembered.
- `Mustache.renderMemo.has(...)` (the same four arguments) tells whether a fresh result is stored for that call; it is not
  a use and changes no count. `Mustache.renderMemo.drop(...)` removes that entry and returns whether there was one; it is no
  eviction.
- `Mustache.renderMemo.entries()` returns an array of `{ key, age }`, oldest first, `age` being `clock() - storedAt`.
