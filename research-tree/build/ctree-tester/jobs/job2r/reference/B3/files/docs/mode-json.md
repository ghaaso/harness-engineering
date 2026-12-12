# The json output mode

Add the output mode `json`: with `config.mode` set to `'json'`, escaped variable tags (`{{x}}`) are made safe for the inside of
a JSON string literal. The template supplies the quotes. For any value, `JSON.parse('"' + output + '"')` must give back the
value's string form, whatever characters it holds (quotes, backslashes, newlines, other control characters). Numbers
are used in their usual string form. Triple-brace tags stay raw.

**The option `config.jsonOptions`**, an object with four keys, all optional and all `true` or `false` (default `false`),
read only while the mode is `json`. They add escapes on top of the basic ones; the output still parses back to the value.

- `ascii`: every character above U+007F is written as a `\uXXXX` escape, four lower-case hex digits, one escape for
  each UTF-16 code unit (so a character outside the basic plane becomes two escapes, high surrogate first).
- `slash`: every `/` is written as a backslash followed by `/`.
- `html`: `<`, `>`, `&`, U+2028 and U+2029 are written as `\u003c`, `\u003e`, `\u0026`, `\u2028` and `\u2029`, so the text is
  safe inside an html script element.
- `controls`: the characters U+007F to U+009F are written as `\uXXXX` escapes (lower-case hex).
- Errors have the code `INVALID_OPTION` and are raised when the render starts: `jsonOptions` not an object, `null`
  included (`mustache: jsonOptions must be an object`); a key other than the four (`mustache: unknown json option "<key>"`);
  a value that is not `true` or `false` (`mustache: json option "<key>" must be true or false`). Unknown keys are checked
  first. With another mode, or none, the option is not looked at.

**Functions and filters** (registered whatever the mode):

- `Mustache.json.escape(value, options)` returns the inside of a JSON string literal for the string form of the value,
  with the options of `jsonOptions` (checked in the same way). `Mustache.json.unescape(text)` reads such text back
  (`JSON.parse('"' + text + '"')`); text that is not valid is the error `INVALID_JSON_STRING` with the message
  `mustache: invalid JSON string text`.
- Filter `jsonescape`: the same escaping as the mode, for use in any mode, with the option names `ascii`, `slash`, `html` and
  `controls` as arguments to switch them on (`{{{ s | jsonescape slash ascii }}}`); other words are ignored.
  Filter `jsonquote`: the same, with a double quote added at each end.

**Shortening long values.** `jsonOptions` has a fifth key, `maxLength`: a whole number of at least 1. A value whose string form is
longer than that many characters (counted as code points: a character outside the basic plane is one) is cut to its first
`maxLength` characters and `…` (U+2026) is added before the escaping is done. A `maxLength` that is present and not allowed
(`null` included) is the error `INVALID_OPTION` with the message `mustache: json option "maxLength" must be a whole number of at
least 1`; the four booleans are checked before it. `Mustache.json.escape` follows it too (the filters of this step have no way to be
given it).
