# A nesting limit

Add the config option `maxDepth`: the largest number of sections and partials that may be open at once while rendering.
Each `{{#...}}` section and each `{{>...}}` partial being rendered counts as one level; inside it, further sections and
partials count more. Items of a list do not add levels (each item is rendered at the section's level).

- Exceeding the limit is an error with the code `DEPTH_EXCEEDED`. Recursive partials must therefore stop with this error.
- `maxDepth` must be a whole number of at least 1. Any other value that is not an object, `null` included, is an error
  with the code `INVALID_OPTION` and the message `mustache: maxDepth must be a whole number of at least 1`. `undefined` or
  an absent option means no limit.
- The count starts at zero for every render, also after one that threw.

**The object form.** `maxDepth` may also be an object with these keys, all optional:

- `total`: a whole number of at least 1, the limit on sections and partials together. A number given as `maxDepth` means
  `{ total: <number> }`.
- `sections`: a limit on the sections that are open at once; `partials`: a limit on the partials that are open at once.
  Sections do not count against `partials` and partials do not count against `sections`. A key that is left out or
  `undefined` is no limit.
- `inverted`: `true`, `{{^...}}` inverted sections count as sections too; `false` (default), they do not count.
- The message of the `DEPTH_EXCEEDED` error is `mustache: nesting deeper than <n>` when the `total` limit is exceeded,
  `mustache: sections nested deeper than <n>` or `mustache: partials nested deeper than <n>` when one of the other two
  is. The total is checked before the other limit.
- The error carries `kind` (`'section'` or `'partial'`: the tag that went too deep), `tag` (that tag's name as written),
  `limit` (the limit exceeded) and `depth` (how many were open, the tag included, in the count the limit is for).
- Errors in the option have the code `INVALID_OPTION` and are raised when the render starts, in this order: a key other
  than the four (`mustache: unknown maxDepth option "<key>"`), then `sections`, `partials` and `total` in that order, each
  when it is present and not a whole number of at least 1 (`mustache: maxDepth option "<key>" must be a whole number of
  at least 1`; `null` is not allowed), then `inverted` when it is present and not a boolean (`mustache: maxDepth option
  "inverted" must be true or false`).

**Counting rules.** A section that a higher-order function renders (a section whose value is a function that returns a
function and calls the `render` it is given) is one level, and what it renders inside counts on top of it.

**`Mustache.depthOf(template, tags)`** returns the deepest nesting of tags in the template text itself: every `#` section,
every `^` section and every partial tag is one level, a partial is not followed, other tags are no level, and a template
with none has depth 0 (`{{#a}}{{>p}}{{/a}}` has depth 2). `tags` is optional. A template that does not parse raises the
parse error.
