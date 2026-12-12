# Required variables

Add the config option `required`: an array of variable names (dotted names allowed) that the view must provide.

- Before anything is rendered, each name is looked up in the view as a tag would look it up. The first name, in array
  order, whose value is `undefined` is an error with the code `MISSING_VARIABLE` and the message
  `mustache: missing required variable "<name>"`. Values such as `null`, `false`, `0` and `''` count as provided.
- If `required` is not an array, or an entry is neither a string nor one of the objects below, the error has the code
  `INVALID_OPTION` and the message `mustache: required must be an array of names`. An empty array or an absent option
  means nothing is required.

**Entries that are objects.** Besides a name, an entry of `required` may be one of:

- `{ name, type, optional }`: `name` is a non-empty string. `type` is optional, one of `'string'`, `'number'`, `'boolean'`,
  `'array'` and `'object'` (a plain object: not an array and not `null`); once the name is provided its value must be of that
  type, otherwise the error is `WRONG_TYPE` with the message `mustache: required variable "<name>" must be a <type>` (`an`
  in front of `array` and `object`). `optional: true` makes a missing name no error (a value that is there is still checked
  for its type); `false` is the default.
- `{ oneOf: [names] }`: at least one of the names (two or more strings) must be provided, else the error `MISSING_ONE_OF` with
  the message `mustache: one of "<a>", "<b>" is required` (every name in quotes, in the array's order, separated by `, `).
  `oneOf` cannot be given with any other key.
- Entries are checked in the array's order; the first problem is the error.

**All the problems at once, and the names of the template.**

- `config.requiredAll: true`: every entry is checked; the error raised is still that of the first problem, and it also has
  `problems`, an array with one `{ code, name }` for each problem found, in order (`name` of a `oneOf` entry is its names
  joined by `,`). Without the flag, or with `false`, the error has no `problems`.
- `config.requiredFromTemplate: true`: the names used by the variable tags at the top level of the template (`{{x}}`,
  `{{{x}}}`, `{{& x}}`: the name before the first `|`, trimmed; not the tags inside sections, not partials, comments or `{{.}}`)
  are required too, each once, in the order of their first use, after the entries of `required`. The delimiters of
  `config.tags` are followed.
- `Mustache.variablesOf(template, tags)` returns that list of names (`tags` optional); a template that does not parse
  raises the parse error.

**Errors in the options** have the code `INVALID_OPTION`, are raised before any name is looked up, and are checked in this
order: the entries of `required`, in array order (for each: an unknown key, `mustache: unknown required entry key "<key>"`;
a `oneOf` that is not an array of at least two strings, `mustache: oneOf needs at least two names`; `oneOf` with another
key, `mustache: oneOf cannot be combined with other keys`; a missing or empty `name`, `mustache: required entry needs a
name`; a `type` that is not one of the five (inherited names such as `toString` are not types), `mustache: invalid type
"<type>" for required variable "<name>"`; an `optional` that is not a boolean, `mustache: required entry "optional" must be
true or false`); then `requiredAll`, then `requiredFromTemplate`, each when present and not a boolean (`mustache: <key> must
be true or false`).
