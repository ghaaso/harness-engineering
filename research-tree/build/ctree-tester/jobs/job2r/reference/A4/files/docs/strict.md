# Strict mode

Add the config option `strict`. With `strict: true`, a variable tag (`{{x}}`, `{{{x}}}` or `{{&x}}`) whose value is
`undefined` is an error with the code `UNDEFINED_VARIABLE` and the message `mustache: undefined variable "<name>"`, where
`<name>` is the text of the tag's name (for `{{u.name}}`, `u.name`). Lookups through enclosing contexts count as usual, so
a name found in an outer context is not undefined.

- A value of `null`, `false`, `0` or the empty string is a value, not an error.
- Section tags (`{{#x}}`, `{{^x}}`) are never errors with `strict: true`.
- Without the option, or with `strict: false`, rendering is as before.

**The object form.** `strict` may also be an object, all keys optional:

- `variables`: `true` (default) or `false`; `false` turns the variable check off.
- `sections`: `true` makes a section or inverted-section tag (`{{#x}}`, `{{^x}}`) whose value is `undefined` an error
  with the code `UNDEFINED_SECTION` and the message `mustache: undefined section "<name>"`. `false` (default) leaves
  them alone. `null`, `false` and empty lists are values.
- `partials`: `true` makes a partial tag (`{{>p}}`) an error with the code `MISSING_PARTIAL` and the message
  `mustache: missing partial "<name>"` when the partial's text is `undefined` or `null`, whether the partials come as an
  object or as a function, or no partials were given at all. `false` is the default.
- `ignore`: an array of names that are never reported, whatever the tag: a listed name, or, for an entry ending in `.*`,
  every name that starts with the entry's text before the `*` (`meta.*` covers `meta.x` and `meta.y.z`, not `metadata`).
  A partial is ignored by its partial name.
- `strict: true` means `{ variables: true, sections: false, partials: false }`.
- Errors in the option have the code `INVALID_OPTION` and are raised when the render starts: a value that is not
  `true`, `false`, `undefined` or an object (`mustache: strict must be true, false or an object`); a key other than the
  four above (`mustache: unknown strict option "<key>"`); a `variables`, `sections` or `partials` that is not `true` or
  `false` (`mustache: strict option "<key>" must be true or false`); an `ignore` that is not an array of strings
  (`mustache: strict option "ignore" must be an array of names`). Checked in that order.

**Where it happened.** Each of these errors has `line` and `column` (both 1-based): the position of the start of the
tag, `{{`, in the text being rendered, which is the template, or the partial's text for a tag inside a partial.

**Names and calls.** In a tag with filters the name in the message is the part before the first `|`, trimmed; the check
is on the value after the filters, so a filter that returns `undefined` makes the tag an error too. In strict mode a
tag's value is looked up once, so a filter or a view function used by a tag runs once for that tag, not twice.

**`Mustache.problems(template, view, partials, config)`** does a render with the variable, section and partial checks
all on, without throwing, and returns an array of `{ code, name, line, column }`, one for each place that would have
been an error, in the order they were met (a tag in a list that is rendered twice appears twice). Its output text is
dropped. The `ignore` list of `config.strict`, if there is one, is respected; the rest of `config` is used as given.
After it returns, strict renders throw as before.
