# A bounded template cache

Add `Mustache.setCacheLimit(n)`, which bounds the cache of parsed templates that the library already keeps
(`Mustache.templateCache`). When the cache is full, the least recently used parsed template is dropped; reading a cached
template counts as using it.

- `n` is a whole number of at least 1, or `Infinity` (no bound, the starting state). Anything else, `null`, `undefined` and
  strings included, is an error with the code `INVALID_OPTION` and the message
  `mustache: cache limit must be a whole number of at least 1 or Infinity`, and the earlier limit stays.
- Lowering the limit drops the surplus templates at once.
- `Mustache.cacheSize()` returns the number of parsed templates in the cache; `Mustache.clearCache()` (already there)
  empties it.

**Keys.** The library keeps each parsed template under a key: the template text, a `:`, and the two tags joined by `:`
(`a{{x}}:{{:}}` for the default tags, `<%x%>:<%:%>` for `<%` and `%>`). A partial is cached like any template, under its
own text. The functions below speak of these keys and of their length in characters.

**Size in characters and policy.**

- `Mustache.setCacheMaxChars(n)` bounds the sum of the lengths of the keys in the cache: whole number of at least 1 or
  `Infinity` (the start). When adding a key brings the sum over `n`, the least recently used keys are dropped until it
  fits; a key that is longer than `n` by itself is not stored at all (and is not an eviction). Lowering `n` drops at once.
  Anything else than a whole number of at least 1 or `Infinity` is the error `INVALID_OPTION` with the message
  `mustache: cache size must be a whole number of at least 1 or Infinity`, the old bound staying. Both bounds hold at
  once.
- `Mustache.setCachePolicy(p)`: `'lru'` (the start: reading refreshes a template) or `'fifo'` (reading does not, the oldest
  stored goes first). Any other value is the error `INVALID_OPTION` with the message
  `mustache: cache policy must be "lru" or "fifo"`, the old policy staying.

**Looking at the cache.**

- `Mustache.cacheStats(reset)` returns `{ hits, misses, evictions, size, chars, limit, maxChars, policy }`: reads of the cache
  that found a template, reads that did not, templates dropped to keep a bound (lowering a bound counts; `clearCache` and
  `cacheDrop` do not), the number stored, the sum of their key lengths, and the settings. `cacheStats(true)` returns those
  numbers and then sets `hits`, `misses` and `evictions` to zero. `clearCache` leaves the counts alone.
- `Mustache.cacheKeys()` returns the stored keys as an array, the one to be dropped first at the front.
- `Mustache.cacheHas(template, tags)` tells whether the template with those tags (default `Mustache.tags`) is stored; it is not a
  use and it does not change the counts. `Mustache.cacheDrop(template, tags)` removes it and returns whether it was there.
- `Mustache.cacheWarm(templates, tags)` parses each template of an array in turn, as `Mustache.parse` does (so each counts as a
  hit or a miss, and a parse error is raised), and returns how many of them were not in the cache when their turn came. A
  value that is not an array of strings is the error `INVALID_OPTION` with the message
  `mustache: cacheWarm needs an array of templates`.
