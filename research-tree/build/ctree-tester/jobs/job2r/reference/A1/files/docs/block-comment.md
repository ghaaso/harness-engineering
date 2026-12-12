# Block comments

Add comments that may span lines and contain `}}`: `{{!-- ... --}}`.

**The comment.**

- Everything from `{{!--` to the first following `--}}`, both included, is removed from the template before it is
  rendered. The text before and after it is untouched, including newlines.
- Several block comments in one template work. Tags inside a block comment are not rendered.
- A `{{!--` without a closing `--}}` is not special: the template is handled as before. Ordinary `{{! ... }}` comments
  and a lone `--}}` in text behave as before.
- The search for the closing `--}}` starts after the opening `{{!--`, so `{{!--}}` is not closed by its own dashes.
- The comments follow the delimiters in use: with `config.tags` (or the array form of the config) set to `['<%', '%>']`
  they are `<%!-- ... --%>`, and `{{!-- ... --}}` is then ordinary text. Delimiter changes written inside a template
  with `{{=...=}}` are not followed.
- Partial templates are cleaned in the same way, whether `partials` is an object or a function. The object the caller
  passed in is not changed.

**Functions.**

- `Mustache.stripBlockComments(template, tags, options)` returns the template with its block comments removed, as a
  render would. `tags` is optional (default `Mustache.tags`), `options` is optional and has the form of
  `config.comments` below.
- `Mustache.blockComments(template, tags, options)` returns an array with one object `{ text, line, start, end }` for
  each comment found, in order: `text` is what lies between the opening and the closing marker (the marker characters
  excluded), `line` the 1-based line on which the comment opens, `start` the offset of its opening and `end` the offset
  just after its closing. A template without comments gives an empty array.

**The option `config.comments`**, an object, all keys optional:

- `standalone: true`: a block comment that has only spaces and tabs before it on its first line and only spaces and
  tabs after it on its last line takes those lines with it, the newline that ends the last line included (at the end of
  the template there may be no such newline). A comment with other text on its lines is removed alone, as before.
- `nested: true`: a `{{!--` inside a block comment opens an inner comment, which has to be closed first; the comment
  ends at the `--}}` that balances its opening. An opening that is never balanced is left as text and the search goes on
  right after it.
- `marker`: a non-empty string of the characters `-`, `=`, `#`, `*`, `~`, `_` and `+`, default `--`. A comment is then
  `{{!<marker> ... <marker>}}`.
- `strict: true`: an opening without its closing is the error `UNCLOSED_COMMENT` with the message
  `mustache: unclosed block comment at line <n>`, `<n>` being the 1-based line of the opening.
- Errors in the option itself have the code `INVALID_OPTION`: a value that is not an object (`mustache: comments must be
  an object`); a key other than the four above (`mustache: unknown comments option "<key>"`); a `standalone`, `nested`
  or `strict` that is not `true` or `false` (`mustache: comments option "<key>" must be true or false`); a marker that
  is not allowed (`mustache: invalid comment marker`). The keys are checked in the order they are written, the marker
  last. The functions above report the same errors for their `options`.
