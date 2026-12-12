# The shell output mode

Add the output mode `shell`: with `config.mode` set to `'shell'`, escaped variable tags (`{{x}}`) become one single-quoted
shell word: the string form of the value wrapped in single quotes, each single quote inside it written as `'\''`. The empty
string becomes `''`. A POSIX shell must read the result back as exactly the original value. Triple-brace tags stay raw.

**The option `config.shellOptions`**, an object, all keys optional, read only while the mode is `shell`:

- `style`: `'single'` (the default, as above), `'double'` or `'ansi'`.
  - `double`: the value wrapped in double quotes, with a backslash put before each `\`, `"`, `$` and backtick in it
    (the empty string is `""`). Newlines and other characters are left as they are.
  - `ansi`: the bash form `$'...'` (the empty string is `$''`). Inside it a backslash is written as two backslashes `\\`, a single quote `\'`,
    a newline `\n`, a carriage return `\r`, a tab `\t`; any other character below U+0020, and U+007F, as `\x` and two
    lower-case hex digits (`\x01`); every other character, non-ASCII included, as it is. The shell `bash` must read it back
    as exactly the original value.
- `safe`: `true` leaves a value bare, with no quotes at all, when it is not empty and made only of the characters
  `A-Z a-z 0-9 _ @ % + = : , . / -`; every other value is quoted in the style chosen. `false` (default) quotes everything.
- A value whose string form contains a NUL character (U+0000) is the error `INVALID_VALUE` with the message
  `mustache: a shell word cannot contain a NUL character`, in every style, for escaped tags and for the functions below;
  raw tags are not looked at.
- Errors in the option have the code `INVALID_OPTION` and are raised when the render starts: `shellOptions` not an object,
  `null` included (`mustache: shellOptions must be an object`); a key other than `style` and `safe` (`mustache: unknown shell
  option "<key>"`); a `style` of another value (`mustache: shell option "style" must be "single", "double" or "ansi"`); a
  `safe` that is not `true` or `false` (`mustache: shell option "safe" must be true or false`). Unknown keys are checked
  first. With another mode the option is not looked at.

**Functions and filters** (registered whatever the mode):

- `Mustache.shell.quote(value, options)` returns the word for the string form of the value, with the options of
  `shellOptions` (checked in the same way).
- Filter `shquote`: the same quoting for any mode; the words `single`, `double`, `ansi` and `safe` given as arguments choose
  the style and switch `safe` on (the last style word wins, other words are ignored): `{{{ s | shquote double safe }}}`.
- Filter `shwords`: for an array, each item quoted as `shquote` does it and the words joined by single spaces (an empty array
  gives the empty string), for any other value the same as `shquote`.
