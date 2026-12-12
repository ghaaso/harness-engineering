# A default-value tag

Add the tag `{{name ?? fallback text}}`.

**The tag.**

- It renders the value of `name` (a plain or dotted variable name, html-escaped like `{{name}}`) when the value is truthy,
  and otherwise the fallback text exactly as written, with the whitespace around it trimmed and without any escaping.
  A value is falsy when it is `undefined`, `null`, `false`, `0`, `NaN`, the empty string or an empty array; every other
  value is truthy and renders as `{{name}}` would render it (a non-empty array as its string form, `x,y`; a function is
  called as usual).
- The fallback text may contain spaces, slashes, question marks and html characters, but not `}}`. It may be empty
  (`{{a ??}}` renders nothing when `a` is falsy).
- Templates without the tag render as before.

**Chains.** The tag may hold several `??`: `{{a ?? b ?? text}}`. Every part except the last is a name; they are tried from
left to right and the first truthy value is rendered; if none is truthy the last part is the fallback text. Whitespace
around each part is trimmed. A name part that is empty (`{{ ?? x}}`, `{{a ?? ?? x}}`) is the error `INVALID_TAG` with the
message `mustache: invalid ?? tag "<the tag's text, trimmed>"`, raised when that tag is rendered and not before (a tag in
a section that is not rendered raises nothing).

**Other forms and places.**

- The triple-brace form `{{{a ?? fallback}}}` and the ampersand form `{{&a ?? fallback}}` work the same, with the value
  not escaped (the fallback never is).
- A name part may carry filters, as in step F2: `{{ name | trim ?? none }}` looks at the value after the filters.
- The tag works in partials, in lists and sections (the names are looked up through the enclosing contexts as usual) and
  with the delimiters of `config.tags`.
- In a section or inverted-section tag `??` has no special meaning; such a tag is an ordinary name.

**The option `config.fallbackMarker`:** a string of 2 to 4 characters from `?`, `!`, `:`, `~` and `=`, default `??`, that
takes the place of `??` in every tag of that render (with another marker, `??` in a tag is part of the name). Any other
value, `null` included, is the error `INVALID_OPTION` with the message `mustache: invalid fallbackMarker`, raised when the
render starts; `undefined` means the default.

**Looking at the tags.** `Mustache.fallbacksOf(template, tags, marker)` returns, for each tag with the marker (`??` unless `marker`
is given) that sits in a variable, triple-brace or ampersand tag, in the order of the text and also inside sections, an object
`{ names, text, line, raw }`: the name parts in order, the fallback text, the 1-based line of the tag's opening, and whether the
tag is a triple-brace or ampersand tag. Partial tags are not followed. `tags` is optional; a template that does not parse raises
the parse error.
