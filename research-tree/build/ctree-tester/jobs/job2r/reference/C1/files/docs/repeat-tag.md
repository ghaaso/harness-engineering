# A repeat section

Add the section `{{#repeat N}} ... {{/repeat}}`, where N is a whole number written in the template.

**The tag.**

- The text between the two tags is rendered N times in a row, in the current context, so tags inside it work as usual.
  With N = 0 nothing is rendered. The opening and the closing tag are handled like those of any section: a tag that stands
  alone on its line takes the line with it.
- Several repeat sections may follow each other in one template. A section with another name, such as `{{#repeats}}`, is not
  affected, and neither is `{{#repeat}}` without an argument, which is an ordinary section.
- The closing tag is written `{{/repeat}}`, whatever the arguments of the opening tag are. Spaces inside the tags are free
  (`{{#  repeat   2 }}` and `{{/ repeat }}`).
- The tag works in partials (also when `partials` is a function) and with the delimiters of `config.tags` or of the array
  form of the config (`<%#repeat 2%>x<%/repeat%>`); with other delimiters `{{#repeat 2}}` is ordinary text.
- Repeat sections cannot nest: a repeat that opens inside another one, in the same template or partial text, is the error
  `NESTED_REPEAT` with the message `mustache: repeat sections cannot nest`, raised when the template is parsed. A repeat
  without its closing tag is the parser's own `UNCLOSED_SECTION` error.

**The count.** N is either digits, or the name of a variable (dotted names allowed, looked up through the enclosing contexts
as usual) whose value must be a whole number of at least 0 (a string such as `'2'`, a fraction, a negative number and a
missing value are all errors). A count that is not valid is the error `INVALID_REPEAT` with the message
`mustache: invalid repeat count "<the name or digits as written>"`. The rest of the tag after N must be empty or one
`sep="..."` (see below); anything else is the error `INVALID_REPEAT` with the message
`mustache: invalid repeat tag "<the arguments as written, N included>"` (`{{#repeat 2 by=3}}`: `2 by=3`). Both errors are raised
when the tag is rendered.

**The limit.** A count over 1000 is the error `REPEAT_LIMIT` with the message
`mustache: repeat count <n> is over the limit <limit>`. The option `config.maxRepeat`, a whole number of at least 1, sets
another limit for that render; anything else but `undefined` is the error `INVALID_OPTION` with the message
`mustache: maxRepeat must be a whole number of at least 1`, raised when the render starts.

**Inside the body**, for each round, these names are available (the body is rendered once for each, in order): `@index`
(0 for the first round), `@number` (1 for the first), `@count` (N), and `@first` and `@last`, which are `true` or `false`
and can be used as variables or as sections and inverted sections (`{{#@first}}...{{/@first}}`). They are values like
others: `{{@first}}` renders `true` or `false`. `{{.}}` has the same value inside the body as it has outside, and names
that are not loop variables are found in the enclosing contexts as usual.

**The separator.** `{{#repeat 3 sep=", "}}` puts the text between the quotes (which may be empty and has no `"` in it)
between the rounds, not before the first or after the last.

**More loop variables.** For each round, `@remaining` is the number of rounds still to come (`N - @number`), `@odd` and `@even` are
`true` or `false` for an odd or even `@number`, and `@middle` is `true` for every round that is neither the first nor the last.
