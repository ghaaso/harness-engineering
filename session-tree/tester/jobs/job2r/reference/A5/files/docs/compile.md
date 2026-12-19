# A compiled-template memo

Add `Mustache.compile(template, config)`, which returns a function `(view, partials) => string` that renders that
template with `Mustache.render(template, view, partials, config)`. `config` is optional and has the forms `Mustache.render`
accepts.

**The memo.**

- Compiling the same template string with an equal config again returns the very same function. Two configs are equal
  when `JSON.stringify` writes them the same, so the order of keys matters, `['<%', '%>']` and `{ tags: ['<%', '%>'] }`
  are different, and no config is different from any config.
- A config that contains a function (for example `escape`) is never remembered: each call gives a new function and
  nothing is stored.
- At most 100 compiled templates are kept (the limit can be changed, see below). When one more would be added, the least
  recently used one is dropped; calling `compile` for a template (and config) or calling its returned function both count
  as using it.
- The returned function carries `template` and `config`, as they were given to `compile`.
- A template that does not parse makes `compile` throw the parse error, using the tags of the config if it has them; nothing
  is stored and the call is neither a hit nor a miss. A first argument that is not a string is the error
  `INVALID_TEMPLATE` with the message `mustache: invalid template: expected a string, got <type>`, `<type>` being `array`
  for an array and the `typeof` word otherwise.

**Functions on `Mustache.compile`:**

- `size()` returns how many are kept; `clear()` forgets all of them (the counts below stay).
- `stats(reset)` returns `{ hits, misses, evictions, size }`: calls of `compile` that found a stored function, calls that
  made one (a call with an unstorable config is a miss), functions dropped to keep the limit, and the number kept.
  `stats(true)` returns those numbers and then sets the first three to zero.
- `limit()` returns the limit, `setLimit(n)` sets it: `n` is a whole number of at least 1, or `Infinity`. Anything else is
  the error `INVALID_OPTION` with the message `mustache: compile limit must be a whole number of at least 1 or Infinity`,
  and the old limit stays. Lowering the limit drops the surplus, least recently used first, at once (each counts as an
  eviction).
- `has(template, config)` tells whether that entry is kept, without counting as a use. `keys()` returns the kept entries as
  an array of `{ template, config }`, least recently used first. `drop(template, config)` removes an entry and returns
  whether there was one; it is not an eviction.
- `warm(list)` compiles every entry of an array, in order, and returns the array of the functions: an entry is a template
  string, or `[template, config]`. A first argument that is not an array is the error `INVALID_OPTION` with the message
  `mustache: compile.warm needs an array of templates`; an entry that does not compile raises its error (the entries before it
  stay compiled).
